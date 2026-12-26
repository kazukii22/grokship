use crate::error::{GrokshipError, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

pub const CONFIG_FILE_NAME: &str = ".grokship.toml";

const DEFAULT_CONFIG_TEMPLATE: &str = r#"# grokship project configuration
model = "grok-4"
# Optional per-command model overrides:
# commit_model = "grok-4"
# review_model = "grok-4"
# pr_model = "grok-4"
# release_model = "grok-4"

temperature = 0.2
max_diff_chars = 16000
base_branch = "main"
redact_secrets = true

exclude_patterns = [
    "**/Cargo.lock",
    "**/package-lock.json",
    "**/pnpm-lock.yaml",
    "**/yarn.lock",
    "**/*.min.js",
    "**/*.min.css",
]
"#;

#[derive(Copy, Clone, Debug)]
pub enum TaskKind {
    Commit,
    Review,
    Pr,
    Release,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub model: String,
    pub commit_model: Option<String>,
    pub review_model: Option<String>,
    pub pr_model: Option<String>,
    pub release_model: Option<String>,
    pub temperature: Option<f32>,
    pub max_diff_chars: usize,
    pub base_branch: String,
    pub redact_secrets: bool,
    pub exclude_patterns: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            model: "grok-4".to_string(),
            commit_model: None,
            review_model: None,
            pr_model: None,
            release_model: None,
            temperature: Some(0.2),
            max_diff_chars: 16_000,
            base_branch: "main".to_string(),
            redact_secrets: true,
            exclude_patterns: vec![
                "**/Cargo.lock".to_string(),
                "**/package-lock.json".to_string(),
                "**/pnpm-lock.yaml".to_string(),
                "**/yarn.lock".to_string(),
                "**/*.min.js".to_string(),
                "**/*.min.css".to_string(),
            ],
        }
    }
}

impl AppConfig {
    pub fn load_in(root: &Path) -> Result<Self> {
        let path = root.join(CONFIG_FILE_NAME);
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&path)?;
        toml::from_str(&raw)
            .map_err(|e| GrokshipError::Config(format!("Failed to parse {}: {e}", path.display())))
    }

    pub fn model_for(&self, task: TaskKind, cli_override: Option<&str>) -> String {
        if let Some(m) = cli_override {
            return m.to_string();
        }
        let per_task = match task {
            TaskKind::Commit => self.commit_model.as_deref(),
            TaskKind::Review => self.review_model.as_deref(),
            TaskKind::Pr => self.pr_model.as_deref(),
            TaskKind::Release => self.release_model.as_deref(),
        };
        per_task.unwrap_or(&self.model).to_string()
    }
}

pub fn write_default_config(path: &Path, force: bool) -> Result<()> {
    if path.exists() && !force {
        return Err(GrokshipError::Config(format!(
            "{} already exists. Use --force to overwrite.",
            path.display()
        )));
    }
    fs::write(path, DEFAULT_CONFIG_TEMPLATE)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{write_default_config, AppConfig, TaskKind, CONFIG_FILE_NAME};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn loads_defaults_when_file_missing() {
        let dir = tempdir().unwrap();
        let cfg = AppConfig::load_in(dir.path()).unwrap();
        assert_eq!(cfg.model, "grok-4");
        assert_eq!(cfg.temperature, Some(0.2));
        assert!(cfg.redact_secrets);
        assert!(cfg
            .exclude_patterns
            .iter()
            .any(|p| p.contains("Cargo.lock")));
    }

    #[test]
    fn writes_and_reloads_default_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILE_NAME);
        write_default_config(&path, false).unwrap();
        let cfg = AppConfig::load_in(dir.path()).unwrap();
        assert_eq!(cfg.base_branch, "main");
        assert_eq!(cfg.max_diff_chars, 16_000);
        assert!(write_default_config(&path, false).is_err());
        assert!(write_default_config(&path, true).is_ok());
    }

    #[test]
    fn resolves_per_task_and_cli_model_precedence() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILE_NAME);
        fs::write(
            &path,
            "model = \"grok-4\"\ncommit_model = \"grok-4-fast\"\n",
        )
        .unwrap();
        let cfg = AppConfig::load_in(dir.path()).unwrap();
        assert_eq!(cfg.model_for(TaskKind::Commit, None), "grok-4-fast");
        assert_eq!(cfg.model_for(TaskKind::Review, None), "grok-4");
        assert_eq!(
            cfg.model_for(TaskKind::Commit, Some("custom-model")),
            "custom-model"
        );
    }
}
