use serde::Serialize;

/// Represents a parsed CSES problem.
#[derive(Debug, Clone, Serialize)]
pub struct Problem {
    pub id: u32,
    pub title: String,
    pub time_limit: String,
    pub memory_limit: String,
    pub description: String,
    pub input_description: String,
    pub output_description: String,
    /// Raw constraint strings (e.g., "1 ≤ n ≤ 10^6")
    pub constraints: Vec<String>,
    /// Parsed structured constraints
    pub parsed_constraints: Vec<ParsedConstraint>,
    /// Extracted example input/output pairs
    pub examples: Vec<Example>,
}

/// A single parsed constraint with broken-down bounds.
#[derive(Debug, Clone, Serialize)]
pub struct ParsedConstraint {
    pub variable: String,
    pub min: Option<String>,
    pub max: Option<String>,
    pub raw: String,
}

/// An input/output example pair extracted from the problem page.
#[derive(Debug, Clone, Serialize)]
pub struct Example {
    pub input: String,
    pub output: String,
}
