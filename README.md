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

There is no standalone CLI command yet; the current executable is the MCP server.

## MCP Setup

Configure an MCP client to launch the server as a subprocess over stdio. For clients that use
the `mcpServers` configuration shape, for example:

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

## Codex Debugging Skill

This repository includes the `perven-debugging` Skill at `.agents/skills/perven-debugging/SKILL.md`. Invoke it with `$perven-debugging` when investigating a Java exception with Perven MCP configured.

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

## Parser Evaluation

Run the reproducible golden and mutation evaluation with:

```bash
cargo run --bin perven-evaluate -- \
  --manifest evaluation/datasets/v1/manifest.json \
  --output-dir evaluation/reports
```

The command writes `evaluation.json` and `evaluation.md`. It compares typed parser results with the separate expected JSON files, reports parse success, exact structural and field metrics, frame precision/recall/F1, malformed error matches, panics, and a descriptive Defects4J-to-external accuracy gap. It also validates split lineage and replays deterministic synthetic mutations against their checked-in input and expected-output files.

Metric denominators are explicit in the report. Parse Success Rate covers only valid, supported traces. Exception Extraction Accuracy matches exception type and message at each cause/suppressed tree path. Frame precision, recall, and F1 use exact frame identities (exception path, class, method, and source) as a multiset; exact structural accuracy additionally checks frame order. Source Location Accuracy checks sources at corresponding frame positions. Cause and suppressed accuracy compare relation paths and exception labels. Panic Rate is caught panics divided by all cases. The generalization gap is Defects4J exact structural accuracy minus external exact structural accuracy, in percentage points; it is descriptive and can reflect dataset composition.

The versioned dataset contains compact, manually checked golden subsets: the full imported Defects4J corpus does not yet have expected outputs and is not included in exact-accuracy denominators. It labels Defects4J development and held-out groups, external project excerpts, and synthetic robustness cases separately. Synthetic cases are explicitly marked and are not counted as real-world generalization data. The current Defects4J held-out groups were selected after the parser had already been evaluated against the full imported corpus, so they are separated for reproducibility but are not an untouched blind test. External excerpts include source links and line references. Reports record dataset, parser, and evaluator fingerprints. The evaluator is a separate binary; the MCP server's stdout behavior is unchanged.

### Current Results

The versioned golden set currently reports **100% Parse Success Rate (14/14 valid, supported traces)** and **100% exact structural accuracy (14/14)**. A separate Bugs.jar smoke sample reports **100% parse success (5/5 traces)** across Accumulo `ACCUMULO-151`, Camel `CAMEL-6889`, and Jackrabbit Oak `OAK-3763`. The Bugs.jar figure measures parser acceptance only; those traces do not yet have independently verified golden outputs, and this sample is not a full Bugs.jar evaluation. The source logs are available for [ACCUMULO-151](https://github.com/ucd-plse/On-the-Reproducibility/blob/master/section-2/first-run/bugs-dot-jar/original/bugs-dot-jar_ACCUMULO-151_b007b22e.log), [CAMEL-6889](https://github.com/ucd-plse/On-the-Reproducibility/blob/master/section-2/first-run/bugs-dot-jar/original/bugs-dot-jar_CAMEL-6889_cd40b712.log), and [OAK-3763](https://github.com/ucd-plse/On-the-Reproducibility/blob/master/section-2/first-run/bugs-dot-jar/original/bugs-dot-jar_OAK-3763_ab1a0cc2.log).

## Roadmap

- [x] Rust core models and Java stack trace parsing.
- [x] MCP server for structured trace evidence.
- [x] Codex debugging Skill.
- [x] End-to-end integration and current capability documentation.

## License

MIT
