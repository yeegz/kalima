#!/usr/bin/env bun
/**
 * Kalima MCP Server (Model Context Protocol — stdio JSON-RPC 2.0)
 *
 * Security & Privacy Model:
 * - Transport is local stdio only (no listening TCP/HTTP port).
 * - IMPORTANT: Connected external AI clients (Claude Code, Cursor, Claude Desktop,
 *   etc.) may transmit tool outputs to their own cloud models. For that reason,
 *   sensitive scopes are DISABLED BY DEFAULT and require explicit opt-in via env vars:
 *     - KALIMA_MCP_ALLOW_HISTORY=1     (default: off)
 *     - KALIMA_MCP_ALLOW_DICTIONARY=1  (default: off)
 *     - KALIMA_MCP_ALLOW_MIC=1         (default: off — explicit auth before touching mic)
 *     - KALIMA_MCP_ALLOW_TRANSFORM=1   (default: on; set to 0 to disable)
 * - Sensitive text for `kalima_transform_text` is passed via stdin (`--transform-stdin`),
 *   NEVER via command-line arguments, so process listings (`ps`) never see user text.
 * - Enforces bounded request size (128 KiB JSON-RPC line, 64 KiB selection, 2 KiB instruction),
 *   max 2 concurrent in-flight tool executions, timeouts, and `notifications/cancelled`.
 */

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";

const SERVER_INFO = {
  name: "kalima-mcp",
  version: "0.1.7",
};

const SUPPORTED_PROTOCOL_VERSIONS = ["2025-03-26", "2024-11-05"] as const;
const MAX_LINE_BYTES = 128 * 1024;
const MAX_INSTRUCTION_BYTES = 2 * 1024;
const MAX_SELECTION_BYTES = 64 * 1024;
const MAX_CONCURRENT_CALLS = 2;

export interface McpPermissions {
  allowHistory: boolean;
  allowDictionary: boolean;
  allowMic: boolean;
  allowTransform: boolean;
}

function readPermissions(env: NodeJS.ProcessEnv = process.env): McpPermissions {
  return {
    allowHistory: env.KALIMA_MCP_ALLOW_HISTORY === "1",
    allowDictionary: env.KALIMA_MCP_ALLOW_DICTIONARY === "1",
    allowMic: env.KALIMA_MCP_ALLOW_MIC === "1",
    allowTransform: env.KALIMA_MCP_ALLOW_TRANSFORM !== "0",
  };
}

export function resolveKalimaBin(env: NodeJS.ProcessEnv = process.env): string {
  if (env.KALIMA_BIN && existsSync(env.KALIMA_BIN)) {
    return env.KALIMA_BIN;
  }
  const candidates =
    process.platform === "darwin"
      ? [
          "/Applications/Kalima.app/Contents/MacOS/kalima",
          `${env.HOME}/Applications/Kalima.app/Contents/MacOS/kalima`,
        ]
      : process.platform === "win32"
        ? [
            `${env.LOCALAPPDATA}\\Kalima\\kalima.exe`,
            `${env.ProgramFiles}\\Kalima\\kalima.exe`,
          ]
        : [
            "/usr/bin/kalima",
            "/usr/local/bin/kalima",
            `${env.HOME}/.local/bin/kalima`,
          ];

  for (const candidate of candidates) {
    if (candidate && existsSync(candidate)) return candidate;
  }
  return "kalima";
}

function parseJsonOutput<T>(raw: string): T {
  const objIdx = raw.indexOf("{");
  const arrIdx = raw.indexOf("[");
  const idx =
    objIdx === -1 ? arrIdx : arrIdx === -1 ? objIdx : Math.min(objIdx, arrIdx);
  return JSON.parse(idx >= 0 ? raw.slice(idx) : raw) as T;
}

function runKalimaSpawn(
  args: string[],
  options: {
    timeoutMs?: number;
    stdinData?: string;
    signal?: AbortSignal;
  } = {},
): Promise<string> {
  const { timeoutMs = 15_000, stdinData, signal } = options;
  const bin = resolveKalimaBin();

  return new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(new Error("Request cancelled"));
      return;
    }

    const child = spawn(bin, args, {
      stdio: ["pipe", "pipe", "pipe"],
      windowsHide: true,
    });

    let stdout = "";
    let stderr = "";
    let settled = false;

    const finish = (fn: () => void) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      signal?.removeEventListener("abort", onAbort);
      fn();
    };

    const onAbort = () => {
      child.kill("SIGTERM");
      finish(() => reject(new Error("Request cancelled")));
    };

    signal?.addEventListener("abort", onAbort, { once: true });

    const timer = setTimeout(() => {
      child.kill("SIGTERM");
      finish(() =>
        reject(new Error(`Kalima CLI timed out after ${timeoutMs}ms`)),
      );
    }, timeoutMs);

    // A letter can be cut in two between chunks; this keeps it whole.
    child.stdout.setEncoding("utf8");
    child.stderr.setEncoding("utf8");
    child.stdout.on("data", (chunk: string) => {
      stdout += chunk;
    });
    child.stderr.on("data", (chunk: string) => {
      stderr += chunk;
    });

    child.on("error", (err) => {
      finish(() => reject(err));
    });

    child.on("close", (code) => {
      finish(() => {
        if (code === 0) {
          resolve(stdout.trim());
        } else {
          const detail = stderr.trim() || stdout.trim() || `exit code ${code}`;
          reject(new Error(detail));
        }
      });
    });

    if (stdinData !== undefined) {
      child.stdin.write(stdinData, "utf8");
    }
    child.stdin.end();
  });
}

/**
 * Asks Kalima to start, stop or cancel a dictation. A running Kalima is told,
 * and this process ends at once. With none running the process becomes Kalima
 * itself, so it is let go and never stopped: stopping it would end the
 * dictation it has just begun.
 */
function startKalima(flag: string): Promise<void> {
  return new Promise((resolve, reject) => {
    const child = spawn(resolveKalimaBin(), [flag], {
      detached: true,
      stdio: "ignore",
      windowsHide: true,
    });
    const timer = setTimeout(resolve, 2_000);
    child.on("error", (err) => {
      clearTimeout(timer);
      reject(err);
    });
    child.on("exit", (code) => {
      clearTimeout(timer);
      if (code) reject(new Error(`Kalima exited with code ${code}`));
      else resolve();
    });
    child.unref();
  });
}

function buildToolList(perms: McpPermissions) {
  const tools: Array<Record<string, unknown>> = [
    {
      name: "kalima_status",
      description:
        "Get Kalima's active speech model, spoken languages, AI tidy-up provider/style, version, and enabled MCP permissions.",
      inputSchema: {
        type: "object",
        properties: {},
        additionalProperties: false,
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
  ];

  if (perms.allowTransform) {
    tools.push({
      name: "kalima_transform_text",
      description:
        "Transform text using Kalima's local AI editor (Apple Intelligence or configured provider) via secure stdin transport. Max 64 KiB text.",
      inputSchema: {
        type: "object",
        properties: {
          instruction: {
            type: "string",
            description:
              "Editing instruction (e.g. 'make shorter', 'convert to bullets', 'fix grammar'). Max 2 KiB.",
            maxLength: MAX_INSTRUCTION_BYTES,
          },
          selection: {
            type: "string",
            description: "The text to transform. Max 64 KiB.",
            maxLength: MAX_SELECTION_BYTES,
          },
        },
        required: ["instruction", "selection"],
        additionalProperties: false,
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: false,
        openWorldHint: false,
      },
    });
  }

  if (perms.allowHistory) {
    tools.push({
      name: "kalima_history",
      description:
        "Retrieve recent local dictation transcripts from Kalima's history database (opt-in via KALIMA_MCP_ALLOW_HISTORY=1).",
      inputSchema: {
        type: "object",
        properties: {
          limit: {
            type: "integer",
            description:
              "Number of recent dictations to return (1-50, default 10).",
            minimum: 1,
            maximum: 50,
            default: 10,
          },
        },
        additionalProperties: false,
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    });
  }

  if (perms.allowDictionary) {
    tools.push({
      name: "kalima_dictionary",
      description:
        "List the user's personal dictionary words, custom vocabulary hints, and snippets (opt-in via KALIMA_MCP_ALLOW_DICTIONARY=1).",
      inputSchema: {
        type: "object",
        properties: {},
        additionalProperties: false,
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    });
  }

  if (perms.allowMic) {
    tools.push({
      name: "kalima_toggle_dictation",
      description:
        "Start or stop microphone recording in the running Kalima desktop app (opt-in via KALIMA_MCP_ALLOW_MIC=1).",
      inputSchema: {
        type: "object",
        properties: {
          tidy: {
            type: "boolean",
            description: "When true, toggle dictation with AI tidy-up enabled.",
            default: false,
          },
          confirm_microphone: {
            type: "boolean",
            description:
              "Must be true to explicitly authorize toggling the user's microphone.",
          },
        },
        required: ["confirm_microphone"],
        additionalProperties: false,
      },
      annotations: {
        readOnlyHint: false,
        destructiveHint: false,
        idempotentHint: false,
        openWorldHint: false,
      },
    });
  }

  return tools;
}

interface JsonRpcRequest {
  jsonrpc: "2.0";
  id?: string | number | null;
  method: string;
  params?: Record<string, unknown>;
}

const permissions = readPermissions();
const inFlight = new Map<string, AbortController>();

function send(msg: Record<string, unknown>) {
  process.stdout.write(JSON.stringify(msg) + "\n");
}

function sendResult(id: string | number | null | undefined, result: unknown) {
  if (id === undefined) return;
  send({ jsonrpc: "2.0", id, result });
}

function sendError(
  id: string | number | null | undefined,
  code: number,
  message: string,
) {
  if (id === undefined) return;
  send({ jsonrpc: "2.0", id, error: { code, message } });
}

function negotiateProtocolVersion(requested: unknown): string {
  if (
    typeof requested === "string" &&
    (SUPPORTED_PROTOCOL_VERSIONS as readonly string[]).includes(requested)
  ) {
    return requested;
  }
  return SUPPORTED_PROTOCOL_VERSIONS[0];
}

function deny(scope: string, envVar: string) {
  return {
    isError: true,
    content: [
      {
        type: "text" as const,
        text: `Permission denied: ${scope} access is disabled by default to protect user privacy. Set ${envVar}=1 in your MCP server configuration only if you trust this AI client (and any cloud model it uses) with this data.`,
      },
    ],
  };
}

async function handleToolCall(
  name: string,
  args: Record<string, unknown> | undefined,
  signal: AbortSignal,
): Promise<{
  content: Array<{ type: "text"; text: string }>;
  isError?: boolean;
}> {
  try {
    switch (name) {
      case "kalima_status": {
        const raw = await runKalimaSpawn(["--status", "--json"], { signal });
        const data = parseJsonOutput<Record<string, unknown>>(raw);
        return {
          content: [
            {
              type: "text",
              text: JSON.stringify(
                { ...data, mcp_permissions: permissions },
                null,
                2,
              ),
            },
          ],
        };
      }
      case "kalima_history": {
        if (!permissions.allowHistory) {
          return deny("dictation history", "KALIMA_MCP_ALLOW_HISTORY");
        }
        const rawLimit = typeof args?.limit === "number" ? args.limit : 10;
        const limit = Math.max(1, Math.min(50, Math.floor(rawLimit)));
        const raw = await runKalimaSpawn(
          ["--history", String(limit), "--json"],
          {
            signal,
          },
        );
        const data = parseJsonOutput(raw);
        return {
          content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
        };
      }
      case "kalima_dictionary": {
        if (!permissions.allowDictionary) {
          return deny("personal dictionary", "KALIMA_MCP_ALLOW_DICTIONARY");
        }
        const raw = await runKalimaSpawn(["--dictionary", "--json"], {
          signal,
        });
        const data = parseJsonOutput(raw);
        return {
          content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
        };
      }
      case "kalima_transform_text": {
        if (!permissions.allowTransform) {
          return deny("text transformation", "KALIMA_MCP_ALLOW_TRANSFORM");
        }
        const instruction = String(args?.instruction ?? "").trim();
        const selection = String(args?.selection ?? "").trim();
        if (!instruction || !selection) {
          return {
            isError: true,
            content: [
              {
                type: "text",
                text: "Both 'instruction' and 'selection' must be non-empty strings.",
              },
            ],
          };
        }
        if (Buffer.byteLength(instruction, "utf8") > MAX_INSTRUCTION_BYTES) {
          return {
            isError: true,
            content: [
              {
                type: "text",
                text: `Instruction exceeds maximum allowed size of ${MAX_INSTRUCTION_BYTES} bytes.`,
              },
            ],
          };
        }
        if (Buffer.byteLength(selection, "utf8") > MAX_SELECTION_BYTES) {
          return {
            isError: true,
            content: [
              {
                type: "text",
                text: `Selection exceeds maximum allowed size of ${MAX_SELECTION_BYTES} bytes.`,
              },
            ],
          };
        }
        // Pass both instruction and selection via stdin so process arguments never leak user text.
        const raw = await runKalimaSpawn(["--transform-stdin", "--json"], {
          timeoutMs: 45_000,
          stdinData: JSON.stringify({ instruction, selection }),
          signal,
        });
        const data = parseJsonOutput(raw);
        return {
          content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
        };
      }
      case "kalima_toggle_dictation": {
        if (!permissions.allowMic) {
          return deny("microphone recording control", "KALIMA_MCP_ALLOW_MIC");
        }
        if (args?.confirm_microphone !== true) {
          return {
            isError: true,
            content: [
              {
                type: "text",
                text: "Explicit authorization required: pass confirm_microphone=true to activate or stop the user's microphone.",
              },
            ],
          };
        }
        const flag = args?.tidy
          ? "--toggle-post-process"
          : "--toggle-transcription";
        await startKalima(flag);
        return {
          content: [
            {
              type: "text",
              text: args?.tidy
                ? "Toggled Kalima dictation (tidy-up enabled)."
                : "Toggled Kalima dictation.",
            },
          ],
        };
      }
      default:
        return {
          isError: true,
          content: [{ type: "text", text: `Unknown tool: ${name}` }],
        };
    }
  } catch (err) {
    return {
      isError: true,
      content: [
        {
          type: "text",
          text: `Kalima CLI error: ${err instanceof Error ? err.message : String(err)}`,
        },
      ],
    };
  }
}

async function handleRequest(req: JsonRpcRequest) {
  switch (req.method) {
    case "initialize":
      sendResult(req.id, {
        protocolVersion: negotiateProtocolVersion(req.params?.protocolVersion),
        capabilities: { tools: { listChanged: false } },
        serverInfo: SERVER_INFO,
      });
      return;
    case "notifications/initialized":
      return;
    case "notifications/cancelled": {
      const targetId = req.params?.requestId;
      if (targetId !== undefined && targetId !== null) {
        const controller = inFlight.get(String(targetId));
        if (controller) {
          controller.abort();
          inFlight.delete(String(targetId));
        }
      }
      return;
    }
    case "ping":
      sendResult(req.id, {});
      return;
    case "tools/list":
      sendResult(req.id, { tools: buildToolList(permissions) });
      return;
    case "tools/call": {
      const name = String(req.params?.name ?? "");
      const args = (req.params?.arguments ?? {}) as Record<string, unknown>;

      // Fail fast on disabled scopes without consuming a concurrency slot.
      if (name === "kalima_history" && !permissions.allowHistory) {
        sendResult(
          req.id,
          deny("dictation history", "KALIMA_MCP_ALLOW_HISTORY"),
        );
        return;
      }
      if (name === "kalima_dictionary" && !permissions.allowDictionary) {
        sendResult(
          req.id,
          deny("personal dictionary", "KALIMA_MCP_ALLOW_DICTIONARY"),
        );
        return;
      }
      if (name === "kalima_toggle_dictation" && !permissions.allowMic) {
        sendResult(
          req.id,
          deny("microphone recording control", "KALIMA_MCP_ALLOW_MIC"),
        );
        return;
      }
      if (name === "kalima_transform_text" && !permissions.allowTransform) {
        sendResult(
          req.id,
          deny("text transformation", "KALIMA_MCP_ALLOW_TRANSFORM"),
        );
        return;
      }

      if (inFlight.size >= MAX_CONCURRENT_CALLS) {
        sendError(
          req.id,
          -32000,
          `Too many concurrent tool calls (max ${MAX_CONCURRENT_CALLS}). Try again shortly.`,
        );
        return;
      }
      const key = String(req.id ?? `anon-${Date.now()}-${Math.random()}`);
      const controller = new AbortController();
      inFlight.set(key, controller);
      try {
        const result = await handleToolCall(name, args, controller.signal);
        if (!controller.signal.aborted) {
          sendResult(req.id, result);
        }
      } finally {
        inFlight.delete(key);
      }
      return;
    }
    default:
      sendError(req.id, -32601, `Method not found: ${req.method}`);
  }
}

if (import.meta.main) {
  const rl = createInterface({ input: process.stdin, crlfDelay: Infinity });
  rl.on("line", (line) => {
    if (Buffer.byteLength(line, "utf8") > MAX_LINE_BYTES) {
      sendError(
        null,
        -32600,
        `Request exceeds maximum size of ${MAX_LINE_BYTES} bytes`,
      );
      return;
    }
    const trimmed = line.trim();
    if (!trimmed) return;
    try {
      const req = JSON.parse(trimmed) as JsonRpcRequest;
      if (req.jsonrpc !== "2.0" || typeof req.method !== "string") {
        sendError(req.id ?? null, -32600, "Invalid JSON-RPC 2.0 request");
        return;
      }
      void handleRequest(req);
    } catch {
      sendError(null, -32700, "Parse error");
    }
  });
}
