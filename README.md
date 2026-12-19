# Perven

> Follow the trace. Find the cause.

Perven is a lightweight stack trace analyzer written in Rust.

It parses Java stack traces, extracts exception information, analyzes stack frames, and identifies application-level locations.

## Features

- **Stack Trace Parsing** — Parse Java exception stack traces.
- **Exception Analysis** — Extract exception types and messages.
- **Cause Chain Analysis** — Understand nested exceptions through `Caused by`.
- **Frame Classification** — Separate application and external library frames.
- **Source Location Extraction** — Extract class, method, file, and line information.
- **JSON Export** — Export structured analysis results.

## Installation

### From Source

```bash
git clone https://github.com/paralichthys/perven.git
cd perven
cargo install --path .
```

## Usage

### Analyze a Stack Trace

```bash
perven analyze trace.txt
```

### Export as JSON

```bash
perven analyze trace.txt --format json
```

### Filter Application Frames

```bash
perven analyze trace.txt --filter application
```

## Example

Input:

```text
Exception in thread "main" java.lang.NullPointerException:
    at com.example.Chart.render(Chart.java:152)
    at com.example.Main.main(Main.java:20)
Caused by: java.lang.IllegalArgumentException: Invalid input
    at com.example.Chart.validate(Chart.java:87)
```

Output:

```text
Perven - Stack Trace Analyzer

Exception
  Type: java.lang.NullPointerException

Stack Frames
  1. com.example.Chart.render
     Chart.java:152

  2. com.example.Main.main
     Main.java:20

Caused By
  java.lang.IllegalArgumentException
  Message: Invalid input

Analysis
  Total Frames: 2
  Application Frames: 2
```

## Development

Requirements:

- Rust
- Cargo

Build:

```bash
cargo build
```

Run tests:

```bash
cargo test
```

Format:

```bash
cargo fmt --check
```

Lint:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

## Roadmap

- [x] Project initialization
- [ ] Java Stack Trace Parser
- [ ] Exception Chain Analysis
- [ ] Stack Frame Classification
- [ ] JSON Export
- [ ] Integration Tests
- [ ] Initial Release
- [ ] Python Traceback Support

## License

MIT
