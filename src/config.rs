use crate::error::{GrokshipError, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

pub const CONFIG_FILE_NAME: &str = ".grokship.toml";

const DEFAULT_CONFIG_TEMPLATE: &str = r#"# grokship project configuration
model = "grok-4"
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

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub model: String,
    pub max_diff_chars: usize,
    pub base_branch: String,
    pub redact_secrets: bool,
    pub exclude_patterns: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            model: "grok-4".to_string(),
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
    pub fn load_from_path(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)?;
        toml::from_str(&raw).map_err(|e| {
            GrokshipError::Config(format!("Failed to parse {}: {e}", path.display()))
        })
    }

    pub fn load() -> Result<Self> {
        Self::load_from_path(Path::new(CONFIG_FILE_NAME))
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
    use super::{write_default_config, AppConfig};
    use tempfile::tempdir;

    #[test]
    fn loads_defaults_when_file_missing() {
        let dir = tempdir().unwrap();
        let cfg = AppConfig::load_from_path(&dir.path().join(".grokship.toml")).unwrap();
        assert_eq!(cfg.model, "grok-4");
        assert!(cfg.redact_secrets);
        assert!(cfg.exclude_patterns.iter().any(|p| p.contains("Cargo.lock")));
    }

    #[test]
    fn writes_and_reloads_default_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(".grokship.toml");
        write_default_config(&path, false).unwrap();
        let cfg = AppConfig::load_from_path(&path).unwrap();
        assert_eq!(cfg.base_branch, "main");
        assert_eq!(cfg.max_diff_chars, 16_000);
        assert!(write_default_config(&path, false).is_err());
        assert!(write_default_config(&path, true).is_ok());
    }
}
