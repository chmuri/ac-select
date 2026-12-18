use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use dialoguer::Confirm;

use crate::index::{Resource, ResourceKind, fetch_remote_text};
use crate::matcher::Recommendation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyAction {
    InstalledPlugin { name: String },
    SavedFile { path: PathBuf },
    SkippedExisting { path: PathBuf },
    SkippedByUser { title: String },
}

fn slugify(text: &str) -> String {
    text.to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Derives the plugin slug from a `Resource` URL or title.
#[must_use]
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

    slugify(&resource.title)
}

/// Derives a safe filename under `.github/instructions/` for a downloaded resource.
#[must_use]
pub fn derive_instruction_filename(resource: &Resource) -> String {
    let trimmed = resource.url.trim_end_matches('/');
    let segments: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();

    if let Some(&last) = segments.last() {
        if last.eq_ignore_ascii_case("SKILL.md") && segments.len() >= 2 {
            let parent = segments[segments.len() - 2];
            return format!("{parent}.instructions.md");
        }
        if Path::new(last)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            return last.to_string();
        }
    }

    format!("{}.instructions.md", slugify(&resource.title))
}

/// Returns a suggested command or dry-run action string for display.
#[must_use]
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
///
/// # Errors
///
/// Returns an error if reading confirmation fails, plugin installation fails, or downloading/writing
/// an instruction file fails.
pub fn apply_recommendations(
    recommendations: &[Recommendation],
    project_root: &Path,
    force: bool,
) -> Result<Vec<ApplyAction>> {
    recommendations
        .iter()
        .map(|rec| apply_single_recommendation(&rec.resource, project_root, force))
        .collect()
}

fn apply_single_recommendation(
    res: &Resource,
    project_root: &Path,
    force: bool,
) -> Result<ApplyAction> {
    match res.kind {
        ResourceKind::Plugin => apply_plugin(res),
        ResourceKind::Instruction | ResourceKind::Skill | ResourceKind::Agent => {
            apply_instruction_file(res, project_root, force)
        }
        ResourceKind::Other => Ok(ApplyAction::SkippedByUser {
            title: res.title.clone(),
        }),
    }
}

fn apply_plugin(res: &Resource) -> Result<ApplyAction> {
    let name = derive_plugin_name(res);
    let prompt = format!("Install plugin '{name}@awesome-copilot' via copilot CLI?");
    if !confirm(&prompt)? {
        return Ok(ApplyAction::SkippedByUser {
            title: res.title.clone(),
        });
    }
    install_plugin(&name)?;
    Ok(ApplyAction::InstalledPlugin { name })
}

fn apply_instruction_file(res: &Resource, project_root: &Path, force: bool) -> Result<ApplyAction> {
    let instructions_dir = project_root.join(".github").join("instructions");
    let dest = instructions_dir.join(derive_instruction_filename(res));

    if dest.exists() && !force {
        eprintln!(
            "Skipping '{}': {} already exists (use --force to overwrite)",
            res.title,
            dest.display()
        );
        return Ok(ApplyAction::SkippedExisting { path: dest });
    }

    let prompt = format!(
        "Download '{}' ({}) and save to {}?",
        res.title,
        res.url,
        dest.display()
    );
    if !confirm(&prompt)? {
        return Ok(ApplyAction::SkippedByUser {
            title: res.title.clone(),
        });
    }

    download_and_save(&res.url, &dest)?;
    Ok(ApplyAction::SavedFile { path: dest })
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
    let content = fetch_remote_text(url)?;

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {}", parent.display()))?;
    }

    fs::write(dest, content).with_context(|| format!("Failed to write file {}", dest.display()))?;

    Ok(())
}
