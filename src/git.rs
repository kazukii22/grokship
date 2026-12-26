use crate::error::{GrokshipError, Result};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn run_git_in(dir: Option<&Path>, args: &[String]) -> Result<String> {
    let mut cmd = Command::new("git");
    if let Some(path) = dir {
        cmd.current_dir(path);
    }

    let output = cmd
        .args(args)
        .output()
        .map_err(|e| GrokshipError::Git(format!("Failed to execute git: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(GrokshipError::Git(if stderr.is_empty() {
            format!("git {} failed.", args.join(" "))
        } else {
            stderr
        }));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn git_version() -> Result<String> {
    let args = vec!["--version".to_string()];
    let out = run_git_in(None, &args)?;
    Ok(out.trim().to_string())
}

pub fn get_repo_root_in(dir: Option<&Path>) -> Option<PathBuf> {
    let args = vec!["rev-parse".to_string(), "--show-toplevel".to_string()];
    run_git_in(dir, &args)
        .ok()
        .map(|s| PathBuf::from(s.trim()))
        .filter(|p| !p.as_os_str().is_empty())
}

pub fn get_repo_root() -> Option<PathBuf> {
    get_repo_root_in(None)
}

pub fn get_git_dir_in(dir: Option<&Path>) -> Result<PathBuf> {
    let args = vec!["rev-parse".to_string(), "--absolute-git-dir".to_string()];
    let out = run_git_in(dir, &args)?;
    let trimmed = out.trim();
    if trimmed.is_empty() {
        return Err(GrokshipError::Git(
            "Could not locate .git directory.".to_string(),
        ));
    }
    Ok(PathBuf::from(trimmed))
}

pub fn get_git_dir() -> Result<PathBuf> {
    get_git_dir_in(None)
}

pub fn get_latest_tag_in(dir: Option<&Path>) -> Option<String> {
    let args = vec![
        "describe".to_string(),
        "--tags".to_string(),
        "--abbrev=0".to_string(),
    ];
    run_git_in(dir, &args)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn get_latest_tag() -> Option<String> {
    get_latest_tag_in(None)
}

pub fn validate_git_ref(git_ref: &str) -> Result<()> {
    let trimmed = git_ref.trim();
    if trimmed.is_empty() {
        return Err(GrokshipError::Config(
            "Git reference cannot be empty.".to_string(),
        ));
    }
    if trimmed.starts_with('-') {
        return Err(GrokshipError::Security(format!(
            "Invalid git reference '{trimmed}': cannot start with '-'."
        )));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(GrokshipError::Security(format!(
            "Invalid git reference '{trimmed}': cannot contain whitespace."
        )));
    }
    Ok(())
}

fn build_diff_pathspecs(excludes: &[String]) -> Vec<String> {
    let mut specs = vec!["--".to_string(), ":(top)".to_string()];
    for pattern in excludes {
        let trimmed = pattern.trim();
        if !trimmed.is_empty() {
            specs.push(format!(":(glob,exclude){trimmed}"));
        }
    }
    specs
}

pub fn get_staged_diff_in(dir: Option<&Path>, excludes: &[String]) -> Result<String> {
    let mut args = vec![
        "diff".to_string(),
        "--staged".to_string(),
        "--no-color".to_string(),
        "--no-ext-diff".to_string(),
    ];
    args.extend(build_diff_pathspecs(excludes));
    run_git_in(dir, &args)
}

pub fn get_staged_diff(excludes: &[String]) -> Result<String> {
    get_staged_diff_in(None, excludes)
}

pub fn get_working_diff_in(
    dir: Option<&Path>,
    staged_only: bool,
    excludes: &[String],
) -> Result<String> {
    if staged_only {
        return get_staged_diff_in(dir, excludes);
    }

    let mut head_args = vec![
        "diff".to_string(),
        "HEAD".to_string(),
        "--no-color".to_string(),
        "--no-ext-diff".to_string(),
    ];
    head_args.extend(build_diff_pathspecs(excludes));

    run_git_in(dir, &head_args).or_else(|_| {
        let mut fallback = vec![
            "diff".to_string(),
            "--no-color".to_string(),
            "--no-ext-diff".to_string(),
        ];
        fallback.extend(build_diff_pathspecs(excludes));
        run_git_in(dir, &fallback)
    })
}

pub fn get_working_diff(staged_only: bool, excludes: &[String]) -> Result<String> {
    get_working_diff_in(None, staged_only, excludes)
}

pub fn get_branch_diff_in(
    dir: Option<&Path>,
    base_branch: &str,
    excludes: &[String],
) -> Result<String> {
    validate_git_ref(base_branch)?;
    let range = format!("{base_branch}...HEAD");
    let mut args = vec![
        "diff".to_string(),
        range,
        "--no-color".to_string(),
        "--no-ext-diff".to_string(),
    ];
    args.extend(build_diff_pathspecs(excludes));
    run_git_in(dir, &args)
}

pub fn get_branch_diff(base_branch: &str, excludes: &[String]) -> Result<String> {
    get_branch_diff_in(None, base_branch, excludes)
}

pub fn get_commits_in(dir: Option<&Path>, since: Option<&str>, limit: usize) -> Result<String> {
    let args = if let Some(tag) = since {
        validate_git_ref(tag)?;
        vec![
            "log".to_string(),
            "--no-color".to_string(),
            format!("{tag}..HEAD"),
            "--stat".to_string(),
            "--pretty=format:%h %s (%an)".to_string(),
        ]
    } else {
        vec![
            "log".to_string(),
            "--no-color".to_string(),
            "-n".to_string(),
            limit.to_string(),
            "--stat".to_string(),
            "--pretty=format:%h %s (%an)".to_string(),
        ]
    };
    run_git_in(dir, &args)
}

pub fn get_commits(since: Option<&str>, limit: usize) -> Result<String> {
    get_commits_in(None, since, limit)
}

pub fn commit_in(dir: Option<&Path>, message: &str) -> Result<()> {
    let mut cmd = Command::new("git");
    if let Some(path) = dir {
        cmd.current_dir(path);
    }

    let mut child = cmd
        .args(["commit", "-F", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| GrokshipError::Git(format!("Failed to start git commit: {e}")))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(message.as_bytes())?;
    }

    let output = child.wait_with_output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(GrokshipError::Git(if stderr.is_empty() {
            "git commit failed.".to_string()
        } else {
            stderr
        }));
    }
    Ok(())
}

pub fn commit(message: &str) -> Result<()> {
    commit_in(None, message)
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
    use super::{
        commit_in, get_commits_in, get_latest_tag_in, get_repo_root_in, get_staged_diff_in,
        truncate_text, validate_git_ref,
    };
    use std::fs;
    use std::process::Command;
    use tempfile::tempdir;

    #[test]
    fn keeps_short_text_unchanged() {
        let s = "hello world";
        assert_eq!(truncate_text(s, 50), s);
    }

    #[test]
    fn truncates_utf8_safely() {
        let s = "fast ship release notes";
        let out = truncate_text(s, 9);
        assert!(out.contains("truncated"));
        assert!(out.starts_with("fast ship"));
    }

    #[test]
    fn rejects_malicious_git_refs() {
        assert!(validate_git_ref("--all").is_err());
        assert!(validate_git_ref("v0.1.0 --exec").is_err());
        assert!(validate_git_ref("").is_err());
        assert!(validate_git_ref("v0.2.0").is_ok());
        assert!(validate_git_ref("origin/main").is_ok());
    }

    #[test]
    fn excludes_lockfiles_detects_root_and_latest_tag() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        let status = Command::new("git")
            .current_dir(root)
            .args(["init", "-b", "main"])
            .status()
            .unwrap();
        assert!(status.success());

        Command::new("git")
            .current_dir(root)
            .args(["config", "user.name", "Grokship Test"])
            .status()
            .unwrap();
        Command::new("git")
            .current_dir(root)
            .args(["config", "user.email", "test@grokship.dev"])
            .status()
            .unwrap();

        let nested = root.join("src");
        fs::create_dir_all(&nested).unwrap();
        fs::write(root.join("Cargo.lock"), "noise = 1\n").unwrap();
        fs::write(nested.join("app.rs"), "fn main() {}\n").unwrap();

        Command::new("git")
            .current_dir(root)
            .args(["add", "."])
            .status()
            .unwrap();

        let excludes = vec!["**/Cargo.lock".to_string()];
        let diff = get_staged_diff_in(Some(&nested), &excludes).unwrap();
        assert!(diff.contains("app.rs"));
        assert!(!diff.contains("Cargo.lock"));

        commit_in(Some(root), "feat(core): add initial app").unwrap();
        let log = get_commits_in(Some(root), None, 5).unwrap();
        assert!(log.contains("feat(core): add initial app"));

        let detected_root = get_repo_root_in(Some(&nested)).unwrap();
        assert!(detected_root.exists());

        Command::new("git")
            .current_dir(root)
            .args(["tag", "v0.1.0"])
            .status()
            .unwrap();
        assert_eq!(get_latest_tag_in(Some(root)).as_deref(), Some("v0.1.0"));
    }
}
