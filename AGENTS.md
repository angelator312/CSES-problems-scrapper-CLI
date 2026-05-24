# AGENTS.md — Project Guide for AI Assistants

This file documents conventions, architecture, and patterns for the `cses-input-getter` project. AI agents editing code in this project should follow these guidelines.

## Project Overview

A Rust CLI tool that fetches CSES problem pages, parses them into structured data (sections, constraints, examples), and generates test files and solution templates.

```
cses-input-getter <PROBLEM_ID> [OPTIONS]
```

## Module Architecture

```
src/
├── main.rs        — CLI entry point (clap), orchestration, integration tests
├── types.rs       — Problem, ParsedConstraint, Example structs (all Serialize)
├── fetcher.rs     — HTTP fetch (reqwest blocking) or local file read
├── parser.rs      — HTML parsing via scraper (section state machine)
├── constraint.rs  — Regex-based constraint parsing (LaTeX, chained, etc.)
├── example.rs     — <pre> block extraction utility (dead code, kept for tests)
├── format.rs      — Human-readable (box-drawing) and JSON (serde_json) output
├── writer.rs      — Test file generation (.in/.sol) to disk
└── template.rs    — C++ solution template generation (--cpp flag)
```

**Data flow:** `fetch_html()` → `parse_problem()` → `format_{human,json}()` / `write_test_files()` / `generate_cpp()`

## Key Conventions

### Error handling
- Use `Box<dyn std::error::Error>` for error returns in public functions.
- In `main.rs`, match on `Err` variants and call `process::exit(1)` with descriptive messages to stderr.
- In parsers, use `Option` returns + `ok_or()` conversion rather than unwrap on external input.

### Vector types
- IMPORTANT: Use `Vec<String>` (not `Vec<&str>`) throughout — the project stores owned strings since all data comes from parsed HTML. Never introduce lifetime parameters to core types.
- The `Problem` struct owns all its data; no references.

### HTML parsing (`parser.rs`)
- Uses the `scraper` crate. Parse with `Html::parse_document()`, select with `Selector::parse()`.
- The section-based parser (`parse_md_content`) is a state machine that tracks which `<h1>` section we're in (`Description`, `Input`, `Output`, `Constraints`, `ExampleSection`).
- **Section heading detection:** check `heading_lower.contains("input")`, `contains("output")`, `contains("constraint")`, `contains("example")`.
- **Constraints:** extract `<li>` text from `<ul>`/`<ol>` under the Constraints heading.
- **Examples:** collect `<pre>` block texts and pair them sequentially (even-indexed = input, odd-indexed = output) via `pair_examples()`.
- Time/memory limits come from `ul.task-constraints` list items.

### Constraint parsing (`constraint.rs`)
- **Normalization first:** replace LaTeX `\le`→`≤`, `\ge`→`≥`, `\lt`→`<`, `\gt`→`>`, `\cdot`→`x` before regex matching.
- **Parse priority:** two-bound (`1 ≤ n ≤ 10^6`) → single-bound (`n ≥ 1`) → chained (`1 ≤ a ≤ b ≤ n`) → raw fallback (empty variable).
- Regex character class for multiplication operators: `[·*×x]`.
- Variable regex must include underscores: `[a-zA-Z_][a-zA-Z0-9_]*` to match `x_i`.
- Chained constraints are detected by excluding inequality operators from the two-bound regex's max capture group: `([^≤≥<>]+)` instead of `(.+)`.

### Template generation (`template.rs`)
- Variables classified into: **size** (`n,m,q,k,t`), **array** (contains `_` like `x_i`), **other** (like `a,b`).
- Size variables → `int`, arrays → `ll`, others → `int`.
- Reading order: size vars → arrays → query loop (if `q` present) → remaining scalars.
- If 2+ size vars and no arrays/others → add fallback comment about grid/edges.

### CLI flags (`main.rs`)
- Use `clap` derive API. Boolean flags use `#[arg(long = "flag-name")]`.
- `--name` is **required** with `-t`/`--test-files` (validated at start of `main()`).
- `--cpp` falls back to problem ID if `--name` not provided.
- `--output-dir` applies to both test files and C++ templates.
- When generating file names, `name` is owned (not a borrow from CLI) to avoid lifetime issues: `cli.name.clone().unwrap_or_else(...)`.

### Testing
- **Integration tests** live in `main.rs` under `#[cfg(test)] mod integration_tests`. They parse HTML fixtures from `test_data/` directory.
- **Unit tests** live in each module's `#[cfg(test)] mod tests`.
- **Dead code:** `example.rs`'s `extract_examples` is kept only for tests (`#[allow(dead_code)]`). `constraint.rs`'s `is_large_bound` is also dead code kept as a utility.
- **Fixtures:** 6 HTML snapshots in `test_data/` (problems 1068, 1083, 1647, 1192, 1666, 1633). When adding new integration tests, first save the HTML with `curl -s https://cses.fi/problemset/task/{id} > test_data/{id}.html`.
- **Helper:** `parse_fixture(id)` reads and parses a fixture — reusable across all integration tests.
- Test names: `test_{problem_short_name}_{aspect}` (e.g., `test_weird_algorithm_constraints`).

## Common Patterns

### Adding a new output format
1. Add the format function to `format.rs` (or a new module if complex).
2. Add a CLI flag in `main.rs` (e.g., `#[arg(long = "markdown")]`).
3. Add the output step in `main()` after parsing (before test generation).
4. Add integration tests in `main.rs` `mod integration_tests` calling `parse_fixture()`.

### Adding a new file generator (like a new language template)
1. Create `src/{name}.rs` with a `generate_{lang}()` function and `write_{lang}_template()`.
2. Add `mod {name};` to `main.rs`.
3. Add CLI flag.
4. Add the write call in `main()`.
5. Add unit tests in the new module with `make_problem()` helper.
6. Add integration tests in `main.rs` `mod integration_tests` using `parse_fixture()`.

### Modifying constraint parsing
- Always normalize before regex matching.
- Test with both Unicode (`≤`) and LaTeX (`\le`) forms.
- Test chained constraints (`1 ≤ a ≤ b ≤ n`).
- Ensure single-bound fallback is tested.
- ✅ Run `cargo test` to verify all tests pass.

## Dependencies

| Crate | Purpose |
|-------|---------|
| `clap` (derive) | CLI argument parsing |
| `reqwest` (blocking) | HTTP client |
| `scraper` | HTML parsing |
| `serde` + `serde_json` | JSON serialization |
| `regex` | Constraint regex parsing |

## File Naming Conventions

- Test files: `{name}.{ext}` (e.g., `1.in`, `1.sol`). Multiple examples: `{name}_{n}.{ext}`.
- C++ templates: `{name}.cpp` (defaults to `{problem_id}.cpp` when no `--name`).
- Test fixtures: `{problem_id}.html` in `test_data/`.

## Build & Test Commands

```bash
cargo build              # Build
cargo test               # Run all tests
cargo run -- 1068        # Run with problem 1068
cargo run -- 1647 --json
cargo run -- 1068 -t --name=ex
cargo run -- 1647 --cpp
```
