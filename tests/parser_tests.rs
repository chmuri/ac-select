use std::fs;
use std::time::Duration;

use ac_select::index::{FetchOptions, ResourceKind, load_index_content_in, parse_llms_txt};
use tempfile::tempdir;

#[test]
fn parses_sample_llms_txt_sections_and_fields() {
    let content = include_str!("fixtures/sample_llms.txt");
    let resources = parse_llms_txt(content);

    assert_eq!(resources.len(), 12);

    let overview = &resources[0];
    assert_eq!(overview.kind, ResourceKind::Other);
    assert_eq!(overview.title, "Getting Started");
    assert_eq!(overview.raw_section, "Overview");

    let agents: Vec<_> = resources
        .iter()
        .filter(|r| r.kind == ResourceKind::Agent)
        .collect();
    assert_eq!(agents.len(), 3);
    assert_eq!(agents[0].title, "Rust Architect");
    assert_eq!(
        agents[0].url,
        "https://raw.githubusercontent.com/github/awesome-copilot/main/agents/rust-architect.agent.md"
    );
    assert_eq!(
        agents[0].description,
        "Expert Rust systems architect for async and CLI apps."
    );
    assert_eq!(agents[0].raw_section, "Agents");

    let instructions: Vec<_> = resources
        .iter()
        .filter(|r| r.kind == ResourceKind::Instruction)
        .collect();
    assert_eq!(instructions.len(), 4);
    assert_eq!(instructions[0].title, "Rust Best Practices");

    let skills: Vec<_> = resources
        .iter()
        .filter(|r| r.kind == ResourceKind::Skill)
        .collect();
    assert_eq!(skills.len(), 2);
    assert_eq!(skills[0].title, "Go Microservices");

    let plugins: Vec<_> = resources
        .iter()
        .filter(|r| r.kind == ResourceKind::Plugin)
        .collect();
    assert_eq!(plugins.len(), 2);
    assert_eq!(plugins[0].title, "terraform-helper");
}

#[test]
fn offline_mode_reads_existing_cache_and_errors_when_missing() {
    let dir = tempdir().unwrap();

    let missing_err = load_index_content_in(
        dir.path(),
        "https://example.invalid/llms.txt",
        Duration::from_secs(3600),
        FetchOptions {
            refresh: false,
            offline: true,
        },
    )
    .unwrap_err();
    assert!(missing_err.to_string().contains("Offline mode requested"));

    let sample = include_str!("fixtures/sample_llms.txt");
    fs::write(dir.path().join("llms.txt"), sample).unwrap();

    let loaded = load_index_content_in(
        dir.path(),
        "https://example.invalid/llms.txt",
        Duration::from_secs(3600),
        FetchOptions {
            refresh: false,
            offline: true,
        },
    )
    .unwrap();
    assert_eq!(loaded, sample);
}

#[test]
fn parses_bullet_variants_and_missing_descriptions() {
    let md = "\
## Skills
* [Alpha Skill](https://example.com/alpha) - Dash description
- [Beta Skill](https://example.com/beta)
";
    let resources = parse_llms_txt(md);
    assert_eq!(resources.len(), 2);
    assert_eq!(resources[0].kind, ResourceKind::Skill);
    assert_eq!(resources[0].title, "Alpha Skill");
    assert_eq!(resources[0].description, "Dash description");
    assert_eq!(resources[1].title, "Beta Skill");
    assert_eq!(resources[1].description, "");
}

#[test]
fn rejects_refresh_and_offline_together() {
    let dir = tempdir().unwrap();
    let err = load_index_content_in(
        dir.path(),
        "https://example.invalid/llms.txt",
        Duration::from_secs(3600),
        FetchOptions {
            refresh: true,
            offline: true,
        },
    )
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("Cannot use --refresh and --offline together")
    );
}
