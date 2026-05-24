use std::fs;
use std::path::Path;

use crate::types::Problem;

/// Write test files for all examples in the problem.
///
/// File naming:
/// - Single example: `{name}.{in_ext}` and `{name}.{sol_ext}`
/// - Multiple examples: first example uses `{name}`, subsequent ones use `{name}_{n}`
pub fn write_test_files(
    problem: &Problem,
    base_name: &str,
    in_ext: &str,
    sol_ext: &str,
    output_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new(output_dir);
    fs::create_dir_all(dir)?;

    for (i, example) in problem.examples.iter().enumerate() {
        let stem = if i == 0 {
            base_name.to_string()
        } else {
            format!("{}_{}", base_name, i + 1)
        };

        // Write input file
        let in_path = dir.join(format!("{}.{}", stem, in_ext));
        fs::write(&in_path, &example.input)?;
        println!("  Wrote {}", in_path.display());

        // Write output/solution file
        let sol_path = dir.join(format!("{}.{}", stem, sol_ext));
        fs::write(&sol_path, &example.output)?;
        println!("  Wrote {}", sol_path.display());
    }

    if problem.examples.is_empty() {
        println!("  No examples to write.");
    }

    Ok(())
}
