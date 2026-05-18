use use_yaml::{
    extract_yaml_key_values, is_yaml_document_end, is_yaml_document_start, is_yaml_list_item,
    looks_like_yaml, quote_yaml_string, split_yaml_key_value, strip_yaml_document_markers,
    yaml_indent,
};

#[test]
fn detects_document_markers() {
    assert!(is_yaml_document_start("---"));
    assert!(is_yaml_document_end("..."));
    assert_eq!(
        strip_yaml_document_markers("---\nname: value\n...\n"),
        "name: value"
    );
}

#[test]
fn detects_list_items_and_indentation() {
    assert!(is_yaml_list_item("  - first"));
    assert_eq!(yaml_indent("    key: value"), 4);
    assert!(looks_like_yaml("- one\n- two\n"));
}

#[test]
fn splits_and_extracts_key_values() {
    assert_eq!(
        split_yaml_key_value("name: RustUse"),
        Some(("name".to_string(), "RustUse".to_string()))
    );

    let values = extract_yaml_key_values("name: RustUse\n  enabled: true\nnotes: \"docs\"\n");
    assert_eq!(values.len(), 3);
    assert_eq!(values[1].indent, 2);
    assert_eq!(values[2].value, "\"docs\"");
}

#[test]
fn quotes_strings() {
    assert_eq!(quote_yaml_string("it's ready"), "'it''s ready'");
}

#[test]
fn handles_malformed_input_gracefully() {
    assert_eq!(split_yaml_key_value(": value"), None);
    assert_eq!(split_yaml_key_value("- item"), None);
}

#[test]
fn handles_empty_input() {
    assert!(!looks_like_yaml("   \n# comment only\n"));
    assert!(extract_yaml_key_values("").is_empty());
}
