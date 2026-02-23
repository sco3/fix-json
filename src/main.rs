use serde_json5 as json5;

/// Wrap input with curly braces if it looks like a JSON object missing them.
/// Returns a Vec<u8> to avoid String allocation overhead.
fn wrap_missing_braces(input: &str) -> Vec<u8> {
    let trimmed = input.trim();

    if !trimmed.starts_with('{')
        && trimmed.contains(':')
        && !trimmed.contains('{')
        && !trimmed.contains('}')
    {
        let mut result = Vec::with_capacity(trimmed.len() + 2);
        result.push(b'{');
        result.extend_from_slice(trimmed.as_bytes());
        result.push(b'}');
        return result;
    }
    trimmed.as_bytes().to_vec()
}

fn main() {
    let broken_json = r#"

        'name': 'Asdf',
        age: 1,
    "#;

    // Pre-process: wrap missing braces if needed (returns Vec<u8>)
    let wrapped = wrap_missing_braces(broken_json);

    let parsed_data: serde_json::Value = json5::from_slice(&wrapped)
        .expect("JSON5 failed to parse the messy input");

    let clean_json = serde_json::to_string_pretty(&parsed_data)
        .expect("Failed to serialize to strict JSON");

    println!("Fixed Strict JSON:\n{}", clean_json);
}
