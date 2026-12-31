import { describe, expect, test } from "bun:test";
import { spawn } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const MCP_SCRIPT = path.resolve(import.meta.dir, "kalima-mcp.ts");

function runMcpSession(
  messages: Array<Record<string, unknown> | string>,
  envOverrides: Record<string, string> = {},
): Promise<Array<Record<string, unknown>>> {
  return new Promise((resolve, reject) => {
    const child = spawn("bun", ["run", MCP_SCRIPT], {
      env: {
        ...process.env,
        KALIMA_MCP_ALLOW_HISTORY: "0",
        KALIMA_MCP_ALLOW_DICTIONARY: "0",
        KALIMA_MCP_ALLOW_MIC: "0",
        KALIMA_MCP_ALLOW_TRANSFORM: "1",
        ...envOverrides,
      },
      stdio: ["pipe", "pipe", "pipe"],
    });

    let stdout = "";
    let stderr = "";
    const timer = setTimeout(() => {
      child.kill("SIGTERM");
      reject(new Error(`MCP test timed out. stderr=${stderr}`));
    }, 10_000);

    child.stdout.on("data", (d: Buffer) => {
      stdout += d.toString("utf8");
    });
    child.stderr.on("data", (d: Buffer) => {
      stderr += d.toString("utf8");
    });
    child.on("error", (err) => {
      clearTimeout(timer);
      reject(err);
    });
    child.on("close", () => {
      clearTimeout(timer);
      const responses = stdout
        .split("\n")
        .map((l) => l.trim())
        .filter(Boolean)
        .map((l) => JSON.parse(l) as Record<string, unknown>);
      resolve(responses);
    });

    for (const msg of messages) {
      const line = typeof msg === "string" ? msg : JSON.stringify(msg);
      child.stdin.write(line + "\n");
    }
    child.stdin.end();
  });
}

describe("Kalima MCP Server — Protocol & Security", () => {
  test("negotiates 2025-03-26 and 2024-11-05 protocol versions", async () => {
    const res = await runMcpSession([
      {
        jsonrpc: "2.0",
        id: 1,
        method: "initialize",
        params: { protocolVersion: "2025-03-26" },
      },
      {
        jsonrpc: "2.0",
        id: 2,
        method: "initialize",
        params: { protocolVersion: "2024-11-05" },
      },
      {
        jsonrpc: "2.0",
        id: 3,
        method: "initialize",
        params: { protocolVersion: "1999-01-01" },
      },
    ]);

    expect((res[0].result as Record<string, unknown>).protocolVersion).toBe(
      "2025-03-26",
    );
    expect((res[1].result as Record<string, unknown>).protocolVersion).toBe(
      "2024-11-05",
    );
    expect((res[2].result as Record<string, unknown>).protocolVersion).toBe(
      "2025-03-26",
    );
  });

  test("disables history, dictionary, and microphone tools by default", async () => {
    const res = await runMcpSession([
      { jsonrpc: "2.0", id: 1, method: "tools/list", params: {} },
      {
        jsonrpc: "2.0",
        id: 2,
        method: "tools/call",
        params: { name: "kalima_history", arguments: { limit: 5 } },
      },
      {
        jsonrpc: "2.0",
        id: 3,
        method: "tools/call",
        params: { name: "kalima_dictionary", arguments: {} },
      },
      {
        jsonrpc: "2.0",
        id: 4,
        method: "tools/call",
        params: {
          name: "kalima_toggle_dictation",
          arguments: { confirm_microphone: true },
        },
      },
    ]);

    const tools = (
      res[0].result as { tools: Array<{ name: string }> }
    ).tools.map((t) => t.name);
    expect(tools).toEqual(["kalima_status", "kalima_transform_text"]);

    for (const idx of [1, 2, 3]) {
      const r = res[idx].result as {
        isError: boolean;
        content: Array<{ text: string }>;
      };
      expect(r.isError).toBe(true);
      expect(r.content[0].text).toContain("Permission denied");
    }
  });

  test("requires explicit confirm_microphone=true even when KALIMA_MCP_ALLOW_MIC=1", async () => {
    const res = await runMcpSession(
      [
        {
          jsonrpc: "2.0",
          id: 1,
          method: "tools/call",
          params: {
            name: "kalima_toggle_dictation",
            arguments: { confirm_microphone: false },
          },
        },
      ],
      { KALIMA_MCP_ALLOW_MIC: "1" },
    );

    const r = res[0].result as {
      isError: boolean;
      content: Array<{ text: string }>;
    };
    expect(r.isError).toBe(true);
    expect(r.content[0].text).toContain("Explicit authorization required");
  });

  test("passes sensitive transform payloads via stdin and NEVER via argv", async () => {
    const dir = mkdtempSync(path.join(tmpdir(), "kalima-mcp-test-"));
    const fakeBin = path.join(dir, "fake-kalima.sh");
    writeFileSync(
      fakeBin,
      `#!/bin/sh
# Fail loudly if secret text ever appears in CLI arguments
for arg in "$@"; do
  case "$arg" in
    *SECRET_SSN_123*) echo "LEAKED_IN_ARGV" >&2; exit 9 ;;
  esac
done
stdin_payload=$(cat)
printf '{"args":"%s","stdin_len":%d,"transformed":"OK"}\n' "$*" "\${#stdin_payload}"
`,
    );
    chmodSync(fakeBin, 0o755);

    try {
      const res = await runMcpSession(
        [
          {
            jsonrpc: "2.0",
            id: 1,
            method: "tools/call",
            params: {
              name: "kalima_transform_text",
              arguments: {
                instruction: "make shorter",
                selection: "Confidential SECRET_SSN_123_45_6789 text",
              },
            },
          },
        ],
        { KALIMA_BIN: fakeBin },
      );

      const r = res[0].result as {
        isError?: boolean;
        content: Array<{ text: string }>;
      };
      expect(r.isError).toBeUndefined();
      const parsed = JSON.parse(r.content[0].text) as {
        args: string;
        stdin_len: number;
        transformed: string;
      };
      expect(parsed.args).toBe("--transform-stdin --json");
      expect(parsed.stdin_len).toBeGreaterThan(40);
      expect(parsed.transformed).toBe("OK");
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("keeps letters whole when the answer comes in pieces", async () => {
    const dir = mkdtempSync(path.join(tmpdir(), "kalima-mcp-utf8-"));
    const fakeBin = path.join(dir, "fake-kalima.sh");
    // "م" is D9 85: its two bytes arrive half a second apart.
    writeFileSync(
      fakeBin,
      `#!/bin/sh\nprintf '[{"text":"\\331'\nsleep 0.5\nprintf '\\205رحبا"}]'\n`,
    );
    chmodSync(fakeBin, 0o755);

    try {
      const res = await runMcpSession(
        [
          {
            jsonrpc: "2.0",
            id: 1,
            method: "tools/call",
            params: { name: "kalima_history", arguments: { limit: 5 } },
          },
        ],
        { KALIMA_BIN: fakeBin, KALIMA_MCP_ALLOW_HISTORY: "1" },
      );
      const r = res[0].result as { content: Array<{ text: string }> };
      expect(JSON.parse(r.content[0].text)).toEqual([{ text: "مرحبا" }]);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("leaves a Kalima that a toggle started running", async () => {
    const dir = mkdtempSync(path.join(tmpdir(), "kalima-mcp-toggle-"));
    const fakeBin = path.join(dir, "fake-kalima.sh");
    const done = path.join(dir, "done");
    // Becomes the app: it outlives the answer, and here the server too.
    writeFileSync(fakeBin, `#!/bin/sh\nsleep 4\necho "$1" > "${done}"\n`);
    chmodSync(fakeBin, 0o755);

    try {
      const res = await runMcpSession(
        [
          {
            jsonrpc: "2.0",
            id: 1,
            method: "tools/call",
            params: {
              name: "kalima_toggle_dictation",
              arguments: { confirm_microphone: true },
            },
          },
          {
            jsonrpc: "2.0",
            method: "notifications/cancelled",
            params: { requestId: 1 },
          },
        ],
        { KALIMA_BIN: fakeBin, KALIMA_MCP_ALLOW_MIC: "1" },
      );
      // A cancelled request gets no answer, and stops nothing.
      expect(res).toEqual([]);
      expect(existsSync(done)).toBe(false);
      await new Promise((next) => setTimeout(next, 3_000));
      expect(readFileSync(done, "utf8").trim()).toBe("--toggle-transcription");
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }, 15_000);

  test("rejects oversized requests, malformed JSON, and unknown methods", async () => {
    const oversizedSelection = "a".repeat(70_000);
    const res = await runMcpSession([
      "{not valid json",
      { jsonrpc: "2.0", id: 2, method: "nonexistent/method", params: {} },
      {
        jsonrpc: "2.0",
        id: 3,
        method: "tools/call",
        params: {
          name: "kalima_transform_text",
          arguments: { instruction: "shorten", selection: oversizedSelection },
        },
      },
    ]);

    expect((res[0].error as { code: number }).code).toBe(-32700);
    expect((res[1].error as { code: number }).code).toBe(-32601);
    const r3 = res[2].result as {
      isError: boolean;
      content: Array<{ text: string }>;
    };
    expect(r3.isError).toBe(true);
    expect(r3.content[0].text).toContain("exceeds maximum allowed size");
  });

  test("enforces max 2 concurrent tool calls and rejects the 3rd with -32000", async () => {
    const dir = mkdtempSync(path.join(tmpdir(), "kalima-mcp-conc-"));
    const slowBin = path.join(dir, "slow-kalima.sh");
    writeFileSync(
      slowBin,
      `#!/bin/sh\nsleep 0.25\necho '{"version":"0.1.7"}'\n`,
    );
    chmodSync(slowBin, 0o755);

    try {
      const res = await runMcpSession(
        [
          {
            jsonrpc: "2.0",
            id: 1,
            method: "tools/call",
            params: { name: "kalima_status", arguments: {} },
          },
          {
            jsonrpc: "2.0",
            id: 2,
            method: "tools/call",
            params: { name: "kalima_status", arguments: {} },
          },
          {
            jsonrpc: "2.0",
            id: 3,
            method: "tools/call",
            params: { name: "kalima_status", arguments: {} },
          },
        ],
        { KALIMA_BIN: slowBin },
      );

      const errReply = res.find((r) => r.id === 3);
      expect((errReply?.error as { code: number }).code).toBe(-32000);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
