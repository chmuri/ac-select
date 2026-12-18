use std::collections::BTreeMap;

use ac_select::index::{ResourceKind, parse_llms_txt};
use ac_select::matcher::{contains_word, match_resources};

#[test]
fn scores_and_orders_matching_resources_descending() {
    let resources = parse_llms_txt(include_str!("fixtures/sample_llms.txt"));
    let mut detected = BTreeMap::new();
    detected.insert("rust".to_string(), 2);
    detected.insert("docker".to_string(), 1);

    let recs = match_resources(&resources, &detected, None, 10);
    assert_ne!(recs.len(), 0);

    for pair in recs.windows(2) {
        assert!(pair[0].score >= pair[1].score);
    }

    let top = &recs[0];
    assert!(top.matched_tags.contains(&"rust".to_string()));
    assert_eq!(top.score, 14);
}

#[test]
fn short_tag_go_respects_word_boundaries() {
    assert!(!contains_word("good", "go"));
    assert!(!contains_word("algorithm", "go"));
    assert!(!contains_word("google", "go"));
    assert!(!contains_word("django", "go"));
    assert!(contains_word("Go Microservices", "go"));
    assert!(contains_word("go.mod", "go"));

    let resources = parse_llms_txt(include_str!("fixtures/sample_llms.txt"));
    let mut detected = BTreeMap::new();
    detected.insert("go".to_string(), 2);

    let recs = match_resources(&resources, &detected, None, 10);
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].resource.title, "Go Microservices");
}

#[test]
fn filters_by_resource_kind_and_respects_limit() {
    let resources = parse_llms_txt(include_str!("fixtures/sample_llms.txt"));
    let mut detected = BTreeMap::new();
    detected.insert("rust".to_string(), 2);
    detected.insert("terraform".to_string(), 1);

    let plugin_recs = match_resources(&resources, &detected, Some(ResourceKind::Plugin), 10);
    assert_eq!(plugin_recs.len(), 2);
    assert!(
        plugin_recs
            .iter()
            .all(|r| r.resource.kind == ResourceKind::Plugin)
    );

    let limited = match_resources(&resources, &detected, None, 1);
    assert_eq!(limited.len(), 1);
}
