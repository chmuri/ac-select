use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const DEFAULT_INDEX_URL: &str = "https://awesome-copilot.github.com/llms.txt";
pub const DEFAULT_CACHE_TTL_SECS: u64 = 24 * 60 * 60;
const INDEX_FILENAME: &str = "llms.txt";
const USER_AGENT: &str = concat!("ac-select/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceKind {
    Agent,
    Instruction,
    Skill,
    Plugin,
    Other,
}

impl fmt::Display for ResourceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Agent => "agent",
            Self::Instruction => "instruction",
            Self::Skill => "skill",
            Self::Plugin => "plugin",
            Self::Other => "other",
        };
        f.write_str(label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    pub kind: ResourceKind,
    pub title: String,
    pub url: String,
    pub description: String,
    pub raw_section: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheMetadata {
    fetched_at_unix: u64,
    source_url: String,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FetchOptions {
    pub refresh: bool,
    pub offline: bool,
}

/// Returns the cache directory path (`<os_cache_dir>/ac-select`).
///
/// # Errors
///
/// Returns an error if the OS cache directory cannot be determined.
pub fn cache_dir() -> Result<PathBuf> {
    let base = dirs::cache_dir().context("Could not determine OS cache directory")?;
    Ok(base.join("ac-select"))
}

/// Returns the full path to the cached `llms.txt` file.
///
/// # Errors
///
/// Returns an error if the OS cache directory cannot be determined.
pub fn cache_file_path() -> Result<PathBuf> {
    Ok(cache_dir()?.join(INDEX_FILENAME))
}

fn metadata_file_path(dir: &Path) -> PathBuf {
    dir.join("metadata.json")
}

fn now_unix() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("System clock is before UNIX_EPOCH")?
        .as_secs())
}

fn is_cache_fresh(meta_path: &Path, ttl: Duration) -> bool {
    let Ok(raw) = fs::read_to_string(meta_path) else {
        return false;
    };
    let Ok(meta) = serde_json::from_str::<CacheMetadata>(&raw) else {
        return false;
    };
    let Ok(now) = now_unix() else {
        return false;
    };
    now.saturating_sub(meta.fetched_at_unix) < ttl.as_secs()
}

/// Fetches the `llms.txt` content using the default cache directory and 24h TTL.
///
/// # Errors
///
/// Returns an error if options conflict, offline cache is missing, or network/IO fails.
pub fn load_index_content(options: FetchOptions) -> Result<String> {
    let dir = cache_dir()?;
    load_index_content_in(
        &dir,
        DEFAULT_INDEX_URL,
        Duration::from_secs(DEFAULT_CACHE_TTL_SECS),
        options,
    )
}

/// Fetches or reads cached `llms.txt` content in a specified cache directory.
///
/// # Errors
///
/// Returns an error if both `refresh` and `offline` are enabled, if `offline` is set without a
/// cached file, or if fetching/reading fails.
pub fn load_index_content_in(
    dir: &Path,
    url: &str,
    ttl: Duration,
    options: FetchOptions,
) -> Result<String> {
    if options.refresh && options.offline {
        anyhow::bail!("Cannot use --refresh and --offline together");
    }

    let llms_path = dir.join(INDEX_FILENAME);
    let meta_path = metadata_file_path(dir);

    if options.offline {
        if !llms_path.exists() {
            anyhow::bail!(
                "Offline mode requested, but no cached index exists at {}",
                llms_path.display()
            );
        }
        return fs::read_to_string(&llms_path)
            .with_context(|| format!("Failed to read cached index at {}", llms_path.display()));
    }

    if !options.refresh && llms_path.exists() && is_cache_fresh(&meta_path, ttl) {
        return fs::read_to_string(&llms_path)
            .with_context(|| format!("Failed to read cached index at {}", llms_path.display()));
    }

    let body = fetch_remote_text(url)?;
    write_cache(dir, url, &body)?;
    Ok(body)
}

/// Downloads `DEFAULT_INDEX_URL` directly and updates the cache.
///
/// # Errors
///
/// Returns an error if downloading or writing the cache fails.
pub fn update_cache() -> Result<PathBuf> {
    let dir = cache_dir()?;
    load_index_content_in(
        &dir,
        DEFAULT_INDEX_URL,
        Duration::from_secs(DEFAULT_CACHE_TTL_SECS),
        FetchOptions {
            refresh: true,
            offline: false,
        },
    )?;
    Ok(dir.join(INDEX_FILENAME))
}

pub(crate) fn fetch_remote_text(url: &str) -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent(USER_AGENT)
        .build()
        .context("Failed to initialize HTTP client")?;

    let response = client
        .get(url)
        .send()
        .with_context(|| format!("Failed to fetch {url}"))?
        .error_for_status()
        .with_context(|| format!("HTTP error while fetching {url}"))?;

    response
        .text()
        .with_context(|| format!("Failed to read response body from {url}"))
}

fn write_cache(dir: &Path, url: &str, body: &str) -> Result<()> {
    fs::create_dir_all(dir)
        .with_context(|| format!("Failed to create cache directory {}", dir.display()))?;

    let llms_path = dir.join(INDEX_FILENAME);
    fs::write(&llms_path, body)
        .with_context(|| format!("Failed to write cache file {}", llms_path.display()))?;

    let meta = CacheMetadata {
        fetched_at_unix: now_unix()?,
        source_url: url.to_string(),
    };
    let meta_json =
        serde_json::to_string_pretty(&meta).context("Failed to serialize cache metadata")?;
    let meta_path = metadata_file_path(dir);
    fs::write(&meta_path, meta_json)
        .with_context(|| format!("Failed to write cache metadata {}", meta_path.display()))?;

    Ok(())
}

/// Parses Markdown content from `llms.txt` into structured `Resource` items.
#[must_use]
pub fn parse_llms_txt(content: &str) -> Vec<Resource> {
    let mut resources = Vec::new();
    let mut current_section = String::new();
    let mut current_kind = ResourceKind::Other;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(heading) = line.strip_prefix("## ") {
            let section_name = heading.trim();
            current_section = section_name.to_string();
            current_kind = classify_section(section_name);
            continue;
        }

        if line.starts_with('#') {
            continue;
        }

        if let Some((title, url, description)) = parse_list_entry(line) {
            resources.push(Resource {
                kind: current_kind,
                title,
                url,
                description,
                raw_section: current_section.clone(),
            });
        }
    }

    resources
}

fn classify_section(section: &str) -> ResourceKind {
    let lower = section.to_ascii_lowercase();
    if lower.contains("agent") {
        ResourceKind::Agent
    } else if lower.contains("instruction") {
        ResourceKind::Instruction
    } else if lower.contains("skill") {
        ResourceKind::Skill
    } else if lower.contains("plugin") {
        ResourceKind::Plugin
    } else {
        ResourceKind::Other
    }
}

fn parse_list_entry(line: &str) -> Option<(String, String, String)> {
    let rest = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))?
        .trim_start();

    let after_open = rest.strip_prefix('[')?;
    let link_sep = after_open.find("](")?;
    let title = after_open[..link_sep].trim().to_string();
    if title.is_empty() {
        return None;
    }

    let after_url_open = &after_open[link_sep + 2..];
    let url_end = after_url_open.find(')')?;
    let url = after_url_open[..url_end].trim().to_string();
    if url.is_empty() {
        return None;
    }

    let remainder = after_url_open[url_end + 1..].trim();
    let description = remainder
        .strip_prefix(':')
        .or_else(|| remainder.strip_prefix('-'))
        .unwrap_or(remainder)
        .trim()
        .to_string();

    Some((title, url, description))
}
