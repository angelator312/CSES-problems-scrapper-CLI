use crate::types::Example;

/// Extract input/output examples from an HTML fragment containing the Example section.
///
/// Pairs up `<pre>` blocks sequentially (first = input, second = output).
/// If there's an unpaired block, it's treated as input with empty output.
#[allow(dead_code)]
pub fn extract_examples(section_html_fragment: &str) -> Vec<Example> {
    let doc = scraper::Html::parse_fragment(section_html_fragment);
    let pre_selector = scraper::Selector::parse("pre").unwrap();

    let pre_blocks: Vec<String> = doc
        .select(&pre_selector)
        .map(|el| {
            el.text()
                .collect::<Vec<_>>()
                .join("")
                .trim()
                .to_string()
        })
        .filter(|t| !t.is_empty())
        .collect();

    if pre_blocks.is_empty() {
        return Vec::new();
    }

    // Pair up pre blocks: first is input, second is output
    let mut examples = Vec::new();
    let mut i = 0;
    while i + 1 < pre_blocks.len() {
        examples.push(Example {
            input: pre_blocks[i].clone(),
            output: pre_blocks[i + 1].clone(),
        });
        i += 2;
    }

    // If there's an unpaired block at the end, treat it as input with empty output
    if i < pre_blocks.len() {
        examples.push(Example {
            input: pre_blocks[i].clone(),
            output: String::new(),
        });
    }

    examples
}
