use crate::types::Problem;

/// Format a problem as human-readable text for stdout display.
pub fn format_human(problem: &Problem) -> String {
    let mut out = String::new();

    // Header
    out.push_str(&format!(
        "┌─ Problem #{}: {} ─────────────────────\n",
        problem.id, problem.title
    ));
    out.push_str(&format!(
        "│ Time: {}   Memory: {}\n",
        problem.time_limit, problem.memory_limit
    ));

    // Description (first 200 chars)
    if !problem.description.is_empty() {
        let desc_short: String = problem.description.chars().take(200).collect();
        out.push_str("│\n│ Description:\n");
        if problem.description.len() > 200 {
            out.push_str(&format!("│   {}...\n", desc_short));
        } else {
            out.push_str(&format!("│   {}\n", desc_short));
        }
    }

    // Input
    if !problem.input_description.is_empty() {
        out.push_str("│\n│ Input:\n");
        out.push_str(&format!("│   {}\n", problem.input_description));
    }

    // Output
    if !problem.output_description.is_empty() {
        out.push_str("│\n│ Output:\n");
        out.push_str(&format!("│   {}\n", problem.output_description));
    }

    // Constraints
    if !problem.constraints.is_empty() {
        out.push_str("│\n│ Constraints:\n");
        for c in &problem.constraints {
            out.push_str(&format!("│   • {}\n", c));
        }
        // Show parsed constraints
        for pc in &problem.parsed_constraints {
            out.push_str(&format!(
                "│     {}: [{} — {}]\n",
                pc.variable,
                pc.min.as_deref().unwrap_or("?"),
                pc.max.as_deref().unwrap_or("?")
            ));
        }
    }

    // Examples
    if !problem.examples.is_empty() {
        out.push_str("│\n│ Examples:\n");
        for (i, ex) in problem.examples.iter().enumerate() {
            let label = if problem.examples.len() > 1 {
                format!("Example #{}", i + 1)
            } else {
                "Example".to_string()
            };
            out.push_str(&format!("│\n│   {} — Input:\n", label));
            for line in ex.input.lines() {
                out.push_str(&format!("│     > {}\n", line));
            }
            out.push_str(&format!("│   {} — Output:\n", label));
            for line in ex.output.lines() {
                out.push_str(&format!("│     < {}\n", line));
            }
        }
    }

    out.push_str("└──────────────────────────────────────\n");
    out
}

/// Format a problem as JSON.
pub fn format_json(problem: &Problem) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(problem)
}
