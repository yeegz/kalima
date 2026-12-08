# Kalima MCP Server

Connect Kalima's local dictation engine, optional transcript history, personal dictionary, and on-device text transformation to **Claude Code**, **Cursor**, **Windsurf**, **Zed**, and **Claude Desktop** via the [Model Context Protocol (MCP)](https://modelcontextprotocol.io/).

- **Zero external dependencies** — runs over local stdio with [Bun](https://bun.sh) or Node.js 22+.
- **Protocol support:** Negotiates MCP `2025-03-26` and `2024-11-05`, supports `notifications/cancelled`, bounded concurrency (max 2 in-flight calls), bounded payloads (`128 KiB` line / `64 KiB` text / `2 KiB` instruction), and secure stdin-based transport (`--transform-stdin`) so confidential text never appears in process argument lists (`ps`).

> **Important Privacy Notice:**
> Although Kalima's MCP server runs locally over stdio with no listening network port, **connected AI assistants (such as Claude Code, Claude Desktop, or Cursor) may send MCP tool responses to their own cloud models.** For this reason, **history access, dictionary access, and microphone controls are disabled by default** and must be explicitly enabled via environment variables. Do not treat an MCP workflow connected to a cloud AI client as offline or strictly local-only.

## Granular Permissions (Opt-In Security Model)

| Tool                      | Default      | Opt-In Env Var                            | Notes                                                                                 |
| :------------------------ | :----------- | :---------------------------------------- | :------------------------------------------------------------------------------------ |
| `kalima_status`           | **Enabled**  | —                                         | Non-sensitive app version, active model, languages, and active MCP permissions        |
| `kalima_transform_text`   | **Enabled**  | `KALIMA_MCP_ALLOW_TRANSFORM=0` to disable | Passes text via stdin (`--transform-stdin`), never via argv                           |
| `kalima_history`          | **Disabled** | `KALIMA_MCP_ALLOW_HISTORY=1`              | Exposes recent local dictation transcripts (1–50 entries)                             |
| `kalima_dictionary`       | **Disabled** | `KALIMA_MCP_ALLOW_DICTIONARY=1`           | Exposes personal dictionary words & text expansion snippets                           |
| `kalima_toggle_dictation` | **Disabled** | `KALIMA_MCP_ALLOW_MIC=1`                  | Also requires `confirm_microphone: true` on every call before touching the microphone |

## Setup

### Claude Code (minimal default permissions)

```bash
claude mcp add kalima -- bun /path/to/kalima/integrations/mcp/kalima-mcp.ts
```

### Cursor / Windsurf / Claude Desktop (`mcp.json`)

```json
{
  "mcpServers": {
    "kalima": {
      "command": "bun",
      "args": ["/path/to/kalima/integrations/mcp/kalima-mcp.ts"],
      "env": {
        "KALIMA_MCP_ALLOW_HISTORY": "0",
        "KALIMA_MCP_ALLOW_DICTIONARY": "0",
        "KALIMA_MCP_ALLOW_MIC": "0"
      }
    }
  }
}
```

Set `KALIMA_BIN` if Kalima is installed in a custom path (macOS, Windows, or Linux).

## Running Automated Protocol & Security Tests

```bash
bun test integrations/mcp/kalima-mcp.test.ts
```
