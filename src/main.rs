#![deny(warnings)]

use std::path::PathBuf;

use anyhow::Result;
use clap::{Args, Parser, Subcommand, ValueEnum};
use dialoguer::MultiSelect;

use ac_select::index::{
    FetchOptions, ResourceKind, cache_file_path, load_index_content, parse_llms_txt, update_cache,
};
use ac_select::installer::{ApplyAction, apply_recommendations};
use ac_select::matcher::{Recommendation, match_resources};
use ac_select::output::{format_json, print_human};
use ac_select::scanner::scan_project;

#[derive(Parser, Debug)]
#[command(
    name = "ac-select",
    version,
    about = "Scan a project repository and recommend matching resources from github/awesome-copilot"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Scan a project directory, match resources, and print recommendations
    Scan(ScanArgs),
    /// Refresh the local llms.txt cache
    Update,
    /// Print the path to the local llms.txt cache file
    CachePath,
}

#[derive(Args, Debug)]
#[allow(clippy::struct_excessive_bools)]
struct ScanArgs {
    /// Project directory to scan
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Maximum number of recommendations to display
    #[arg(long, default_value_t = 10)]
    limit: usize,

    /// Filter recommendations by resource kind
    #[arg(long, value_enum, default_value_t = KindFilter::All)]
    kind: KindFilter,

    /// Output results as JSON
    #[arg(long)]
    json: bool,

    /// Bypass cache and fetch a fresh llms.txt
    #[arg(long)]
    refresh: bool,

    /// Use cached llms.txt only (fail if cache is missing)
    #[arg(long)]
    offline: bool,

    /// Open an interactive multiselect prompt in the terminal
    #[arg(long)]
    interactive: bool,

    /// Apply selected recommendations (requires confirmation)
    #[arg(long)]
    apply: bool,

    /// Allow overwriting existing files when applying instructions
    #[arg(long)]
    force: bool,
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
enum KindFilter {
    All,
    Instruction,
    Skill,
    Agent,
    Plugin,
}

impl From<KindFilter> for Option<ResourceKind> {
    fn from(value: KindFilter) -> Self {
        match value {
            KindFilter::All => None,
            KindFilter::Instruction => Some(ResourceKind::Instruction),
            KindFilter::Skill => Some(ResourceKind::Skill),
            KindFilter::Agent => Some(ResourceKind::Agent),
            KindFilter::Plugin => Some(ResourceKind::Plugin),
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan(args) => run_scan(&args),
        Commands::Update => {
            let path = update_cache()?;
            println!("Updated cache at {}", path.display());
            Ok(())
        }
        Commands::CachePath => {
            let path = cache_file_path()?;
            println!("{}", path.display());
            Ok(())
        }
    }
}

fn run_scan(args: &ScanArgs) -> Result<()> {
    let detected = scan_project(&args.path)?;
    let content = load_index_content(FetchOptions {
        refresh: args.refresh,
        offline: args.offline,
    })?;
    let resources = parse_llms_txt(&content);
    let recommendations = match_resources(&resources, &detected, args.kind.into(), args.limit);

    let selected = if args.interactive && !recommendations.is_empty() && !args.json {
        select_interactively(&recommendations)?
    } else {
        recommendations.clone()
    };

    if args.json {
        let json = format_json(&args.path, &detected, &selected)?;
        println!("{json}");
        return Ok(());
    }

    print_human(&args.path, &detected, &selected);

    if args.apply && !selected.is_empty() {
        let outcomes = apply_recommendations(&selected, &args.path, args.force)?;
        for outcome in outcomes {
            match outcome {
                ApplyAction::InstalledPlugin { name } => {
                    println!("Installed plugin: {name}@awesome-copilot");
                }
                ApplyAction::SavedFile { path } => {
                    println!("Saved: {}", path.display());
                }
                ApplyAction::SkippedExisting { path } => {
                    println!("Skipped existing: {}", path.display());
                }
                ApplyAction::SkippedByUser { title } => {
                    println!("Skipped: {title}");
                }
            }
        }
    }

    Ok(())
}

fn select_interactively(recommendations: &[Recommendation]) -> Result<Vec<Recommendation>> {
    let items: Vec<String> = recommendations
        .iter()
        .map(|rec| {
            format!(
                "[{}] {} (score: {}, matched: {})",
                rec.resource.kind,
                rec.resource.title,
                rec.score,
                rec.matched_tags.join(", ")
            )
        })
        .collect();

    let chosen_indices = MultiSelect::new()
        .with_prompt("Select resources (Space to toggle, Enter to confirm)")
        .items(&items)
        .interact()?;

    Ok(chosen_indices
        .into_iter()
        .map(|idx| recommendations[idx].clone())
        .collect())
}
