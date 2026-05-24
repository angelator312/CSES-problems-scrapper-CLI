mod constraint;
mod example;
mod fetcher;
mod format;
mod parser;
mod template;
mod types;
mod writer;

use clap::Parser;
use std::process;

/// Extract input/output examples and constraints from CSES problems.
/// Generate test files, solution templates, and export to JSON.
#[derive(Parser, Debug)]
#[command(name = "cses-input-getter", about = "Extract input/output examples and constraints from CSES problems", version)]
struct Cli {
    /// CSES problem ID (e.g., 1068)
    problem_id: u32,

    /// Load from local HTML file instead of fetching from cses.fi
    #[arg(short = 'f', long = "file")]
    file: Option<String>,

    /// Output as JSON
    #[arg(short = 'j', long = "json")]
    json: bool,

    /// Generate test files from examples
    #[arg(short = 't', long = "test-files")]
    test_files: bool,

    /// Generate a C++ solution template with I/O boilerplate
    #[arg(long = "cpp")]
    cpp: bool,

    /// Base name for generated files (used with --test-files or --cpp)
    #[arg(long = "name")]
    name: Option<String>,

    /// Input file extension (default: "in")
    #[arg(long = "in", default_value = "in")]
    in_ext: String,

    /// Solution/output file extension (default: "sol")
    #[arg(long = "sol", default_value = "sol")]
    sol_ext: String,

    /// Output directory for generated files (default: current directory)
    #[arg(short = 'o', long = "output-dir", default_value = ".")]
    output_dir: String,
}

fn main() {
    let cli = Cli::parse();

    // Validate: --name is required with --test-files
    if cli.test_files && cli.name.is_none() {
        eprintln!("Error: --name is required when using --test-files (-t)");
        eprintln!("Usage example: cses-input-getter {} -t --name=1", cli.problem_id);
        process::exit(1);
    }

    // Step 1: Fetch the HTML
    println!("Fetching problem #{}...", cli.problem_id);
    let html = match fetcher::fetch_html(cli.problem_id, cli.file.as_deref()) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("Error fetching problem: {}", e);
            process::exit(1);
        }
    };

    // Step 2: Parse the HTML
    let problem = match parser::parse_problem(cli.problem_id, &html) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error parsing problem: {}", e);
            process::exit(1);
        }
    };

    // Step 3: Output
    if cli.json {
        match format::format_json(&problem) {
            Ok(json) => println!("{}", json),
            Err(e) => {
                eprintln!("Error formatting JSON: {}", e);
                process::exit(1);
            }
        }
    } else {
        print!("{}", format::format_human(&problem));
    }

    // Step 4: Generate test files if requested
    if cli.test_files {
        let name = cli.name.as_deref().unwrap();
        println!("\nGenerating test files...");
        if let Err(e) = writer::write_test_files(&problem, name, &cli.in_ext, &cli.sol_ext, &cli.output_dir) {
            eprintln!("Error writing test files: {}", e);
            process::exit(1);
        }
    }

    // Step 5: Generate C++ template if requested
    if cli.cpp {
        let name = cli.name.clone().unwrap_or_else(|| format!("{}", cli.problem_id));
        println!("\nGenerating C++ template...");
        if let Err(e) = template::write_cpp_template(&problem, &name, &cli.output_dir) {
            eprintln!("Error writing C++ template: {}", e);
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod integration_tests {
    use std::fs;

    /// Helper to read a test data HTML file and parse it.
    fn parse_fixture(id: u32) -> super::types::Problem {
        let path = format!("test_data/{}.html", id);
        let html = fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("Fixture not found: {}", path));
        super::parser::parse_problem(id, &html)
            .unwrap_or_else(|e| panic!("Failed to parse problem {}: {}", id, e))
    }

    // ──────────────────────────────────────────────
    // Problem 1068 — Weird Algorithm (simple I/O)
    // ──────────────────────────────────────────────
    #[test]
    fn test_weird_algorithm_title() {
        let p = parse_fixture(1068);
        assert_eq!(p.title, "Weird Algorithm");
    }

    #[test]
    fn test_weird_algorithm_limits() {
        let p = parse_fixture(1068);
        assert!(p.time_limit.contains("1.00"), "time_limit: {}", p.time_limit);
        assert!(p.memory_limit.contains("512"), "memory_limit: {}", p.memory_limit);
    }

    #[test]
    fn test_weird_algorithm_constraints() {
        let p = parse_fixture(1068);
        assert_eq!(p.constraints.len(), 1);
        let c = &p.parsed_constraints;
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].variable, "n");
        assert_eq!(c[0].min.as_deref(), Some("1"));
        assert_eq!(c[0].max.as_deref(), Some("10^6"));
    }

    #[test]
    fn test_weird_algorithm_example() {
        let p = parse_fixture(1068);
        assert_eq!(p.examples.len(), 1);
        assert_eq!(p.examples[0].input.trim(), "3");
        assert_eq!(p.examples[0].output.trim(), "3 10 5 16 8 4 2 1");
    }

    #[test]
    fn test_weird_algorithm_descriptions() {
        let p = parse_fixture(1068);
        assert!(p.input_description.contains("integer"));
        assert!(p.output_description.contains("all values"));
    }

    // ──────────────────────────────────────────────
    // Problem 1083 — Missing Number (array I/O)
    // ──────────────────────────────────────────────
    #[test]
    fn test_missing_number_title() {
        let p = parse_fixture(1083);
        assert_eq!(p.title, "Missing Number");
    }

    #[test]
    fn test_missing_number_example() {
        let p = parse_fixture(1083);
        assert_eq!(p.examples.len(), 1);
        assert!(p.examples[0].input.contains("5"), "input: {:?}", p.examples[0].input);
        assert!(p.examples[0].input.contains("2 3 1 5"));
        assert_eq!(p.examples[0].output.trim(), "4");
    }

    #[test]
    fn test_missing_number_constraints() {
        let p = parse_fixture(1083);
        assert!(!p.constraints.is_empty());
        // Should have a constraint like 2 ≤ n ≤ 2·10^5
        let has_n = p.parsed_constraints.iter().any(|c| c.variable == "n");
        assert!(has_n, "parsed_constraints: {:?}", p.parsed_constraints);
    }

    // ──────────────────────────────────────────────
    // Problem 1647 — Static Range Minimum Queries
    // (LaTeX \le notation, underscore vars, chained constraints)
    // ──────────────────────────────────────────────
    #[test]
    fn test_range_min_query_title() {
        let p = parse_fixture(1647);
        assert_eq!(p.title, "Static Range Minimum Queries");
    }

    #[test]
    fn test_range_min_query_latex_constraints() {
        let p = parse_fixture(1647);
        // Constraints should be parsed from LaTeX \le notation
        assert!(!p.constraints.is_empty(), "no constraints extracted");

        // Verify raw constraints contain LaTeX notation
        let all_raw = p.constraints.join(" ");
        assert!(all_raw.contains(r"\le") || all_raw.contains("≤"),
                "raw constraints don't contain le/≤: {:?}", p.constraints);

        // Check structured parsing
        let parsed = &p.parsed_constraints;
        assert!(parsed.len() >= 3, "expected 3+ constraints, got {}: {:?}", parsed.len(), parsed);

        // x_i should be parsed as a variable (underscore)
        let has_xi = parsed.iter().any(|c| c.variable == "x_i");
        assert!(has_xi, "x_i not found in parsed: {:?}", parsed);

        // n and q should both be parsed
        let has_n = parsed.iter().any(|c| c.variable == "n");
        let has_q = parsed.iter().any(|c| c.variable == "q");
        assert!(has_n, "n not found");
        assert!(has_q, "q not found");

        // a and b should both be parsed (from chained 1 ≤ a ≤ b ≤ n)
        let has_a = parsed.iter().any(|c| c.variable == "a");
        let has_b = parsed.iter().any(|c| c.variable == "b");
        assert!(has_a, "a not found in parsed: {:?}", parsed);
        assert!(has_b, "b not found in parsed: {:?}", parsed);
    }

    #[test]
    fn test_range_min_query_example() {
        let p = parse_fixture(1647);
        assert_eq!(p.examples.len(), 1);
        assert!(p.examples[0].input.contains("8 4"));
        assert!(p.examples[0].input.contains("3 2 4 5 1 1 5 3"));
        assert_eq!(p.examples[0].output.trim(), "2\n1\n1\n4");
    }

    // ──────────────────────────────────────────────
    // Problem 1192 — Counting Rooms (grid I/O)
    // ──────────────────────────────────────────────
    #[test]
    fn test_counting_rooms_title() {
        let p = parse_fixture(1192);
        assert_eq!(p.title, "Counting Rooms");
    }

    #[test]
    fn test_counting_rooms_example() {
        let p = parse_fixture(1192);
        assert_eq!(p.examples.len(), 1);
        assert!(p.examples[0].input.contains("5 8"));
        assert!(p.examples[0].input.contains("########"));
        assert_eq!(p.examples[0].output.trim(), "3");
    }

    #[test]
    fn test_counting_rooms_constraints() {
        let p = parse_fixture(1192);
        // Should have n,m ≤ 1000
        let has_n = p.parsed_constraints.iter().any(|c| c.variable == "n");
        let has_m = p.parsed_constraints.iter().any(|c| c.variable == "m");
        assert!(has_n, "no n in constraints");
        assert!(has_m, "no m in constraints");
    }

    // ──────────────────────────────────────────────
    // Problem 1666 — Building Roads (graph I/O)
    // ──────────────────────────────────────────────
    #[test]
    fn test_building_roads_title() {
        let p = parse_fixture(1666);
        assert_eq!(p.title, "Building Roads");
    }

    #[test]
    fn test_building_roads_example() {
        let p = parse_fixture(1666);
        assert_eq!(p.examples.len(), 1);
        assert!(p.examples[0].input.contains("4 2"));
        assert!(p.examples[0].input.contains("1 2"));
        assert!(p.examples[0].input.contains("3 4"));
        assert!(p.examples[0].output.contains("1"));
        assert!(p.examples[0].output.contains("2 3"));
    }

    #[test]
    fn test_building_roads_constraints() {
        let p = parse_fixture(1666);
        let has_n = p.parsed_constraints.iter().any(|c| c.variable == "n");
        let has_m = p.parsed_constraints.iter().any(|c| c.variable == "m");
        assert!(has_n, "no n in constraints: {:?}", p.parsed_constraints);
        assert!(has_m, "no m in constraints: {:?}", p.parsed_constraints);
    }

    // ──────────────────────────────────────────────
    // Problem 1633 — Dice Combinations (DP)
    // ──────────────────────────────────────────────
    #[test]
    fn test_dice_combinations_title() {
        let p = parse_fixture(1633);
        assert_eq!(p.title, "Dice Combinations");
    }

    #[test]
    fn test_dice_combinations_example() {
        let p = parse_fixture(1633);
        assert_eq!(p.examples.len(), 1);
        assert_eq!(p.examples[0].input.trim(), "3");
        assert_eq!(p.examples[0].output.trim(), "4");
    }

    #[test]
    fn test_dice_combinations_constraints() {
        let p = parse_fixture(1633);
        let has_n = p.parsed_constraints.iter().any(|c| c.variable == "n");
        assert!(has_n, "no n in constraints: {:?}", p.parsed_constraints);
    }

    // ──────────────────────────────────────────────
    // Cross-cutting: JSON serialization round-trips
    // ──────────────────────────────────────────────
    #[test]
    fn test_json_serialization_1068() {
        let p = parse_fixture(1068);
        let json = super::format::format_json(&p).expect("JSON serialization failed");
        // Basic sanity: JSON should contain key fields
        assert!(json.contains("\"title\""), "JSON missing title");
        assert!(json.contains("\"examples\""), "JSON missing examples");
        assert!(json.contains("\"constraints\""), "JSON missing constraints");
        assert!(json.contains("\"parsed_constraints\""), "JSON missing parsed_constraints");
        assert!(json.contains("\"Weird Algorithm\""), "JSON missing title value");
    }

    #[test]
    fn test_json_serialization_1647() {
        let p = parse_fixture(1647);
        let json = super::format::format_json(&p).expect("JSON serialization failed");
        assert!(json.contains("\"x_i\""), "JSON missing x_i in parsed constraints");
        assert!(json.contains("\"Static Range Minimum Queries\""), "JSON missing title");
    }

    // ──────────────────────────────────────────────
    // Edge case: empty HTML
    // ──────────────────────────────────────────────
    #[test]
    fn test_empty_html_returns_error() {
        let result = super::parser::parse_problem(0, "");
        assert!(result.is_err(), "empty HTML should produce an error");
    }

    #[test]
    fn test_malformed_html_returns_error() {
        let result = super::parser::parse_problem(0, "<html><body>no problem content here</body></html>");
        // No <title> tag exists, so parsing should fail
        assert!(result.is_err(), "expected error for HTML without title tag");
    }
}
