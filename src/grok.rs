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
const MAX_ERROR_BODY_CHARS: usize = 400;

#[derive(Serialize)]
struct ResponseFormat {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<ResponseFormat>,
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

#[derive(Deserialize)]
struct ModelsResponse {
    data: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    id: String,
}

#[derive(Debug, Clone)]
pub struct GrokReply {
    pub content: String,
    pub usage: Option<Usage>,
}

pub struct AskOptions<'a> {
    pub api_key: &'a str,
    pub model: &'a str,
    pub system_prompt: &'a str,
    pub user_prompt: &'a str,
    pub temperature: Option<f32>,
    pub json_mode: bool,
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

pub fn models_url_from_chat_url(chat_url: &str) -> String {
    let trimmed = chat_url.trim().trim_end_matches('/');
    if let Some(prefix) = trimmed.strip_suffix("/chat/completions") {
        return format!("{prefix}/models");
    }
    format!("{trimmed}/models")
}

fn truncate_error_body(body: &str) -> String {
    let trimmed = body.trim();
    if trimmed.chars().count() <= MAX_ERROR_BODY_CHARS {
        return trimmed.to_string();
    }
    let prefix: String = trimmed.chars().take(MAX_ERROR_BODY_CHARS).collect();
    format!("{prefix}... [truncated]")
}

pub fn ask_grok_at(raw_url: &str, opts: &AskOptions<'_>) -> Result<GrokReply> {
    let api_url = validate_api_url(raw_url)?;
    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| GrokshipError::Api(format!("Failed to initialize HTTP client: {e}")))?;

    let response_format = if opts.json_mode {
        Some(ResponseFormat {
            kind: "json_object".to_string(),
        })
    } else {
        None
    };

    let payload = ChatRequest {
        model: opts.model.to_string(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: opts.system_prompt.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: opts.user_prompt.to_string(),
            },
        ],
        temperature: opts.temperature,
        response_format,
    };

    for attempt in 1..=MAX_ATTEMPTS {
        let send_res = client
            .post(&api_url)
            .bearer_auth(opts.api_key)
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

                let body = truncate_error_body(&response.text().unwrap_or_default());
                if retryable && attempt < MAX_ATTEMPTS {
                    let wait_secs = retry_after.unwrap_or(1u64 << (attempt - 1));
                    eprintln!(
                        "[grokship] Transient API error ({status}). Retrying in {wait_secs}s..."
                    );
                    if wait_secs > 0 {
                        thread::sleep(Duration::from_secs(wait_secs));
                    }
                    continue;
                }

                return Err(GrokshipError::Api(format!(
                    "Grok API returned {status}: {body}"
                )));
            }
            Err(err) => {
                if attempt < MAX_ATTEMPTS {
                    let wait_secs = 1u64 << (attempt - 1);
                    eprintln!("[grokship] Network error ({err}). Retrying in {wait_secs}s...");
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

pub fn ask_grok(opts: &AskOptions<'_>) -> Result<GrokReply> {
    let raw_url = std::env::var("XAI_API_URL").unwrap_or_else(|_| DEFAULT_API_URL.to_string());
    ask_grok_at(&raw_url, opts)
}

pub fn list_models_at(raw_url: &str, api_key: &str) -> Result<Vec<String>> {
    let models_url = validate_api_url(raw_url)?;
    let client = Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| GrokshipError::Api(format!("Failed to initialize HTTP client: {e}")))?;

    let response = client
        .get(&models_url)
        .bearer_auth(api_key)
        .send()
        .map_err(|e| GrokshipError::Api(format!("Network error contacting Grok API: {e}")))?;

    let status = response.status();
    if !status.is_success() {
        let body = truncate_error_body(&response.text().unwrap_or_default());
        return Err(GrokshipError::Api(format!(
            "Grok API /models returned {status}: {body}"
        )));
    }

    let parsed: ModelsResponse = response
        .json()
        .map_err(|e| GrokshipError::Api(format!("Failed to parse /models JSON: {e}")))?;

    let mut ids: Vec<String> = parsed.data.into_iter().map(|m| m.id).collect();
    ids.sort();
    Ok(ids)
}

pub fn list_models(api_key: &str) -> Result<Vec<String>> {
    let raw_chat_url = std::env::var("XAI_API_URL").unwrap_or_else(|_| DEFAULT_API_URL.to_string());
    let models_url = models_url_from_chat_url(&raw_chat_url);
    list_models_at(&models_url, api_key)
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
    use super::{
        ask_grok_at, is_valid_conventional_commit, list_models_at, models_url_from_chat_url,
        strip_code_fences, validate_api_url, AskOptions,
    };
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    fn http_response(status: &str, extra_headers: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n{body}",
            body.len()
        )
    }

    fn spawn_mock_server(path: &str, responses: Vec<String>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for resp in responses {
                if let Ok((mut stream, _)) = listener.accept() {
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
                    let mut buf = [0u8; 4096];
                    let _ = stream.read(&mut buf);
                    let _ = stream.write_all(resp.as_bytes());
                    let _ = stream.flush();
                }
            }
        });
        format!("http://{addr}{path}")
    }

    #[test]
    fn strips_fenced_commit_message() {
        let raw = "```text\nfeat(cli): add release command\n```";
        assert_eq!(strip_code_fences(raw), "feat(cli): add release command");
    }

    #[test]
    fn validates_api_url_scheme_and_models_url() {
        assert!(validate_api_url("https://api.x.ai/v1/chat/completions").is_ok());
        assert!(validate_api_url("http://localhost:8080/v1/chat/completions").is_ok());
        assert!(validate_api_url("http://127.0.0.1:9000").is_ok());
        assert!(validate_api_url("http://evil.example.com/v1").is_err());
        assert_eq!(
            models_url_from_chat_url("https://api.x.ai/v1/chat/completions"),
            "https://api.x.ai/v1/models"
        );
    }

    #[test]
    fn validates_conventional_commit_messages() {
        assert!(is_valid_conventional_commit("feat(cli): add pr command"));
        assert!(is_valid_conventional_commit("fix!: drop legacy flag"));
        assert!(!is_valid_conventional_commit("random text without prefix"));
        assert!(!is_valid_conventional_commit("feat(cli): ok\nwith newline"));
    }

    #[test]
    fn retries_on_429_and_parses_usage() {
        let rate_limited = http_response(
            "429 Too Many Requests",
            "Retry-After: 0\r\n",
            r#"{"error":"rate limit"}"#,
        );
        let ok = http_response(
            "200 OK",
            "",
            r#"{"choices":[{"message":{"role":"assistant","content":"feat(api): add retry"}}],"usage":{"prompt_tokens":10,"completion_tokens":5,"total_tokens":15}}"#,
        );
        let url = spawn_mock_server("/v1/chat/completions", vec![rate_limited, ok]);

        let opts = AskOptions {
            api_key: "test-key",
            model: "grok-4",
            system_prompt: "sys",
            user_prompt: "usr",
            temperature: Some(0.2),
            json_mode: false,
        };
        let reply = ask_grok_at(&url, &opts).unwrap();
        assert_eq!(reply.content, "feat(api): add retry");
        assert_eq!(reply.usage.unwrap().total_tokens, 15);
    }

    #[test]
    fn lists_models_from_endpoint() {
        let ok = http_response(
            "200 OK",
            "",
            r#"{"data":[{"id":"grok-4"},{"id":"grok-3-mini"}]}"#,
        );
        let url = spawn_mock_server("/v1/models", vec![ok]);
        let models = list_models_at(&url, "test-key").unwrap();
        assert_eq!(models, vec!["grok-3-mini", "grok-4"]);
    }
}
