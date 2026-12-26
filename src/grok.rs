use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const DEFAULT_API_URL: &str = "https://api.x.ai/v1/chat/completions";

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

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

pub fn ask_grok(
    api_key: &str,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))?;

    let api_url = std::env::var("XAI_API_URL").unwrap_or_else(|_| DEFAULT_API_URL.to_string());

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

    let response = client
        .post(&api_url)
        .bearer_auth(api_key)
        .json(&payload)
        .send()
        .map_err(|e| format!("Network error contacting Grok API: {e}"))?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_default();
        return Err(format!("Grok API returned {status}: {body}"));
    }

    let parsed: ChatResponse = response
        .json()
        .map_err(|e| format!("Failed to parse Grok API JSON: {e}"))?;

    parsed
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Grok API returned an empty response.".to_string())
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

#[cfg(test)]
mod tests {
    use super::strip_code_fences;

    #[test]
    fn strips_fenced_commit_message() {
        let raw = "```text\nfeat(cli): add release command\n```";
        assert_eq!(strip_code_fences(raw), "feat(cli): add release command");
    }

    #[test]
    fn keeps_plain_text_as_is() {
        let raw = "fix(git): handle empty diff gracefully";
        assert_eq!(strip_code_fences(raw), raw);
    }
}
