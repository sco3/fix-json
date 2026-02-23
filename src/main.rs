use fix_json::extract_json;

fn main() {
    let broken_json = r#"

        'name': 'Asdf',
        age: 1,
    "#;

    let clean_json = extract_json(broken_json).expect("Failed to fix JSON");

    println!("Fixed Strict JSON:\n{}", clean_json);
}
