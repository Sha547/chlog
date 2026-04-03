mod formatter;
mod git;
mod parser;

use std::collections::HashMap;
use std::fs;

use clap::Parser;

use crate::formatter::{build_sections, format_changelog};
use crate::git::{get_commits, get_remote_url, get_tags};
use crate::parser::parse_commit;

#[derive(Parser)]
#[command(name = "chlog", version, about = "A zero-config changelog generator from git commits")]
struct Cli {
    /// Start reference (tag or commit hash)
    #[arg(long)]
    from: Option<String>,

    /// End reference (tag or commit hash)
    #[arg(long)]
    to: Option<String>,

    /// Output file path (prints to stdout if not specified)
    #[arg(short, long)]
    output: Option<String>,

    /// Include "Other" category commits (chore, refactor, ci, etc.)
    #[arg(long, default_value_t = false)]
    all: bool,

    /// Only generate for the latest version
    #[arg(long, default_value_t = false)]
    latest: bool,
}

fn main() {
    let cli = Cli::parse();
    let remote_url = get_remote_url();
    let tags = get_tags();

    let changelog = if cli.from.is_some() || cli.to.is_some() || tags.is_empty() {
        // Simple mode: just a flat list of commits in one section
        let raw_commits = get_commits(cli.from.as_deref(), cli.to.as_deref());
        let parsed: Vec<_> = raw_commits.iter().map(parse_commit).collect();
        let filtered = filter_commits(parsed, cli.all);

        let version = cli
            .to
            .clone()
            .unwrap_or_else(|| "Unreleased".to_string());
        let date = filtered
            .last()
            .map(|c| c.date.clone())
            .unwrap_or_default();

        let sections = vec![(version, date, filtered)];
        format_changelog(&sections, &remote_url)
    } else {
        // Tag-based mode: generate sections per version
        let mut tag_dates: HashMap<String, String> = HashMap::new();
        let mut tag_pairs: Vec<(String, String)> = Vec::new();

        for tag in &tags {
            tag_dates.insert(tag.name.clone(), tag.date.clone());
            tag_pairs.push((tag.name.clone(), tag.hash.clone()));
        }

        let mut commits_by_range: Vec<(String, Vec<parser::ParsedCommit>)> = Vec::new();

        // Unreleased commits (latest tag to HEAD)
        if !cli.latest || tags.is_empty() {
            let raw = get_commits(Some(&tags[0].name), None);
            let parsed: Vec<_> = raw.iter().map(parse_commit).collect();
            let filtered = filter_commits(parsed, cli.all);
            if !filtered.is_empty() {
                commits_by_range.push(("Unreleased".to_string(), filtered));
            }
        }

        // Between tags
        let tag_limit = if cli.latest { 2.min(tag_pairs.len()) } else { tag_pairs.len() };
        for i in 0..tag_limit {
            let current_tag = &tag_pairs[i].0;
            let from = if i + 1 < tag_pairs.len() {
                Some(tag_pairs[i + 1].0.as_str())
            } else {
                None
            };

            let raw = if let Some(from_tag) = from {
                get_commits(Some(from_tag), Some(current_tag))
            } else {
                // First ever tag — all commits up to this tag
                let output = std::process::Command::new("git")
                    .args(["log", current_tag, "--pretty=format:%H%n%aI%n%s", "--reverse"])
                    .output()
                    .expect("failed to run git log");
                let stdout = String::from_utf8_lossy(&output.stdout);
                let lines: Vec<&str> = stdout.lines().collect();
                lines
                    .chunks(3)
                    .filter_map(|chunk| {
                        if chunk.len() == 3 {
                            Some(git::RawCommit {
                                hash: chunk[0].to_string(),
                                date: chunk[1].to_string(),
                                message: chunk[2].to_string(),
                            })
                        } else {
                            None
                        }
                    })
                    .collect()
            };

            let parsed: Vec<_> = raw.iter().map(parse_commit).collect();
            let filtered = filter_commits(parsed, cli.all);
            commits_by_range.push((current_tag.clone(), filtered));
        }

        let sections = build_sections(&tag_pairs, &tag_dates, &commits_by_range);
        format_changelog(&sections, &remote_url)
    };

    match cli.output {
        Some(path) => {
            fs::write(&path, &changelog).expect("failed to write output file");
            eprintln!("Changelog written to {path}");
        }
        None => print!("{changelog}"),
    }
}

fn filter_commits(
    commits: Vec<parser::ParsedCommit>,
    include_all: bool,
) -> Vec<parser::ParsedCommit> {
    if include_all {
        commits
    } else {
        commits
            .into_iter()
            .filter(|c| c.commit_type != parser::CommitType::Other)
            .collect()
    }
}
