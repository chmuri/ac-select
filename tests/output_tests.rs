use std::collections::BTreeMap;
use std::path::Path;

use ac_select::index::{Resource, ResourceKind};
use ac_select::matcher::Recommendation;
use ac_select::output::format_json;
use serde_json::Value;

#[test]
fn formats_valid_json_report_with_expected_fields() {
    let mut detected = BTreeMap::new();
    detected.insert("rust".to_string(), 2);
    detected.insert("docker".to_string(), 1);

    let recommendations = vec![Recommendation {
        resource: Resource {
            kind: ResourceKind::Instruction,
            title: "Rust Best Practices".to_string(),
            url: "https://example.com/rust.instructions.md".to_string(),
            description: "Idiomatic Rust guidelines".to_string(),
            raw_section: "Instructions".to_string(),
        },
        score: 14,
        matched_tags: vec!["rust".to_string()],
    }];

    let json_str = format_json(Path::new("/tmp/demo"), &detected, &recommendations).unwrap();
    let parsed: Value = serde_json::from_str(&json_str).unwrap();

    assert_eq!(parsed["project_path"], "/tmp/demo");
    assert_eq!(parsed["detected_tech"]["rust"], 2);
    assert_eq!(parsed["detected_tech"]["docker"], 1);
    assert_eq!(parsed["recommendations"][0]["score"], 14);
    assert_eq!(
        parsed["recommendations"][0]["resource"]["kind"],
        "instruction"
    );
    assert_eq!(
        parsed["recommendations"][0]["resource"]["title"],
        "Rust Best Practices"
    );
    assert_eq!(parsed["recommendations"][0]["matched_tags"][0], "rust");
}
