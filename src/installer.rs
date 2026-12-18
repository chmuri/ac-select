use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result};
use dialoguer::Confirm;

use crate::index::{Resource, ResourceKind};
use crate::matcher::Recommendation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyAction {
    InstalledPlugin { name: String },
    SavedFile { path: PathBuf },
    SkippedExisting { path: PathBuf },
    SkippedByUser { title: String },
}

/// Derives the plugin slug from a `Resource` URL or title.
pub fn derive_plugin_name(resource: &Resource) -> String {
    let trimmed = resource.url.trim_end_matches('/');
    if let Some(last) = trimmed.rsplit('/').next() {
        let candidate = last
            .strip_suffix(".json")
            .or_else(|| last.strip_suffix(".md"))
            .unwrap_or(last);
        if !candidate.is_empty() && candidate != "README" && candidate != "SKILL" {
            return candidate.to_string();
        }
    }

    resource
        .title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Derives a safe filename under `.github/instructions/` for a downloaded resource.
pub fn derive_instruction_filename(resource: &Resource) -> String {
    let trimmed = resource.url.trim_end_matches('/');
    let segments: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();

    if let Some(&last) = segments.last() {
        if last.eq_ignore_ascii_case("SKILL.md") && segments.len() >= 2 {
            let parent = segments[segments.len() - 2];
            return format!("{parent}.instructions.md");
        }
        if last.ends_with(".md") {
            return last.to_string();
        }
    }

    let slug: String = resource
        .title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    format!("{slug}.instructions.md")
}

/// Returns a suggested command or dry-run action string for display.
pub fn suggested_command(resource: &Resource) -> String {
    match resource.kind {
        ResourceKind::Plugin => {
            let name = derive_plugin_name(resource);
            format!("copilot plugin install {name}@awesome-copilot")
        }
        ResourceKind::Instruction | ResourceKind::Skill | ResourceKind::Agent => {
            let filename = derive_instruction_filename(resource);
            format!(
                "curl -fsSL {} -o .github/instructions/{filename}",
                resource.url
            )
        }
        ResourceKind::Other => format!("open {}", resource.url),
    }
}

/// Applies selected recommendations after explicit user confirmation.
/// Never overwrites existing files unless `force` is true.
pub fn apply_recommendations(
    recommendations: &[Recommendation],
    project_root: &Path,
    force: bool,
) -> Result<Vec<ApplyAction>> {
    let mut outcomes = Vec::new();

    for rec in recommendations {
        let res = &rec.resource;
        match res.kind {
            ResourceKind::Plugin => {
                let name = derive_plugin_name(res);
                let prompt = format!("Install plugin '{name}@awesome-copilot' via copilot CLI?");
                if !confirm(&prompt)? {
                    outcomes.push(ApplyAction::SkippedByUser {
                        title: res.title.clone(),
                    });
                    continue;
                }
                install_plugin(&name)?;
                outcomes.push(ApplyAction::InstalledPlugin { name });
            }
            ResourceKind::Instruction | ResourceKind::Skill | ResourceKind::Agent => {
                let instructions_dir = project_root.join(".github").join("instructions");
                let filename = derive_instruction_filename(res);
                let dest = instructions_dir.join(filename);

                if dest.exists() && !force {
                    eprintln!(
                        "Skipping '{}': {} already exists (use --force to overwrite)",
                        res.title,
                        dest.display()
                    );
                    outcomes.push(ApplyAction::SkippedExisting { path: dest });
                    continue;
                }

                let prompt = format!(
                    "Download '{}' ({}) and save to {}?",
                    res.title,
                    res.url,
                    dest.display()
                );
                if !confirm(&prompt)? {
                    outcomes.push(ApplyAction::SkippedByUser {
                        title: res.title.clone(),
                    });
                    continue;
                }

                download_and_save(&res.url, &dest)?;
                outcomes.push(ApplyAction::SavedFile { path: dest });
            }
            ResourceKind::Other => {
                outcomes.push(ApplyAction::SkippedByUser {
                    title: res.title.clone(),
                });
            }
        }
    }

    Ok(outcomes)
}

fn confirm(prompt: &str) -> Result<bool> {
    Confirm::new()
        .with_prompt(prompt)
        .default(false)
        .interact()
        .context("Failed to read confirmation prompt")
}

fn install_plugin(name: &str) -> Result<()> {
    let target = format!("{name}@awesome-copilot");
    let status = Command::new("copilot")
        .args(["plugin", "install", &target])
        .status()
        .with_context(|| {
            format!("Failed to execute `copilot plugin install {target}`. Is GitHub Copilot CLI installed?")
        })?;

    if !status.success() {
        anyhow::bail!("`copilot plugin install {target}` exited with status {status}");
    }
    Ok(())
}

fn download_and_save(url: &str, dest: &Path) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("ac-select/0.1.0")
        .build()
        .context("Failed to initialize HTTP client")?;

    let content = client
        .get(url)
        .send()
        .with_context(|| format!("Failed to download {url}"))?
        .error_for_status()
        .with_context(|| format!("HTTP error while downloading {url}"))?
        .text()
        .with_context(|| format!("Failed to read response body from {url}"))?;

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {}", parent.display()))?;
    }

    fs::write(dest, content).with_context(|| format!("Failed to write file {}", dest.display()))?;

    Ok(())
}
