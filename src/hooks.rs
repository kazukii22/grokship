use crate::error::{GrokshipError, Result};
use std::fs;
use std::path::{Path, PathBuf};

const MANAGED_MARKER: &str = "# managed-by: grokship";

const PRE_PUSH_SCRIPT: &str = r#"#!/bin/sh
# managed-by: grokship
set -e
grokship review --fail-on-issues
"#;

const PREPARE_COMMIT_MSG_SCRIPT: &str = r#"#!/bin/sh
# managed-by: grokship
COMMIT_MSG_FILE="$1"
COMMIT_SOURCE="$2"
if [ -n "$COMMIT_SOURCE" ] \vert{}\vert{} [ -z "$XAI_API_KEY" ]; then
  exit 0
fi
MSG=$(grokship commit --dry-run --raw 2>/dev/null || true)
if [ -n "$MSG" ]; then
  printf "%s\n" "$MSG" > "$COMMIT_MSG_FILE"
fi
"#;

#[derive(Copy, Clone, Debug)]
pub enum HookKind {
    PrePush,
    PrepareCommitMsg,
}

impl HookKind {
    fn filename(self) -> &'static str {
        match self {
            HookKind::PrePush => "pre-push",
            HookKind::PrepareCommitMsg => "prepare-commit-msg",
        }
    }

    fn script(self) -> &'static str {
        match self {
            HookKind::PrePush => PRE_PUSH_SCRIPT,
            HookKind::PrepareCommitMsg => PREPARE_COMMIT_MSG_SCRIPT,
        }
    }
}

pub fn install_hook(git_dir: &Path, kind: HookKind, force: bool) -> Result<PathBuf> {
    let hooks_dir = git_dir.join("hooks");
    fs::create_dir_all(&hooks_dir)?;
    let hook_path = hooks_dir.join(kind.filename());

    if hook_path.exists() && !force {
        let existing = fs::read_to_string(&hook_path).unwrap_or_default();
        if !existing.contains(MANAGED_MARKER) {
            return Err(GrokshipError::Config(format!(
                "Existing unmanaged hook found at {}. Use --force to overwrite.",
                hook_path.display()
            )));
        }
    }

    fs::write(&hook_path, kind.script())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o755);
        fs::set_permissions(&hook_path, perms)?;
    }

    Ok(hook_path)
}

pub fn uninstall_hook(git_dir: &Path, kind: HookKind) -> Result<bool> {
    let hook_path = git_dir.join("hooks").join(kind.filename());
    if !hook_path.exists() {
        return Ok(false);
    }

    let content = fs::read_to_string(&hook_path)?;
    if !content.contains(MANAGED_MARKER) {
        return Err(GrokshipError::Config(format!(
            "Refusing to remove unmanaged hook at {}.",
            hook_path.display()
        )));
    }

    fs::remove_file(&hook_path)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{install_hook, uninstall_hook, HookKind};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn installs_and_uninstalls_managed_hook() {
        let dir = tempdir().unwrap();
        let path = install_hook(dir.path(), HookKind::PrePush, false).unwrap();
        assert!(path.exists());
        assert!(uninstall_hook(dir.path(), HookKind::PrePush).unwrap());
        assert!(!path.exists());
    }

    #[test]
    fn protects_existing_unmanaged_hooks() {
        let dir = tempdir().unwrap();
        let hooks_dir = dir.path().join("hooks");
        fs::create_dir_all(&hooks_dir).unwrap();
        let hook_path = hooks_dir.join("pre-push");
        fs::write(&hook_path, "#!/bin/sh\necho custom\n").unwrap();

        assert!(install_hook(dir.path(), HookKind::PrePush, false).is_err());
        assert!(uninstall_hook(dir.path(), HookKind::PrePush).is_err());
        assert!(install_hook(dir.path(), HookKind::PrePush, true).is_ok());
    }
}
