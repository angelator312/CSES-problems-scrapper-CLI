use std::fs;
use std::path::Path;

/// Fetch the HTML of a CSES problem page.
///
/// If `file_path` is `Some`, reads the HTML from the local file.
/// Otherwise fetches from `https://cses.fi/problemset/task/{id}`.
pub fn fetch_html(id: u32, file_path: Option<&str>) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(path) = file_path {
        let contents = fs::read_to_string(Path::new(path))?;
        Ok(contents)
    } else {
        let url = format!("https://cses.fi/problemset/task/{}", id);
        let response = reqwest::blocking::get(&url)?;

        if !response.status().is_success() {
            return Err(format!("Failed to fetch problem page: HTTP {}", response.status()).into());
        }

        let body = response.text()?;
        Ok(body)
    }
}
