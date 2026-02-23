use serde_json5 as json5;

/// Wrap input with curly braces if it looks like a JSON object missing them.
///
/// Detects brace-less object-like content:
/// - doesn't start with '{'
/// - contains ':' (key-value separator)
/// - has no '{' or '}' characters
fn wrap_missing_braces(input: &str) -> String {
    let trimmed = input.trim();

    if !trimmed.starts_with('{')
        && trimmed.contains(':')
        && !trimmed.contains('{')
        && !trimmed.contains('}')
    {
        return format!("{{{}}}", trimmed);
    }
    input.to_string()
}

fn main() {
    let broken_json = r#"

        'name': 'Asdf',
        age: 1,
    "#;

    // Pre-process: wrap missing braces if needed
    let wrapped = wrap_missing_braces(broken_json);

    let parsed_data: serde_json::Value = json5::from_str(&wrapped)
        .expect("JSON5 failed to parse the messy input");

    let clean_json = serde_json::to_string_pretty(&parsed_data)
        .expect("Failed to serialize to strict JSON");

    println!("Fixed Strict JSON:\n{}", clean_json);
}