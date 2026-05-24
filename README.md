# CSES Input Getter
100% vibe coded
> Extract input/output examples and constraints from [CSES](https://cses.fi/problemset/) problems directly from your terminal.

**cses-input-getter** fetches a CSES problem page, parses it into structured data, and lets you:

- 📄 **Read** the problem description, input/output format, and constraints
- 📊 **View** parsed constraints as structured `[min — max]` pairs (handles `1 ≤ n ≤ 10^6`, `x_i`, LaTeX `\le`, chained `1 ≤ a ≤ b ≤ n`, and more)
- 💾 **Generate** test case files from the examples (`.in` / `.sol`)
- 🗃️ **Export** everything as JSON for use in scripts or tools

## Usage

```
cses-input-getter <PROBLEM_ID> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `PROBLEM_ID` | CSES problem ID (e.g., `1068` for Weird Algorithm) |

### Options

| Option | Description |
|--------|-------------|
| `-f, --file <FILE>` | Load from a local HTML file (offline mode) |
| `-j, --json` | Output as JSON |
| `-t, --test-files` | Generate test files from examples |
| `--cpp` | Generate a C++ solution template with I/O boilerplate |
| `--name <NAME>` | Base name for generated files (used with `-t` or `--cpp`; defaults to problem ID for `--cpp`) |
| `--in <EXT>` | Input file extension (default: `in`) |
| `--sol <EXT>` | Solution/output file extension (default: `sol`) |
| `-o, --output-dir <DIR>` | Output directory for generated files (default: `.`) |
| `-h, --help` | Print help |

### Examples

```bash
# Basic usage — pretty-print problem info
$ cses-input-getter 1068

# JSON output for scripting
$ cses-input-getter 1647 --json

# Generate test files with default extensions
$ cses-input-getter 1068 -t --name=1
#   → 1.in   (contains "3")
#   → 1.sol  (contains "3 10 5 16 8 4 2 1")

# Custom file extensions
$ cses-input-getter 1068 -t --name=2 --sol=sl --in=i
#   → 2.i
#   → 2.sl

# Generate a C++ solution template with I/O boilerplate
$ cses-input-getter 1647 --cpp
#   → 1647.cpp  (with includes, main(), variable declarations, reading code)

# Custom name for the C++ template
$ cses-input-getter 1068 --cpp --name=weird
#   → weird.cpp

# Output template to a subdirectory
$ cses-input-getter 1647 --cpp -o ./solutions
#   → solutions/1647.cpp

# Multiple examples are numbered sequentially
$ cses-input-getter 1193 -t --name=prob

# Output to a subdirectory
$ cses-input-getter 1666 -t --name=graph -o ./tests

# Offline mode — parse a saved HTML file
$ cses-input-getter 1068 -f problem.html

# Combine flags
$ cses-input-getter 1647 -j -t --name=qry -o ./test_cases
```

## Output Formats

### Human-readable (default)

```
┌─ Problem #1068: Weird Algorithm ─────────────────────
│ Time: Time limit: 1.00 s   Memory: Memory limit: 512 MB
│
│ Description:
│   Consider an algorithm that takes as input a positive integer n...
│
│ Input:
│   The only input line contains an integer n.
│
│ Output:
│   Print the values that the algorithm produces...
│
│ Constraints:
│   • 1 ≤ n ≤ 10^6
│     n: [1 — 10^6]
│
│ Examples:
│
│   Example — Input:
│     > 3
│   Example — Output:
│     < 3 10 5 16 8 4 2 1
└──────────────────────────────────────
```

### JSON (`--json`)

```json
{
  "id": 1647,
  "title": "Static Range Minimum Queries",
  "time_limit": "Time limit: 1.00 s",
  "memory_limit": "Memory limit: 512 MB",
  "description": "...",
  "input_description": "The first input line contains two integers n and q...",
  "output_description": "Print the answer to each query...",
  "constraints": [
    "1 \\le n,q \\le 2 \\cdot 10^5",
    "1 \\le x_i \\le 10^9",
    "1 \\le a \\le b \\le n"
  ],
  "parsed_constraints": [
    { "variable": "n", "min": "1", "max": "2 x 10^5", "raw": "1 \\le n,q \\le 2 \\cdot 10^5" },
    { "variable": "q", "min": "1", "max": "2 x 10^5", "raw": "1 \\le n,q \\le 2 \\cdot 10^5" },
    { "variable": "x_i", "min": "1", "max": "10^9", "raw": "1 \\le x_i \\le 10^9" },
    { "variable": "a", "min": "1", "max": "n", "raw": "1 \\le a \\le b \\le n" },
    { "variable": "b", "min": "1", "max": "n", "raw": "1 \\le a \\le b \\le n" }
  ],
  "examples": [
    {
      "input": "8 4\n3 2 4 5 1 1 5 3\n2 4\n5 6\n1 8\n3 3",
      "output": "2\n1\n1\n4"
    }
  ]
}
```

## Installation

### From source

```bash
git clone https://github.com/yourusername/cses-input-getter
cd cses-input-getter
cargo build --release
# Binary at ./target/release/cses-input-getter
```

### From anywhere

```bash
cargo install --path .
# Now available as: cses-input-getter
```

## Project Structure

```
src/
├── main.rs        — CLI entry point (clap arg parsing, orchestration)
├── types.rs       — Problem, ParsedConstraint, Example data structures
├── fetcher.rs     — HTTP fetch (reqwest) or local file read
├── parser.rs      — HTML parsing via scraper (sections, limits, examples)
├── constraint.rs  — Regex-based constraint parsing (LaTeX, chained, etc.)
├── example.rs     — <pre> block extraction utility
├── format.rs      — Human-readable and JSON output formatting
└── writer.rs      — Test file generation to disk
```

## Constraint Parsing Capabilities

| Input | Result |
|-------|--------|
| `1 ≤ n ≤ 10^6` | `n: [1 — 10^6]` |
| `1 \le n \le 10^6` (LaTeX) | `n: [1 — 10^6]` |
| `1 \le n,q \le 2 \cdot 10^5` (multi-var + LaTeX) | `n: [1 — 2 x 10^5]`, `q: [1 — 2 x 10^5]` |
| `1 ≤ n,m ≤ 1000` (comma-separated) | `n: [1 — 1000]`, `m: [1 — 1000]` |
| `1 ≤ x_i ≤ 10^9` (underscore variables) | `x_i: [1 — 10^9]` |
| `1 ≤ a ≤ b ≤ n` (chained) | `a: [1 — n]`, `b: [1 — n]` |
| `x \ge 1` (single-bound) | `x: [1 — ?]` |
| `1 <= n <= 10^6` (ASCII symbols) | `n: [1 — 10^6]` |
| `1 ≤ a,b ≤ n` (mixed) | `a: [1 — n]`, `b: [1 — n]` |

## Development

```bash
# Run tests
cargo test

# Run with a specific problem
cargo run -- 1068

# Run with JSON output
cargo run -- 1647 --json

# Generate test files
cargo run -- 1068 -t --name=ex
```

## License

MIT
