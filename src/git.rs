use std::process::Command;

#[derive(Debug, Clone)]
pub struct RawCommit {
    pub hash: String,
    pub date: String,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct Tag {
    pub name: String,
    pub hash: String,
    pub date: String,
}

pub fn get_commits(from: Option<&str>, to: Option<&str>) -> Vec<RawCommit> {
    let range = match (from, to) {
        (Some(f), Some(t)) => format!("{f}..{t}"),
        (Some(f), None) => format!("{f}..HEAD"),
        (None, Some(t)) => t.to_string(),
        (None, None) => "HEAD".to_string(),
    };

    let output = Command::new("git")
        .args(["log", &range, "--pretty=format:%H%n%aI%n%s", "--reverse"])
        .output()
        .expect("failed to run git log");

    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.is_empty() {
        return Vec::new();
    }

    let lines: Vec<&str> = stdout.lines().collect();
    lines
        .chunks(3)
        .filter_map(|chunk| {
            if chunk.len() == 3 {
                Some(RawCommit {
                    hash: chunk[0].to_string(),
                    date: chunk[1].to_string(),
                    message: chunk[2].to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn get_tags() -> Vec<Tag> {
    let output = Command::new("git")
        .args([
            "tag",
            "-l",
            "--sort=-version:refname",
            "--format=%(refname:short)\n%(objectname:short)\n%(*objectname:short)\n%(creatordate:iso-strict)",
        ])
        .output()
        .expect("failed to run git tag");

    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.is_empty() {
        return Vec::new();
    }

    let lines: Vec<&str> = stdout.lines().collect();
    lines
        .chunks(4)
        .filter_map(|chunk| {
            if chunk.len() == 4 {
                // For annotated tags, *objectname gives the commit hash.
                // For lightweight tags, *objectname is empty, use objectname.
                let hash = if chunk[2].is_empty() {
                    chunk[1]
                } else {
                    chunk[2]
                };
                Some(Tag {
                    name: chunk[0].to_string(),
                    hash: hash.to_string(),
                    date: chunk[3].to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn get_remote_url() -> Option<String> {
    let output = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .output()
        .ok()?;

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if url.is_empty() {
        return None;
    }

    // Convert SSH URL to HTTPS
    let url = if url.starts_with("git@") {
        url.replace("git@", "https://")
            .replace(":", "/")
            .replace(".git", "")
    } else {
        url.trim_end_matches(".git").to_string()
    };

    Some(url)
}
