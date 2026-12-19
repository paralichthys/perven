# Perven

> Follow the trace. Find the cause.

Perven turns Java stack traces into structured debugging evidence for AI Coding Agents. Perven reports trace data; the connected agent reasons about possible causes.

## Current Features

- Parse Java exception headers and messages.
- Extract stack frames and source locations.
- Parse caused-by and suppressed exceptions.
- Preserve abbreviated frames from `... N more` lines.
- Expose parsed evidence through an MCP server over stdio.

## Build

Requirements: Rust and Cargo.

```bash
cargo build --release --bin perven-mcp
```

The MCP server binary is `target/release/perven-mcp`.

## MCP Setup

Configure an MCP client to launch the server as a subprocess over stdio. For example:

```json
{
  "mcpServers": {
    "perven": {
      "command": "/path/to/perven-mcp"
    }
  }
}
```

The server exposes the `parse_java_stack_trace` tool. Pass the raw trace in its `stack_trace` argument. Successful calls return parsed exception and frame data as structured JSON; malformed traces return a readable tool error.

The server is intended to be launched by an MCP client. Its standard output is reserved for MCP messages.

## Example Input

```text
Exception in thread "main" java.lang.IllegalStateException: request failed
    at com.example.Client.send(Client.java:54)
Caused by: java.net.ConnectException: Connection refused
    at java.base/sun.nio.ch.Net.connect0(Native Method)
```

## Development

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Roadmap

- [x] Rust core models and Java stack trace parsing.
- [x] MCP server for structured trace evidence.
- [ ] Codex debugging Skill.
- [ ] End-to-end integration and complete documentation.

## License

MIT
