use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::installer::suggested_command;
use crate::matcher::Recommendation;

#[derive(Debug, Serialize)]
pub struct ScanReport<'a> {
    pub project_path: String,
    pub detected_tech: &'a BTreeMap<String, usize>,
    pub recommendations: &'a [Recommendation],
}

/// Formats scan results as pretty-printed JSON.
///
/// # Errors
///
/// Returns an error if serializing the report to JSON fails.
pub fn format_json(
    project_path: &Path,
    detected_tech: &BTreeMap<String, usize>,
    recommendations: &[Recommendation],
) -> Result<String> {
    let report = ScanReport {
        project_path: project_path.display().to_string(),
        detected_tech,
        recommendations,
    };
    serde_json::to_string_pretty(&report).context("Failed to serialize scan report to JSON")
}

/// Prints scan results in a human-readable format.
pub fn print_human(
    project_path: &Path,
    detected_tech: &BTreeMap<String, usize>,
    recommendations: &[Recommendation],
) {
    println!("Project: {}", project_path.display());

    if detected_tech.is_empty() {
        println!("Detected stack: (none)");
        println!("\nNo technologies detected. Try running in a project repository.");
        return;
    }

    let tech_summary: Vec<String> = detected_tech
        .iter()
        .map(|(tag, weight)| format!("{tag} ({weight})"))
        .collect();
    println!("Detected stack: {}", tech_summary.join(", "));
    println!();

    if recommendations.is_empty() {
        println!("No matching resources found for the detected stack.");
        return;
    }

    println!("Top {} recommendation(s) (dry-run):", recommendations.len());
    println!();

    for (idx, rec) in recommendations.iter().enumerate() {
        let res = &rec.resource;
        println!(
            "{}. [{}] {} (score: {})",
            idx + 1,
            res.kind,
            res.title,
            rec.score
        );
        println!("   Matched: {}", rec.matched_tags.join(", "));
        if !res.description.is_empty() {
            println!("   Info:    {}", res.description);
        }
        println!("   URL:     {}", res.url);
        println!("   Action:  {}", suggested_command(res));
        println!();
    }

    println!("Note: Resources from github/awesome-copilot are community-contributed.");
    println!("      Review before applying. Use --interactive / --apply to install.");
}
