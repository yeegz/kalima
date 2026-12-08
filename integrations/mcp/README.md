# Kalima MCP Server

Connect Kalima's local dictation engine, transcript history, personal dictionary, and on-device text transformation directly to **Claude Code**, **Cursor**, **Windsurf**, **Zed**, and **Claude Desktop** via the [Model Context Protocol (MCP)](https://modelcontextprotocol.io/).

- **100% local stdio transport** — no cloud account, no API key, no network daemon.
- **Zero dependencies** — runs directly with [Bun](https://bun.sh) or Node.js 22+.

## Available Tools

| Tool                      | Description                                                                          |
| :------------------------ | :----------------------------------------------------------------------------------- |
| `kalima_status`           | Active speech model, spoken languages, AI tidy-up provider/style, and version        |
| `kalima_history`          | Retrieve recent local dictations (`limit`: 1–50)                                     |
| `kalima_dictionary`       | Export personal dictionary words, custom vocabulary hints, and snippets              |
| `kalima_transform_text`   | Transform text using Kalima's local AI editor (Apple Intelligence or configured LLM) |
| `kalima_toggle_dictation` | Trigger or stop local dictation (optionally with AI tidy-up)                         |

## Setup

### Claude Code

```bash
claude mcp add kalima -- bun /path/to/kalima/integrations/mcp/kalima-mcp.ts
```

### Cursor / Windsurf / Claude Desktop (`mcp.json`)

```json
{
  "mcpServers": {
    "kalima": {
      "command": "bun",
      "args": ["/path/to/kalima/integrations/mcp/kalima-mcp.ts"]
    }
  }
}
```

If Kalima is installed in a custom location, set the `KALIMA_BIN` environment variable to the `kalima` binary path.
