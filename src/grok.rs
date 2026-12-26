use crate::error::{GrokshipError, Result};
use regex::Regex;
use reqwest::blocking::Client;
use reqwest::header::RETRY_AFTER;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

const DEFAULT_API_URL: &str = "https://api.x.ai/v1/chat/completions";
const MAX_ATTEMPTS: usize = 3;

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Usage {
    #[serde(default)]
    pub prompt_tokens: u32,
    #[serde(default)]
    pub completion_tokens: u32,
    #[serde(default)]
    pub total_tokens: u32,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Clone)]
pub struct GrokReply {
    pub content: String,
    pub usage: Option<Usage>,
}

pub fn validate_api_url(url: &str) -> Result<String> {
    let trimmed = url.trim();
    let is_safe = trimmed.starts_with("https://")
        || trimmed.starts_with("http://localhost:")
        || trimmed.starts_with("http://localhost/")
        || trimmed == "http://localhost"
        || trimmed.starts_with("http://127.0.0.1:")
        || trimmed.starts_with("http://127.0.0.1/")
        || trimmed == "http://127.0.0.1";

    if !is_safe {
        return Err(GrokshipError::Security(format!(
            "Refusing insecure XAI_API_URL '{trimmed}'. Use https:// (or http://localhost for local testing)."
        )));
    }
    Ok(trimmed.to_string())
}

pub fn ask_grok(
    api_key: &str,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<GrokReply> {
    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| GrokshipError::Api(format!("Failed to initialize HTTP client: {e}")))?;

    let raw_url = std::env::var("XAI_API_URL").unwrap_or_else(|_| DEFAULT_API_URL.to_string());
    let api_url = validate_api_url(&raw_url)?;

    let payload = ChatRequest {
        model: model.to_string(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: user_prompt.to_string(),
            },
        ],
        temperature: 0.2,
    };

    for attempt in 1..=MAX_ATTEMPTS {
        let send_res = client
            .post(&api_url)
            .bearer_auth(api_key)
            .json(&payload)
            .send();

        match send_res {
            Ok(response) => {
                let status = response.status();
                if status.is_success() {
                    let parsed: ChatResponse = response.json().map_err(|e| {
                        GrokshipError::Api(format!("Failed to parse Grok API JSON: {e}"))
                    })?;

                    let content = parsed
                        .choices
                        .into_iter()
                        .next()
                        .map(|c| c.message.content.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| {
                            GrokshipError::Api("Grok API returned an empty response.".to_string())
                        })?;

                    return Ok(GrokReply {
                        content,
                        usage: parsed.usage,
                    });
                }

                let retryable = status.as_u16() == 429 || status.is_server_error();
                let retry_after = response
                    .headers()
                    .get(RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(|s| s.min(30));

                let body = response.text().unwrap_or_default();
                if retryable && attempt < MAX_ATTEMPTS {
                    let wait_secs = retry_after.unwrap_or(1u64 << (attempt - 1));
                    eprintln!(
                        "[grokship] Transient API error ({status}). Retrying in {wait_secs}s..."
                    );
                    thread::sleep(Duration::from_secs(wait_secs));
                    continue;
                }

                return Err(GrokshipError::Api(format!(
                    "Grok API returned {status}: {body}"
                )));
            }
            Err(err) => {
                if attempt < MAX_ATTEMPTS {
                    let wait_secs = 1u64 << (attempt - 1);
                    eprintln!(
                        "[grokship] Network error ({err}). Retrying in {wait_secs}s..."
                    );
                    thread::sleep(Duration::from_secs(wait_secs));
                    continue;
                }
                return Err(GrokshipError::Api(format!(
                    "Network error contacting Grok API after {MAX_ATTEMPTS} attempts: {err}"
                )));
            }
        }
    }

    Err(GrokshipError::Api(
        "Exhausted all Grok API retry attempts.".to_string(),
    ))
}

pub fn strip_code_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let without_lang = rest.find('\n').map(|idx| &rest[idx + 1..]).unwrap_or(rest);
        return without_lang
            .trim_end()
            .strip_suffix("```")
            .unwrap_or(without_lang)
            .trim()
            .to_string();
    }
    trimmed.to_string()
}

pub fn is_valid_conventional_commit(message: &str) -> bool {
    static COMMIT_RE: OnceLock<Regex> = OnceLock::new();
    let re = COMMIT_RE.get_or_init(|| {
        Regex::new(
            r"^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([a-zA-Z0-9._/-]+\))?!?: [^\r\n]{3,120}$",
        )
        .expect("valid commit regex")
    });
    !message.contains('\n') && re.is_match(message.trim())
}

#[cfg(test)]
mod tests {
    use super::{is_valid_conventional_commit, strip_code_fences, validate_api_url};

    #[test]
    fn strips_fenced_commit_message() {
        let raw = "```text\nfeat(cli): add release command\n```";
        assert_eq!(strip_code_fences(raw), "feat(cli): add release command");
    }

    #[test]
    fn validates_api_url_scheme() {
        assert!(validate_api_url("https://api.x.ai/v1/chat/completions").is_ok());
        assert!(validate_api_url("http://localhost:8080/v1/chat/completions").is_ok());
        assert!(validate_api_url("http://127.0.0.1:9000").is_ok());
        assert!(validate_api_url("http://evil.example.com/v1").is_err());
    }

    #[test]
    fn validates_conventional_commit_messages() {
        assert!(is_valid_conventional_commit("feat(cli): add pr command"));
        assert!(is_valid_conventional_commit("fix!: drop legacy flag"));
        assert!(!is_valid_conventional_commit("random text without prefix"));
        assert!(!is_valid_conventional_commit("feat(cli): ok\nwith newline"));
    }
}
