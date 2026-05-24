use regex::Regex;

use crate::types::ParsedConstraint;

/// Parse a list of raw constraint strings (one per `<li>`) into structured constraints.
pub fn parse_constraint_list(raw_lines: &[String]) -> Vec<ParsedConstraint> {
    let mut results = Vec::new();
    for line in raw_lines {
        results.extend(parse_constraint_line(line));
    }
    results
}

/// Parse a single constraint string like `"1 ≤ n ≤ 10^6"` or `"1 \\le x_i \\le 10^9"`.
///
/// Handles:
/// - Unicode ≤/≥ symbols
/// - LaTeX `\\le`, `\\ge`, `\\lt`, `\\gt` notation
/// - `<=`, `>=` symbols
/// - Variables with underscores (e.g., `x_i`)
/// - Comma-separated variables (e.g., `n,m`)
/// - Chained constraints (e.g., `1 ≤ a ≤ b ≤ n`)
fn parse_constraint_line(line: &str) -> Vec<ParsedConstraint> {
    let raw = line.trim().to_string();
    if raw.is_empty() {
        return Vec::new();
    }

    // Normalize LaTeX math notation into Unicode symbols
    let normalized = raw
        .replace(r"\le", "≤")
        .replace(r"\ge", "≥")
        .replace(r"\lt", "<")
        .replace(r"\gt", ">")
        .replace(r"\cdot", "x");

    // Try the standard two-bound pattern first (handles most cases)
    if let Some(results) = try_parse_two_bound(&normalized, &raw) {
        return results;
    }

    // Fallback: try single-bound pattern like `n \ge 1` or `x \ge 0`
    if let Some(results) = try_parse_single_bound(&normalized, &raw) {
        return results;
    }

    // Fallback: try parsing as a chained constraint (3+ bounds)
    if let Some(results) = try_parse_chained(&normalized, &raw) {
        return results;
    }

    // Fallback: return raw text with no parsed data
    vec![ParsedConstraint {
        variable: String::new(),
        min: None,
        max: None,
        raw,
    }]
}

/// Try to parse a standard two-bound constraint like `1 ≤ n ≤ 10^6`.
///
/// Pattern: `{min} ≤ {vars} ≤ {max}`
/// Where `{vars}` can be comma-separated: `n` or `n,m` or `x_i,y_j`
fn try_parse_two_bound(normalized: &str, raw: &str) -> Option<Vec<ParsedConstraint>> {
    // Pattern:
    //   Group 1 (min): number, possibly with · scaling (e.g. "1", "2·10^5")
    //   Group 2 (vars): comma-separated variable names (allow underscores)
    //   Group 3 (max): the upper bound expression (captures only non-operator chars
    //                   to avoid matching chained constraints like "1 ≤ a ≤ b ≤ n")
    let pattern = r"^\s*([\d]+(?:\s*[·*×x]\s*[\d^]+)?)\s*[≤<>=]+\s*([a-zA-Z_][a-zA-Z0-9_]*(?:\s*,\s*[a-zA-Z_][a-zA-Z0-9_]*)*)\s*[≤<>=]+\s*([^≤≥<>]+)\s*$";

    let re = Regex::new(pattern).unwrap();
    let caps = re.captures(normalized)?;

    let min_str = caps.get(1).unwrap().as_str().trim().to_string();
    let vars_str = caps.get(2).unwrap().as_str().trim();
    let max_str = caps.get(3).unwrap().as_str().trim().to_string();

    let variables: Vec<&str> = vars_str.split(',').map(|v| v.trim()).filter(|v| !v.is_empty()).collect();
    if variables.is_empty() {
        return None;
    }

    let results = variables
        .into_iter()
        .map(|var| ParsedConstraint {
            variable: var.to_string(),
            min: Some(min_str.clone()),
            max: Some(max_str.clone()),
            raw: raw.to_string(),
        })
        .collect();

    Some(results)
}

/// Try to parse a chained constraint like `1 ≤ a ≤ b ≤ n`.
///
/// Approach: split on ≤/≥, first element is global min, last is global max,
/// middle elements are variables. Each variable gets the global min and max.
///
/// Try to parse a single-bound constraint like `n ≥ 1` or `x_i \ge 0`.
///
/// Pattern: `{var} ≥ {bound}` — variable on the left, bound on the right.
fn try_parse_single_bound(normalized: &str, raw: &str) -> Option<Vec<ParsedConstraint>> {
    let pattern = r"^\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*[≥>=]+\s*([\d][\dx^*\s]*)\s*$";
    let re = Regex::new(pattern).unwrap();
    let caps = re.captures(normalized)?;

    let var = caps.get(1).unwrap().as_str().trim().to_string();
    let bound = caps.get(2).unwrap().as_str().trim().to_string();

    Some(vec![ParsedConstraint {
        variable: var,
        min: Some(bound),
        max: None,
        raw: raw.to_string(),
    }])
}

/// Try to parse a chained constraint like `1 ≤ a ≤ b ≤ n`.
///
/// Approach: split on ≤/≥, first element is global min, last is global max,
/// middle elements are variables. Each variable gets the global min and max.
///
/// Also handles `1 ≤ a ≤ b ≤ n` correctly.
fn try_parse_chained(normalized: &str, raw: &str) -> Option<Vec<ParsedConstraint>> {
    // Split on inequality operators (≤, ≥, <, >, or multiple = chars like <=, >=)
    let operator_pattern = Regex::new(r"\s*[≤≥<>=]+\s*").unwrap();
    let parts: Vec<&str> = operator_pattern
        .split(normalized)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    // Need at least 3 parts for a meaningful constraint: min ≤ var ≤ max
    if parts.len() < 3 {
        return None;
    }

    let global_min = parts[0].to_string();
    let global_max = parts[parts.len() - 1].to_string();

    // Everything in between (except first and last) is a variable
    // Handle comma-separated variables within each part
    let mut variables: Vec<String> = Vec::new();
    for i in 1..parts.len() - 1 {
        for var in parts[i].split(',') {
            let var = var.trim();
            if !var.is_empty() && var.chars().all(|c| c.is_alphanumeric() || c == '_') {
                variables.push(var.to_string());
            }
        }
    }

    if variables.is_empty() {
        return None;
    }

    let results = variables
        .into_iter()
        .map(|var| ParsedConstraint {
            variable: var,
            min: Some(global_min.clone()),
            max: Some(global_max.clone()),
            raw: raw.to_string(),
        })
        .collect();

    Some(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_constraint() {
        let result = parse_constraint_line("1 ≤ n ≤ 10^6");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variable, "n");
        assert_eq!(result[0].min.as_deref(), Some("1"));
        assert_eq!(result[0].max.as_deref(), Some("10^6"));
    }

    #[test]
    fn test_latex_notation() {
        let result = parse_constraint_line(r"1 \le n \le 10^6");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variable, "n");
        assert_eq!(result[0].min.as_deref(), Some("1"));
        assert_eq!(result[0].max.as_deref(), Some("10^6"));
    }

    #[test]
    fn test_underscore_variable() {
        let result = parse_constraint_line(r"1 \le x_i \le 10^9");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variable, "x_i");
        assert_eq!(result[0].min.as_deref(), Some("1"));
        assert_eq!(result[0].max.as_deref(), Some("10^9"));
    }

    #[test]
    fn test_latex_notation_with_comma() {
        let result = parse_constraint_line(r"1 \le n,q \le 2 \cdot 10^5");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].variable, "n");
        assert_eq!(result[1].variable, "q");
        assert_eq!(result[0].max.as_deref(), Some("2 x 10^5"));
    }

    #[test]
    fn test_comma_variables() {
        let result = parse_constraint_line("1 ≤ n,m ≤ 1000");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].variable, "n");
        assert_eq!(result[1].variable, "m");
        assert_eq!(result[0].min.as_deref(), Some("1"));
        assert_eq!(result[0].max.as_deref(), Some("1000"));
    }

    #[test]
    fn test_scaled_upper_bound() {
        let result = parse_constraint_line("1 ≤ n ≤ 2·10^5");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variable, "n");
        assert_eq!(result[0].max.as_deref(), Some("2·10^5"));
    }

    #[test]
    fn test_mixed_variables_and_numeric_max() {
        let result = parse_constraint_line("1 ≤ a,b ≤ n");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].variable, "a");
        assert_eq!(result[1].variable, "b");
        assert_eq!(result[0].max.as_deref(), Some("n"));
    }

    #[test]
    fn test_chained_constraint() {
        let result = parse_constraint_line("1 ≤ a ≤ b ≤ n");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].variable, "a");
        assert_eq!(result[1].variable, "b");
        assert_eq!(result[0].min.as_deref(), Some("1"));
        assert_eq!(result[0].max.as_deref(), Some("n"));
        assert_eq!(result[1].min.as_deref(), Some("1"));
        assert_eq!(result[1].max.as_deref(), Some("n"));
    }

    #[test]
    fn test_parse_list() {
        let raw = vec![
            "1 ≤ n ≤ 10^5".to_string(),
            "1 ≤ m ≤ 2·10^5".to_string(),
        ];
        let result = parse_constraint_list(&raw);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].variable, "n");
        assert_eq!(result[1].variable, "m");
    }

    #[test]
    fn test_less_than_sign() {
        let result = parse_constraint_line("1 <= n <= 10^6");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variable, "n");
    }

    #[test]
    fn test_ge_notation() {
        let result = parse_constraint_line(r"x \ge 1");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variable, "x");
        assert_eq!(result[0].min.as_deref(), Some("1"));
        assert_eq!(result[0].max, None);
    }

    #[test]
    fn test_complete_problem_1647() {
        let constraints = vec![
            r"1 \le n,q \le 2 \cdot 10^5".to_string(),
            r"1 \le x_i \le 10^9".to_string(),
            r"1 \le a \le b \le n".to_string(),
        ];
        let result = parse_constraint_list(&constraints);
        assert_eq!(result.len(), 5);

        // First constraint: n,q ∈ [1, 2·10^5]
        assert_eq!(result[0].variable, "n");
        assert_eq!(result[0].min.as_deref(), Some("1"));
        assert_eq!(result[1].variable, "q");
        assert_eq!(result[1].min.as_deref(), Some("1"));

        // Second constraint: x_i ∈ [1, 10^9]
        assert_eq!(result[2].variable, "x_i");
        assert_eq!(result[2].min.as_deref(), Some("1"));
        assert_eq!(result[2].max.as_deref(), Some("10^9"));

        // Third constraint (chained): a,b ∈ [1, n]
        assert_eq!(result[3].variable, "a");
        assert_eq!(result[3].min.as_deref(), Some("1"));
        assert_eq!(result[3].max.as_deref(), Some("n"));
        assert_eq!(result[4].variable, "b");
        assert_eq!(result[4].min.as_deref(), Some("1"));
        assert_eq!(result[4].max.as_deref(), Some("n"));
    }
}
