use crate::types::{ParsedConstraint, Problem};

// ─────────────────────────────────────────────────────────
// Internal helpers
// ─────────────────────────────────────────────────────────

struct VarDef {
    name: String,
    cpp_type: String,
    is_size: bool,
    is_array: bool,
    min: Option<String>,
    max: Option<String>,
}

/// Determine if a variable name is likely a "size" variable (single letter, common in CSES).
fn is_size_name(name: &str) -> bool {
    matches!(name, "n" | "m" | "q" | "k" | "t")
}

/// Infer C++ type from a parsed constraint.
fn infer_type(pc: &ParsedConstraint, is_array: bool) -> &'static str {
    // Size variables are always int
    if is_size_name(&pc.variable) {
        return "int";
    }
    // Array elements benefit from ll (avoids overflow in calculations)
    if is_array {
        return "ll";
    }
    // Query/index variables are int
    "int"
}

/// Collect all unique variables from parsed constraints and classify them.
fn collect_vars(problem: &Problem) -> Vec<VarDef> {
    let mut seen = Vec::new();
    for pc in &problem.parsed_constraints {
        if seen.iter().any(|v: &VarDef| v.name == pc.variable) {
            continue;
        }
        let is_array = pc.variable.contains('_');
        let is_size = is_size_name(&pc.variable);
        seen.push(VarDef {
            name: pc.variable.clone(),
            cpp_type: infer_type(pc, is_array).to_string(),
            is_size,
            is_array,
            min: pc.min.clone(),
            max: pc.max.clone(),
        });
    }
    // Sort: size vars first, then arrays, then other
    seen.sort_by_key(|v| match (v.is_size, v.is_array) {
        (true, _) => 0,
        (false, true) => 1,
        (false, false) => 2,
    });
    seen
}

// ─────────────────────────────────────────────────────────
// Code generation helpers
// ─────────────────────────────────────────────────────────

fn generate_header(problem: &Problem) -> String {
    let mut h = String::new();
    h.push_str(&format!("// Problem: {} (ID: {})\n", problem.title, problem.id));

    // Include example as a comment
    if let Some(ex) = problem.examples.first() {
        h.push_str("//\n");
        h.push_str("// Example input:\n");
        for line in ex.input.lines() {
            h.push_str(&format!("//   {}\n", line));
        }
        h.push_str("// Expected output:\n");
        for line in ex.output.lines() {
            h.push_str(&format!("//   {}\n", line));
        }
    }

    h.push('\n');
    h.push_str("#include <bits/stdc++.h>\n");
    h.push_str("using namespace std;\n\n");
    h.push_str("using ll = long long;\n\n");
    h.push_str("int main() {\n");
    h.push_str("    ios::sync_with_stdio(false);\n");
    h.push_str("    cin.tie(nullptr);\n");
    h
}

/// Generate reading code for size variables (n, m, q, etc.).
fn generate_size_reads(sizes: &[&VarDef], out: &mut String) {
    if sizes.is_empty() {
        return;
    }

    // Show bounds as comment for each
    for v in sizes {
        let range = format!(
            "{} ∈ [{} — {}]",
            v.name,
            v.min.as_deref().unwrap_or("?"),
            v.max.as_deref().unwrap_or("?")
        );
        out.push_str(&format!("    // {}\n", range));
    }

    // All size vars are 'int', so we can read them together
    let names: Vec<&str> = sizes.iter().map(|v| v.name.as_str()).collect();
    if names.len() == 1 {
        out.push_str(&format!("    int {};\n", names[0]));
        out.push_str(&format!("    cin >> {};\n", names[0]));
    } else {
        out.push_str(&format!("    int {};\n", names.join(", ")));
        out.push_str(&format!("    cin >> {};\n", names.join(" >> ")));
    }
    out.push('\n');
}

/// Generate reading code for an array variable (e.g. x_i → vector<ll> x(n)).
fn generate_array_read(v: &VarDef, size_names: &[&str], out: &mut String) {
    // Extract array name (part before underscore)
    let parts: Vec<&str> = v.name.splitn(2, '_').collect();
    let array_name = parts[0];

    // Determine size: use 'n' if present, otherwise the first size var
    let size_var = if size_names.contains(&"n") {
        "n"
    } else {
        size_names.first().copied().unwrap_or("n")
    };

    let range = format!(
        "{} ∈ [{} — {}]",
        v.name,
        v.min.as_deref().unwrap_or("?"),
        v.max.as_deref().unwrap_or("?")
    );
    out.push_str(&format!("    // {}  →  vector<{}> {}({});\n", range, v.cpp_type, array_name, size_var));
    out.push_str(&format!("    vector<{}> {}({});\n", v.cpp_type, array_name, size_var));
    out.push_str(&format!("    for (int i = 0; i < {}; i++) {{\n", size_var));
    out.push_str(&format!("        cin >> {}[i];\n", array_name));
    out.push_str("    }\n\n");
}

/// Generate a query loop when `q` is present with remaining variables.
fn generate_query_loop(others: &[&VarDef], out: &mut String) {
    if others.is_empty() {
        return;
    }

    let names: Vec<&str> = others.iter().map(|v| v.name.as_str()).collect();
    let range = format!(
        "{} ∈ [{} — {}]",
        names.join(", "),
        others[0].min.as_deref().unwrap_or("?"),
        others[0].max.as_deref().unwrap_or("?")
    );
    out.push_str(&format!("    // {}  →  read inside q-loop\n", range));
    out.push_str("    for (int i = 0; i < q; i++) {\n");

    // All query params are typically ints in CSES
    if names.len() == 1 {
        out.push_str(&format!("        int {};\n", names[0]));
    } else {
        out.push_str(&format!("        int {};\n", names.join(", ")));
    }

    out.push_str(&format!("        cin >> {};\n", names.join(" >> ")));
    out.push_str("        // TODO: process query\n");
    out.push_str("    }\n\n");
}

fn generate_remaining_scalars(others: &[&VarDef], out: &mut String) {
    if others.is_empty() {
        return;
    }

    for v in others {
        let range = format!(
            "{} ∈ [{} — {}]",
            v.name,
            v.min.as_deref().unwrap_or("?"),
            v.max.as_deref().unwrap_or("?")
        );
        out.push_str(&format!("    // {}\n", range));
        out.push_str(&format!("    {} {};\n", v.cpp_type, v.name));
        out.push_str(&format!("    cin >> {};\n", v.name));
    }
    out.push('\n');
}

// ─────────────────────────────────────────────────────────
// Public API
// ─────────────────────────────────────────────────────────

/// Generate a complete C++ solution template for the given problem.
///
/// The template includes:
/// - Problem header with example as a comment
/// - Standard `#include <bits/stdc++.h>` and `using namespace std`
/// - `ll` type alias for `long long`
/// - `main()` with I/O optimization boilerplate
/// - Variable declarations and reading code inferred from parsed constraints
pub fn generate_cpp(problem: &Problem) -> String {
    let all_vars = collect_vars(problem);

    let size_vars: Vec<&VarDef> = all_vars.iter().filter(|v| v.is_size && !v.is_array).collect();
    let array_vars: Vec<&VarDef> = all_vars.iter().filter(|v| v.is_array).collect();
    let other_vars: Vec<&VarDef> = all_vars.iter().filter(|v| !v.is_size && !v.is_array).collect();

    let has_q = size_vars.iter().any(|v| v.name == "q");
    let size_names: Vec<&str> = size_vars.iter().map(|v| v.name.as_str()).collect();

    let mut out = String::new();

    // ── Header ──
    out.push_str(&generate_header(problem));

    // ── Size variables ──
    generate_size_reads(&size_vars, &mut out);

    // ── Arrays ──
    for v in &array_vars {
        generate_array_read(v, &size_names, &mut out);
    }

    // ── Query loop (if q is present) ──
    if has_q && !other_vars.is_empty() {
        generate_query_loop(&other_vars, &mut out);
    } else if !other_vars.is_empty() {
        generate_remaining_scalars(&other_vars, &mut out);
    }

    // ── Fallback comment: if 2+ size vars and nothing else, suggest grid/edges ──
    if size_vars.len() >= 2 && array_vars.is_empty() && other_vars.is_empty() {
        out.push_str("    // TODO: read the rest of the input (grid / edges / array)\n\n");
    }

    // ── Solution placeholder ──
    out.push_str("    // TODO: implement solution\n\n");
    out.push_str("    return 0;\n");
    out.push_str("}\n");

    out
}

/// Write a C++ template file to disk.
pub fn write_cpp_template(
    problem: &Problem,
    base_name: &str,
    output_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs;
    use std::path::Path;

    let dir = Path::new(output_dir);
    fs::create_dir_all(dir)?;

    let cpp_path = dir.join(format!("{}.cpp", base_name));
    let code = generate_cpp(problem);
    fs::write(&cpp_path, &code)?;
    println!("  Wrote {}", cpp_path.display());
    Ok(())
}

// ─────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use crate::types::Example;

    use super::*;

    fn make_problem(
        id: u32,
        title: &str,
        parsed: Vec<ParsedConstraint>,
        examples: Vec<Example>,
    ) -> Problem {
        let constraints: Vec<String> = parsed.iter().map(|pc| pc.raw.clone()).collect();
        Problem {
            id,
            title: title.to_string(),
            time_limit: String::new(),
            memory_limit: String::new(),
            description: String::new(),
            input_description: String::new(),
            output_description: String::new(),
            constraints,
            parsed_constraints: parsed,
            examples,
        }
    }

    #[test]
    fn test_simple_problem_1068() {
        let problem = make_problem(
            1068,
            "Weird Algorithm",
            vec![ParsedConstraint {
                variable: "n".to_string(),
                min: Some("1".to_string()),
                max: Some("10^6".to_string()),
                raw: "1 ≤ n ≤ 10^6".to_string(),
            }],
            vec![Example {
                input: "3".to_string(),
                output: "3 10 5 16 8 4 2 1".to_string(),
            }],
        );
        let code = generate_cpp(&problem);
        assert!(code.contains("int n;"));
        assert!(code.contains("cin >> n;"));
        assert!(code.contains("Weird Algorithm"));
        assert!(code.contains("#include <bits/stdc++.h>"));
        assert!(code.contains("ios::sync_with_stdio"));
    }

    #[test]
    fn test_problem_with_array_1647() {
        let problem = make_problem(
            1647,
            "Static Range Minimum Queries",
            vec![
                ParsedConstraint {
                    variable: "n".to_string(),
                    min: Some("1".to_string()),
                    max: Some("2 x 10^5".to_string()),
                    raw: "1 \\le n,q \\le 2 \\cdot 10^5".to_string(),
                },
                ParsedConstraint {
                    variable: "q".to_string(),
                    min: Some("1".to_string()),
                    max: Some("2 x 10^5".to_string()),
                    raw: "1 \\le n,q \\le 2 \\cdot 10^5".to_string(),
                },
                ParsedConstraint {
                    variable: "x_i".to_string(),
                    min: Some("1".to_string()),
                    max: Some("10^9".to_string()),
                    raw: "1 \\le x_i \\le 10^9".to_string(),
                },
                ParsedConstraint {
                    variable: "a".to_string(),
                    min: Some("1".to_string()),
                    max: Some("n".to_string()),
                    raw: "1 \\le a \\le b \\le n".to_string(),
                },
                ParsedConstraint {
                    variable: "b".to_string(),
                    min: Some("1".to_string()),
                    max: Some("n".to_string()),
                    raw: "1 \\le a \\le b \\le n".to_string(),
                },
            ],
            vec![Example {
                input: "8 4\n3 2 4 5 1 1 5 3\n2 4\n5 6\n1 8\n3 3".to_string(),
                output: "2\n1\n1\n4".to_string(),
            }],
        );
        let code = generate_cpp(&problem);
        assert!(code.contains("int n, q;"), "should declare n,q together\n{}", code);
        assert!(code.contains("cin >> n >> q;"));
        assert!(code.contains("vector<ll> x(n);"), "should use ll for array\n{}", code);
        assert!(code.contains("cin >> x[i];"));
        assert!(code.contains("for (int i = 0; i < q; i++)"), "should have q-loop\n{}", code);
        assert!(code.contains("int a, b;"), "should declare a,b in loop\n{}", code);
    }

    #[test]
    fn test_grid_problem_1192() {
        let problem = make_problem(
            1192,
            "Counting Rooms",
            vec![
                ParsedConstraint {
                    variable: "n".to_string(),
                    min: Some("1".to_string()),
                    max: Some("1000".to_string()),
                    raw: "1 ≤ n,m ≤ 1000".to_string(),
                },
                ParsedConstraint {
                    variable: "m".to_string(),
                    min: Some("1".to_string()),
                    max: Some("1000".to_string()),
                    raw: "1 ≤ n,m ≤ 1000".to_string(),
                },
            ],
            vec![Example {
                input: "5 8\n########\n#..#...#\n########\n#..#...#\n########".to_string(),
                output: "3".to_string(),
            }],
        );
        let code = generate_cpp(&problem);
        assert!(code.contains("int n, m;"), "should declare n,m together\n{}", code);
        assert!(code.contains("cin >> n >> m;"));
        // Should have the grid/edges fallback comment
        assert!(code.contains("read the rest of the input"), "should have fallback comment\n{}", code);
    }

    #[test]
    fn test_empty_constraints() {
        let problem = make_problem(9999, "Empty Test", vec![], vec![]);
        let code = generate_cpp(&problem);
        // Should still generate valid boilerplate
        assert!(code.contains("#include <bits/stdc++.h>"));
        assert!(code.contains("return 0;"));
        assert!(code.contains("// TODO: implement solution"));
    }
}
