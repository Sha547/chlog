use regex::Regex;
use std::sync::LazyLock;

use crate::git::RawCommit;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommitType {
    Breaking,
    Features,
    BugFixes,
    Performance,
    Documentation,
    Other,
}

impl CommitType {
    pub fn heading(&self) -> &str {
        match self {
            CommitType::Breaking => "Breaking Changes",
            CommitType::Features => "Features",
            CommitType::BugFixes => "Bug Fixes",
            CommitType::Performance => "Performance",
            CommitType::Documentation => "Documentation",
            CommitType::Other => "Other",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParsedCommit {
    pub hash: String,
    pub short_hash: String,
    pub date: String,
    pub commit_type: CommitType,
    pub scope: Option<String>,
    pub description: String,
    pub pr_number: Option<u32>,
    pub _issue_numbers: Vec<u32>,
}

static CONVENTIONAL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\w+)(?:\(([^)]+)\))?(!)?:\s*(.+)$").unwrap()
});

static PR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\(#(\d+)\)$").unwrap()
});

static ISSUE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"#(\d+)").unwrap()
});

pub fn parse_commit(raw: &RawCommit) -> ParsedCommit {
    let short_hash = if raw.hash.len() >= 7 {
        raw.hash[..7].to_string()
    } else {
        raw.hash.clone()
    };

    // Extract PR number from end of message like (#123)
    let pr_number = PR_RE
        .captures(&raw.message)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok());

    // Extract all issue references
    let issue_numbers: Vec<u32> = ISSUE_RE
        .captures_iter(&raw.message)
        .filter_map(|c| c.get(1))
        .filter_map(|m| m.as_str().parse().ok())
        .collect();

    if let Some(caps) = CONVENTIONAL_RE.captures(&raw.message) {
        let type_str = caps.get(1).unwrap().as_str().to_lowercase();
        let scope = caps.get(2).map(|m| m.as_str().to_string());
        let breaking_mark = caps.get(3).is_some();
        let raw_desc = caps.get(4).unwrap().as_str();
        let description = PR_RE.replace(raw_desc, "").trim().to_string();

        let commit_type = if breaking_mark {
            CommitType::Breaking
        } else {
            match type_str.as_str() {
                "feat" | "feature" => CommitType::Features,
                "fix" | "bugfix" => CommitType::BugFixes,
                "perf" => CommitType::Performance,
                "docs" | "doc" => CommitType::Documentation,
                _ => CommitType::Other,
            }
        };

        ParsedCommit {
            hash: raw.hash.clone(),
            short_hash,
            date: raw.date.clone(),
            commit_type,
            scope,
            description,
            pr_number,
            _issue_numbers: issue_numbers,
        }
    } else {
        ParsedCommit {
            hash: raw.hash.clone(),
            short_hash,
            date: raw.date.clone(),
            commit_type: CommitType::Other,
            scope: None,
            description: PR_RE.replace(&raw.message, "").trim().to_string(),
            pr_number,
            _issue_numbers: issue_numbers,
        }
    }
}
