use scraper::{ElementRef, Html, Selector};

use crate::types::*;

/// Parse a full CSES problem page HTML into a `Problem` struct.
pub fn parse_problem(id: u32, html: &str) -> Result<Problem, Box<dyn std::error::Error>> {
    let doc = Html::parse_document(html);

    // Extract title from <title> tag (format: "CSES - Problem Name")
    let title = extract_title(&doc)?;

    // Extract time/memory limits
    let (time_limit, memory_limit) = extract_limits(&doc);

    // Find the main content div.md
    let md_selector = Selector::parse("div.md")
        .map_err(|e| format!("Failed to parse selector: {}", e))?;

    let (description, input_desc, output_desc, constraints, examples) =
        if let Some(md_div) = doc.select(&md_selector).next() {
            parse_md_content(&md_div)
        } else {
            (String::new(), String::new(), String::new(), Vec::new(), Vec::new())
        };

    // Parse constraints into structured data
    let parsed_constraints = crate::constraint::parse_constraint_list(&constraints);

    Ok(Problem {
        id,
        title,
        time_limit,
        memory_limit,
        description,
        input_description: input_desc,
        output_description: output_desc,
        constraints,
        parsed_constraints,
        examples,
    })
}

/// Extract the problem title from the HTML `<title>` tag.
fn extract_title(doc: &Html) -> Result<String, Box<dyn std::error::Error>> {
    let title_selector = Selector::parse("title")
        .map_err(|e| format!("Failed to parse title selector: {}", e))?;

    let title_text: String = doc
        .select(&title_selector)
        .next()
        .ok_or("No <title> tag found in HTML")?
        .text()
        .collect();

    // Title format: "CSES - Problem Name" — extract the part after " - "
    let title = title_text
        .strip_prefix("CSES - ")
        .unwrap_or(&title_text)
        .trim()
        .to_string();

    Ok(title)
}

/// Extract time and memory limits from `ul.task-constraints`.
fn extract_limits(doc: &Html) -> (String, String) {
    let selector = match Selector::parse("ul.task-constraints") {
        Ok(s) => s,
        Err(_) => return (String::new(), String::new()),
    };

    let mut time_limit = String::new();
    let mut memory_limit = String::new();

    if let Some(ul) = doc.select(&selector).next() {
        for child in ul.children() {
            if let Some(el) = ElementRef::wrap(child.clone()) {
                let text: String = el.text().collect();
                let text = text.trim().to_string();
                if text.to_lowercase().contains("time") {
                    time_limit = text;
                } else if text.to_lowercase().contains("memory") {
                    memory_limit = text;
                }
            }
        }
    }

    (time_limit, memory_limit)
}

/// Extract text from an element, collecting all descendant text.
fn element_text(el: &ElementRef) -> String {
    el.text().collect::<Vec<_>>().join("").trim().to_string()
}

/// Parse the content of `div.md` by iterating children and tracking section state.
fn parse_md_content(md_div: &ElementRef) -> (String, String, String, Vec<String>, Vec<Example>) {
    let mut description = String::new();
    let mut input_desc = String::new();
    let mut output_desc = String::new();
    let mut constraint_texts: Vec<String> = Vec::new();
    let mut examples: Vec<Example> = Vec::new();

    #[derive(Debug, PartialEq)]
    enum Section {
        Description,
        Input,
        Output,
        Constraints,
        ExampleSection,
        Other,
    }
    use Section::*;

    let mut current_section = Description;
    let mut example_pre_texts: Vec<String> = Vec::new();
    let pre_selector = Selector::parse("pre").unwrap(); // safe, hardcoded

    for child_ref in md_div.children() {
        let el_ref = match ElementRef::wrap(child_ref.clone()) {
            Some(el) => el,
            None => {
                // Check for text nodes in the Description section
                if current_section == Description {
                    if let Some(text_node) = child_ref.value().as_text() {
                        let text = text_node.text.trim();
                        if !text.is_empty() {
                            if !description.is_empty() {
                                description.push(' ');
                            }
                            description.push_str(text);
                        }
                    }
                }
                continue;
            }
        };

        let tag_name = el_ref.value().name.local.as_ref();

        // Check for section headings
        if tag_name == "h1" {
            // Finalize current section before switching
            if current_section == ExampleSection && !example_pre_texts.is_empty() {
                pair_examples(&example_pre_texts, &mut examples);
                example_pre_texts.clear();
            }

            let heading_text: String = el_ref.text().collect();
            let heading_lower = heading_text.trim().to_lowercase();
            current_section = match heading_lower.as_str() {
                s if s.contains("input") => Input,
                s if s.contains("output") => Output,
                s if s.contains("constraint") => Constraints,
                s if s.contains("example") => ExampleSection,
                _ => Other,
            };
            continue;
        }

        // Accumulate content based on current section
        match current_section {
            Description => {
                let text = element_text(&el_ref);
                if !text.is_empty() {
                    if !description.is_empty() && !description.ends_with(' ') {
                        description.push(' ');
                    }
                    description.push_str(&text);
                }
            }
            Input => {
                let text = element_text(&el_ref);
                if !text.is_empty() {
                    if !input_desc.is_empty() && !input_desc.ends_with(' ') {
                        input_desc.push(' ');
                    }
                    input_desc.push_str(&text);
                }
            }
            Output => {
                let text = element_text(&el_ref);
                if !text.is_empty() {
                    if !output_desc.is_empty() && !output_desc.ends_with(' ') {
                        output_desc.push(' ');
                    }
                    output_desc.push_str(&text);
                }
            }
            Constraints if tag_name == "ul" || tag_name == "ol" => {
                for li_child in el_ref.children() {
                    if let Some(li_el) = ElementRef::wrap(li_child.clone()) {
                        if li_el.value().name.local.as_ref() == "li" {
                            let text = element_text(&li_el);
                            if !text.is_empty() {
                                constraint_texts.push(text);
                            }
                        }
                    }
                }
            }
            Constraints if tag_name == "p" => {
                let text = element_text(&el_ref);
                if !text.is_empty() {
                    constraint_texts.push(text);
                }
            }
            ExampleSection if tag_name == "pre" => {
                let text = element_text(&el_ref);
                if !text.is_empty() {
                    example_pre_texts.push(text);
                }
            }
            ExampleSection => {
                // Search for <pre> inside nested containers (like <div>)
                for pre in el_ref.select(&pre_selector) {
                    let text = element_text(&pre);
                    if !text.is_empty() {
                        example_pre_texts.push(text);
                    }
                }
            }
            _ => {}
        }
    }

    // Finalize any remaining example data
    if current_section == ExampleSection && !example_pre_texts.is_empty() {
        pair_examples(&example_pre_texts, &mut examples);
    }

    (
        description.trim().to_string(),
        input_desc.trim().to_string(),
        output_desc.trim().to_string(),
        constraint_texts,
        examples,
    )
}

/// Pair up collected `<pre>` block texts into input/output examples.
fn pair_examples(pre_texts: &[String], examples: &mut Vec<Example>) {
    let mut i = 0;
    while i + 1 < pre_texts.len() {
        examples.push(Example {
            input: pre_texts[i].clone(),
            output: pre_texts[i + 1].clone(),
        });
        i += 2;
    }
    if i < pre_texts.len() {
        examples.push(Example {
            input: pre_texts[i].clone(),
            output: String::new(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_single_line_example() {
        let html = r#"
        <div class="md">
            <p>Consider an algorithm...</p>
            <h1>Input</h1>
            <p>The only input line contains an integer n.</p>
            <h1>Output</h1>
            <p>Print a line with all values.</p>
            <h1>Constraints</h1>
            <ul>
                <li>1 ≤ n ≤ 10^6</li>
            </ul>
            <h1>Example</h1>
            <p>Input:</p>
            <pre>3</pre>
            <p>Output:</p>
            <pre>3 10 5 16 8 4 2 1</pre>
        </div>
        "#;
        let doc = Html::parse_document(html);
        let md_sel = Selector::parse("div.md").unwrap();
        let md_div = doc.select(&md_sel).next().unwrap();
        let (desc, input, output, constraints, examples) = parse_md_content(&md_div);

        assert_eq!(examples.len(), 1);
        assert_eq!(examples[0].input, "3");
        assert_eq!(examples[0].output, "3 10 5 16 8 4 2 1");
        assert!(desc.contains("Consider an algorithm"));
        assert!(input.contains("only input line"));
        assert!(output.contains("Print a line"));
        assert_eq!(constraints.len(), 1);
        assert_eq!(constraints[0], "1 ≤ n ≤ 10^6");
    }

    #[test]
    fn test_parse_grid_example() {
        let html = r#"
        <div class="md">
            <h1>Input</h1>
            <p>The first line has two integers.</p>
            <h1>Output</h1>
            <p>Print one integer.</p>
            <h1>Constraints</h1>
            <ul>
                <li>1 ≤ n,m ≤ 1000</li>
            </ul>
            <h1>Example</h1>
            <p>Input:</p>
            <pre>5 8
########
#..#...#
########</pre>
            <p>Output:</p>
            <pre>3</pre>
        </div>
        "#;
        let doc = Html::parse_document(html);
        let md_sel = Selector::parse("div.md").unwrap();
        let md_div = doc.select(&md_sel).next().unwrap();
        let (_, _, _, _, examples) = parse_md_content(&md_div);

        assert_eq!(examples.len(), 1);
        assert!(examples[0].input.contains("5 8"));
        assert!(examples[0].input.contains("########"));
        assert_eq!(examples[0].output, "3");
    }

    #[test]
    fn test_no_examples_section() {
        let html = r#"
        <div class="md">
            <h1>Input</h1>
            <p>Some input description.</p>
            <h1>Output</h1>
            <p>Some output description.</p>
            <h1>Constraints</h1>
            <ul>
                <li>1 ≤ n ≤ 10</li>
            </ul>
        </div>
        "#;
        let doc = Html::parse_document(html);
        let md_sel = Selector::parse("div.md").unwrap();
        let md_div = doc.select(&md_sel).next().unwrap();
        let (_, _, _, _, examples) = parse_md_content(&md_div);

        assert_eq!(examples.len(), 0);
    }
}
