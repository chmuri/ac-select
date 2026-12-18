use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::index::{Resource, ResourceKind};

const TITLE_URL_WEIGHT: usize = 10;
const DESCRIPTION_WEIGHT: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recommendation {
    pub resource: Resource,
    pub score: usize,
    pub matched_tags: Vec<String>,
}

/// Scores and ranks `resources` against `detected_tech`.
///
/// Filters by `kind_filter` when provided, excludes zero-score entries,
/// sorts descending by score (then ascending by title), and truncates to `limit`.
pub fn match_resources(
    resources: &[Resource],
    detected_tech: &BTreeMap<String, usize>,
    kind_filter: Option<ResourceKind>,
    limit: usize,
) -> Vec<Recommendation> {
    let mut recommendations: Vec<Recommendation> = resources
        .iter()
        .filter(|res| kind_filter.is_none_or(|kind| res.kind == kind))
        .filter_map(|res| score_resource(res, detected_tech))
        .collect();

    recommendations.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.resource.title.cmp(&b.resource.title))
    });

    if limit > 0 {
        recommendations.truncate(limit);
    } else {
        recommendations.clear();
    }

    recommendations
}

fn score_resource(
    resource: &Resource,
    detected_tech: &BTreeMap<String, usize>,
) -> Option<Recommendation> {
    let mut total_score = 0usize;
    let mut matched_tags = Vec::new();

    for tag in detected_tech.keys() {
        let aliases = tag_aliases(tag);
        let in_title_or_url = aliases.iter().any(|alias| {
            contains_word(&resource.title, alias) || contains_word(&resource.url, alias)
        });
        let in_description = aliases
            .iter()
            .any(|alias| contains_word(&resource.description, alias));

        let mut tag_score = 0usize;
        if in_title_or_url {
            tag_score += TITLE_URL_WEIGHT;
        }
        if in_description {
            tag_score += DESCRIPTION_WEIGHT;
        }

        if tag_score > 0 {
            total_score += tag_score;
            matched_tags.push(tag.clone());
        }
    }

    if total_score == 0 {
        return None;
    }

    Some(Recommendation {
        resource: resource.clone(),
        score: total_score,
        matched_tags,
    })
}

fn tag_aliases(tag: &str) -> Vec<&str> {
    match tag {
        "csharp" => vec!["csharp", "c#"],
        "dotnet" => vec!["dotnet", ".net"],
        "kubernetes" => vec!["kubernetes", "k8s"],
        "github-actions" => vec!["github-actions", "github actions"],
        "gitlab-ci" => vec!["gitlab-ci", "gitlab ci"],
        other => vec![other],
    }
}

/// Checks whether `needle` appears in `haystack` on ASCII word boundaries
/// (case-insensitive).
pub fn contains_word(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }

    let haystack_lower = haystack.to_ascii_lowercase();
    let needle_lower = needle.to_ascii_lowercase();

    for (idx, matched) in haystack_lower.match_indices(&needle_lower) {
        let prev_ok = haystack_lower[..idx]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric());

        let end_idx = idx + matched.len();
        let next_ok = haystack_lower[end_idx..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric());

        if prev_ok && next_ok {
            return true;
        }
    }

    false
}

/// Helper for deterministic tie-breaking comparison if needed by callers.
#[allow(dead_code)]
fn _cmp_recommendation(a: &Recommendation, b: &Recommendation) -> Ordering {
    b.score
        .cmp(&a.score)
        .then_with(|| a.resource.title.cmp(&b.resource.title))
}
