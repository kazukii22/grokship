use std::process::Command;

fn run_git(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("Failed to execute git: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("git {} failed.", args.join(" "))
        } else {
            stderr
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn get_staged_diff() -> Result<String, String> {
    run_git(&["diff", "--staged"])
}

pub fn get_working_diff(staged_only: bool) -> Result<String, String> {
    if staged_only {
        return get_staged_diff();
    }
    run_git(&["diff", "HEAD"]).or_else(|_| run_git(&["diff"]))
}

pub fn get_commits(since: Option<&str>, limit: usize) -> Result<String, String> {
    if let Some(tag) = since {
        let range = format!("{tag}..HEAD");
        run_git(&["log", &range, "--stat", "--pretty=format:%h %s (%an)"])
    } else {
        let limit_str = limit.to_string();
        run_git(&["log", "-n", &limit_str, "--stat", "--pretty=format:%h %s (%an)"])
    }
}

pub fn commit(message: &str) -> Result<(), String> {
    run_git(&["commit", "-m", message]).map(|_| ())
}

pub fn truncate_text(input: &str, max_chars: usize) -> String {
    let char_count = input.chars().count();
    if char_count <= max_chars {
        return input.to_string();
    }
    let truncated: String = input.chars().take(max_chars).collect();
    format!("{truncated}\n\n... [truncated {char_count} chars to {max_chars}]")
}

#[cfg(test)]
mod tests {
    use super::truncate_text;

    #[test]
    fn keeps_short_text_unchanged() {
        let s = "hello world";
        assert_eq!(truncate_text(s, 50), s);
    }

    #[test]
    fn truncates_utf8_safely() {
        let s = "fast ship 🚀 release notes";
        let out = truncate_text(s, 12);
        assert!(out.contains("truncated"));
        assert!(out.starts_with("fast ship 🚀"));
    }
}
