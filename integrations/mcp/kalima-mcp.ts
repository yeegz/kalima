#!/usr/bin/env bun
/**
 * Kalima MCP Server (Model Context Protocol — stdio JSON-RPC 2.0)
 *
 * Exposes Kalima's local dictation state, transcript history, personal
 * dictionary, voice-editing transformation, and dictation controls to
 * MCP-compatible AI tools (Claude Code, Cursor, Windsurf, Zed, Claude Desktop).
 *
 * Zero external dependencies — runs locally over stdio via Bun or Node 22+.
 */

import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);

const SERVER_INFO = {
  name: "kalima-mcp",
  version: "0.1.7",
};

const PROTOCOL_VERSION = "2024-11-05";

function resolveKalimaBin(): string {
  if (process.env.KALIMA_BIN && existsSync(process.env.KALIMA_BIN)) {
    return process.env.KALIMA_BIN;
  }
  const candidates =
    process.platform === "darwin"
      ? [
          "/Applications/Kalima.app/Contents/MacOS/kalima",
          `${process.env.HOME}/Applications/Kalima.app/Contents/MacOS/kalima`,
        ]
      : [
          `${process.env.LOCALAPPDATA}\\Kalima\\kalima.exe`,
          `${process.env.ProgramFiles}\\Kalima\\kalima.exe`,
        ];

  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate;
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

async function runKalima(args: string[], timeoutMs = 15_000): Promise<string> {
  const bin = resolveKalimaBin();
  const { stdout } = await execFileAsync(bin, args, { timeout: timeoutMs });
  return stdout.trim();
}

const TOOLS = [
  {
    name: "kalima_status",
    description:
      "Get Kalima's active speech model, spoken languages, AI tidy-up provider/style, and app version.",
    inputSchema: {
      type: "object",
      properties: {},
      additionalProperties: false,
    },
  },
  {
    name: "kalima_history",
    description:
      "Retrieve recent local dictation transcripts from Kalima's history database.",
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
  },
  {
    name: "kalima_dictionary",
    description:
      "List the user's personal dictionary words, custom vocabulary hints, and text expansion snippets configured in Kalima.",
    inputSchema: {
      type: "object",
      properties: {},
      additionalProperties: false,
    },
  },
  {
    name: "kalima_transform_text",
    description:
      "Transform a piece of text using Kalima's local AI editor (Apple Intelligence on Apple Silicon or configured LLM provider) according to an explicit instruction.",
    inputSchema: {
      type: "object",
      properties: {
        instruction: {
          type: "string",
          description:
            "Editing instruction (e.g. 'make shorter', 'convert to bullets', 'fix grammar').",
        },
        selection: {
          type: "string",
          description: "The text to transform.",
        },
      },
      required: ["instruction", "selection"],
      additionalProperties: false,
    },
  },
  {
    name: "kalima_toggle_dictation",
    description:
      "Start or stop local speech-to-text dictation in the running Kalima desktop app.",
    inputSchema: {
      type: "object",
      properties: {
        tidy: {
          type: "boolean",
          description: "When true, toggle dictation with AI tidy-up enabled.",
          default: false,
        },
      },
      additionalProperties: false,
    },
  },
];

interface JsonRpcRequest {
  jsonrpc: "2.0";
  id?: string | number | null;
  method: string;
  params?: Record<string, unknown>;
}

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

async function handleToolCall(
  name: string,
  args: Record<string, unknown> | undefined,
): Promise<{
  content: Array<{ type: "text"; text: string }>;
  isError?: boolean;
}> {
  try {
    switch (name) {
      case "kalima_status": {
        const raw = await runKalima(["--status", "--json"]);
        const data = parseJsonOutput(raw);
        return {
          content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
        };
      }
      case "kalima_history": {
        const rawLimit = typeof args?.limit === "number" ? args.limit : 10;
        const limit = Math.max(1, Math.min(50, Math.floor(rawLimit)));
        const raw = await runKalima(["--history", String(limit), "--json"]);
        const data = parseJsonOutput(raw);
        return {
          content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
        };
      }
      case "kalima_dictionary": {
        const raw = await runKalima(["--dictionary", "--json"]);
        const data = parseJsonOutput(raw);
        return {
          content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
        };
      }
      case "kalima_transform_text": {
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
        const raw = await runKalima(
          [
            "--transform-selection",
            instruction,
            "--selection",
            selection,
            "--json",
          ],
          45_000,
        );
        const data = parseJsonOutput(raw);
        return {
          content: [{ type: "text", text: JSON.stringify(data, null, 2) }],
        };
      }
      case "kalima_toggle_dictation": {
        const flag = args?.tidy
          ? "--toggle-post-process"
          : "--toggle-transcription";
        await runKalima([flag]);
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
        protocolVersion: PROTOCOL_VERSION,
        capabilities: { tools: {} },
        serverInfo: SERVER_INFO,
      });
      return;
    case "notifications/initialized":
      return;
    case "ping":
      sendResult(req.id, {});
      return;
    case "tools/list":
      sendResult(req.id, { tools: TOOLS });
      return;
    case "tools/call": {
      const name = String(req.params?.name ?? "");
      const args = (req.params?.arguments ?? {}) as Record<string, unknown>;
      const result = await handleToolCall(name, args);
      sendResult(req.id, result);
      return;
    }
    default:
      sendError(req.id, -32601, `Method not found: ${req.method}`);
  }
}

const rl = createInterface({ input: process.stdin, crlfDelay: Infinity });
rl.on("line", (line) => {
  const trimmed = line.trim();
  if (!trimmed) return;
  try {
    const req = JSON.parse(trimmed) as JsonRpcRequest;
    void handleRequest(req);
  } catch {
    sendError(null, -32700, "Parse error");
  }
});
