use std::collections::BTreeMap;

use crate::parser::{CommitType, ParsedCommit};

pub fn format_changelog(
    sections: &[(String, String, Vec<ParsedCommit>)], // (version, date, commits)
    remote_url: &Option<String>,
) -> String {
    let mut output = String::from("# Changelog\n\nAll notable changes to this project will be documented in this file.\n");

    for (version, date, commits) in sections {
        let date_short = if date.len() >= 10 { &date[..10] } else { date };

        output.push_str(&format!("\n## {version} ({date_short})\n"));

        // Group commits by type
        let mut groups: BTreeMap<CommitType, Vec<&ParsedCommit>> = BTreeMap::new();
        for commit in commits {
            groups.entry(commit.commit_type.clone()).or_default().push(commit);
        }

        for (commit_type, commits) in &groups {
            output.push_str(&format!("\n### {}\n\n", commit_type.heading()));

            for commit in commits {
                let scope_prefix = match &commit.scope {
                    Some(s) => format!("**{s}:** "),
                    None => String::new(),
                };

                let hash_link = match remote_url {
                    Some(url) => format!("[{}]({}/commit/{})", commit.short_hash, url, commit.hash),
                    None => commit.short_hash.clone(),
                };

                let pr_link = match (commit.pr_number, remote_url) {
                    (Some(pr), Some(url)) => format!(" ([#{pr}]({url}/pull/{pr}))"),
                    (Some(pr), None) => format!(" (#{pr})"),
                    _ => String::new(),
                };

                output.push_str(&format!(
                    "- {scope_prefix}{} ({hash_link}){pr_link}\n",
                    commit.description
                ));
            }
        }
    }

    output
}

pub fn build_sections(
    _tags: &[(String, String)], // (tag_name, tag_hash)
    tag_dates: &std::collections::HashMap<String, String>,
    commits_by_range: &[(String, Vec<ParsedCommit>)],
) -> Vec<(String, String, Vec<ParsedCommit>)> {
    let mut sections = Vec::new();

    for (version, commits) in commits_by_range {
        let date = tag_dates
            .get(version)
            .cloned()
            .unwrap_or_else(|| {
                commits
                    .last()
                    .map(|c| c.date.clone())
                    .unwrap_or_default()
            });

        if !commits.is_empty() {
            sections.push((version.clone(), date, commits.clone()));
        }
    }

    sections
}
