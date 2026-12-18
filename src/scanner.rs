use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use walkdir::{DirEntry, WalkDir};

const MAX_DEPTH: usize = 4;

const IGNORED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "bin",
    "obj",
    ".venv",
];

fn is_ignored(entry: &DirEntry) -> bool {
    if entry.depth() == 0 || !entry.file_type().is_dir() {
        return false;
    }
    entry
        .file_name()
        .to_str()
        .is_some_and(|name| IGNORED_DIRS.contains(&name))
}

fn add_tag(tags: &mut BTreeMap<String, usize>, tag: &str, weight: usize) {
    *tags.entry(tag.to_string()).or_insert(0) += weight;
}

/// Scans `root` (up to `MAX_DEPTH` levels) for technology markers and returns
/// a map of detected technology tags to their accumulated weights.
///
/// # Errors
///
/// Returns an error if `root` does not exist, is not a directory, or cannot be traversed.
pub fn scan_project(root: &Path) -> Result<BTreeMap<String, usize>> {
    if !root.exists() {
        anyhow::bail!("Project path does not exist: {}", root.display());
    }
    if !root.is_dir() {
        anyhow::bail!("Project path is not a directory: {}", root.display());
    }

    let mut tags = BTreeMap::new();
    let mut has_tsconfig = false;

    let walker = WalkDir::new(root)
        .max_depth(MAX_DEPTH)
        .into_iter()
        .filter_entry(|e| !is_ignored(e));

    for entry_res in walker {
        let entry = entry_res
            .with_context(|| format!("Failed to traverse project directory: {}", root.display()))?;
        let file_name = entry.file_name().to_str().unwrap_or_default();
        let weight = if entry.depth() <= 1 { 2 } else { 1 };

        if entry.file_type().is_dir() {
            if file_name == "k8s" {
                add_tag(&mut tags, "kubernetes", weight);
            }
            continue;
        }

        classify_file(
            root,
            entry.path(),
            file_name,
            weight,
            &mut tags,
            &mut has_tsconfig,
        );
    }

    if has_tsconfig {
        add_tag(&mut tags, "typescript", 2);
    }

    Ok(tags)
}

fn classify_file(
    root: &Path,
    path: &Path,
    file_name: &str,
    weight: usize,
    tags: &mut BTreeMap<String, usize>,
    has_tsconfig: &mut bool,
) {
    match file_name {
        "Cargo.toml" => add_tag(tags, "rust", weight),
        "go.mod" => add_tag(tags, "go", weight),
        "package.json" => {
            add_tag(tags, "javascript", weight);
            add_tag(tags, "node", weight);
        }
        "tsconfig.json" => *has_tsconfig = true,
        "pyproject.toml" | "requirements.txt" => add_tag(tags, "python", weight),
        "Dockerfile"
        | "docker-compose.yml"
        | "docker-compose.yaml"
        | "compose.yaml"
        | "compose.yml" => add_tag(tags, "docker", weight),
        "ansible.cfg" | "playbook.yml" | "playbook.yaml" => add_tag(tags, "ansible", weight),
        "nginx.conf" => add_tag(tags, "nginx", weight),
        ".gitlab-ci.yml" => add_tag(tags, "gitlab-ci", weight),
        "Chart.yaml" => {
            add_tag(tags, "kubernetes", weight);
            add_tag(tags, "helm", weight);
        }
        _ => {}
    }

    let Some(ext) = path.extension().and_then(std::ffi::OsStr::to_str) else {
        return;
    };

    match ext {
        "csproj" | "sln" | "slnx" => {
            add_tag(tags, "dotnet", weight);
            add_tag(tags, "csharp", weight);
        }
        "tf" => add_tag(tags, "terraform", weight),
        "yml" | "yaml" if is_github_workflow(root, path) => {
            add_tag(tags, "github-actions", weight);
        }
        _ => {}
    }
}

fn is_github_workflow(root: &Path, path: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(root) else {
        return false;
    };
    let mut components = rel.components();
    matches!(
        (
            components.next().and_then(|c| c.as_os_str().to_str()),
            components.next().and_then(|c| c.as_os_str().to_str()),
            components.next(),
            components.next(),
        ),
        (Some(".github"), Some("workflows"), Some(_), None)
    )
}
