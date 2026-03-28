# mcp-kit

MCP utility servers in Rust — memory and web fetch.

## Subcommands

- `mcp-kit memory --stdio` — Persistent key-value memory store (5 tools: store, recall, search, list, forget)
- `mcp-kit fetch --stdio` — Fetch web pages as plain text (1 tool: fetch_url)

## Build

```bash
cargo build --release
cp target/release/mcp-kit ~/bin/
```

## Kiro Configuration

Add to `~/.kiro/settings/mcp.json`:

```json
{
  "mcpServers": {
    "memory": {
      "command": "~/bin/mcp-kit",
      "args": ["memory", "--stdio"]
    },
    "fetch": {
      "command": "~/bin/mcp-kit",
      "args": ["fetch", "--stdio"]
    }
  }
}
```

## Memory

Stores entries in `~/.mcp-kit/memory.json`. Each entry has a key, value, and optional tags.

Tools:
- `store` — Save a fact with key, value, and tags
- `recall` — Get a specific entry by key
- `search` — Full-text search across keys, values, and tags
- `list` — List all entries, optionally filtered by tag
- `forget` — Remove an entry

## Fetch

Fetches web pages and converts HTML to readable plain text.

Tools:
- `fetch_url` — Fetch a URL, with optional max_length truncation

## License

MIT
