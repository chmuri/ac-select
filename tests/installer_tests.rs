use ac_select::index::{Resource, ResourceKind};
use ac_select::installer::{derive_instruction_filename, derive_plugin_name, suggested_command};

fn make_resource(kind: ResourceKind, title: &str, url: &str) -> Resource {
    Resource {
        kind,
        title: title.to_string(),
        url: url.to_string(),
        description: "Test description".to_string(),
        raw_section: format!("{kind}s"),
    }
}

#[test]
fn derives_plugin_name_from_url_or_title() {
    let from_url = make_resource(
        ResourceKind::Plugin,
        "Terraform Helper",
        "https://github.com/github/awesome-copilot/tree/main/plugins/terraform-helper",
    );
    assert_eq!(derive_plugin_name(&from_url), "terraform-helper");

    let from_json_url = make_resource(
        ResourceKind::Plugin,
        "Rust Toolkit",
        "https://example.com/plugins/rust-toolkit.json",
    );
    assert_eq!(derive_plugin_name(&from_json_url), "rust-toolkit");

    let fallback_title = make_resource(
        ResourceKind::Plugin,
        "My Cool Plugin",
        "https://example.com/plugins/README",
    );
    assert_eq!(derive_plugin_name(&fallback_title), "my-cool-plugin");
}

#[test]
fn derives_instruction_filename_safely() {
    let instruction = make_resource(
        ResourceKind::Instruction,
        "Rust Best Practices",
        "https://raw.githubusercontent.com/github/awesome-copilot/main/instructions/rust.instructions.md",
    );
    assert_eq!(
        derive_instruction_filename(&instruction),
        "rust.instructions.md"
    );

    let skill = make_resource(
        ResourceKind::Skill,
        "Go Microservices",
        "https://raw.githubusercontent.com/github/awesome-copilot/main/skills/go-microservices/SKILL.md",
    );
    assert_eq!(
        derive_instruction_filename(&skill),
        "go-microservices.instructions.md"
    );

    let fallback = make_resource(
        ResourceKind::Instruction,
        "Custom Guide",
        "https://awesome-copilot.github.com/guides/custom",
    );
    assert_eq!(
        derive_instruction_filename(&fallback),
        "custom-guide.instructions.md"
    );
}

#[test]
fn generates_expected_suggested_commands() {
    let plugin = make_resource(
        ResourceKind::Plugin,
        "terraform-helper",
        "https://github.com/github/awesome-copilot/tree/main/plugins/terraform-helper",
    );
    assert_eq!(
        suggested_command(&plugin),
        "copilot plugin install terraform-helper@awesome-copilot"
    );

    let instruction = make_resource(
        ResourceKind::Instruction,
        "Rust",
        "https://raw.githubusercontent.com/github/awesome-copilot/main/instructions/rust.instructions.md",
    );
    assert_eq!(
        suggested_command(&instruction),
        "curl -fsSL https://raw.githubusercontent.com/github/awesome-copilot/main/instructions/rust.instructions.md -o .github/instructions/rust.instructions.md"
    );
}
