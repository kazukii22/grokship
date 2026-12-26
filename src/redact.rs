use regex::{Captures, Regex};
use std::sync::OnceLock;

const REDACTED_TOKEN: &str = "[REDACTED_SECRET]";

#[derive(Debug, Clone)]
pub struct RedactionReport {
    pub text: String,
    pub count: usize,
    pub categories: Vec<&'static str>,
}

fn token_patterns() -> &'static Vec<(&'static str, Regex)> {
    static PATTERNS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        vec![
            (
                "PEM private key",
                Regex::new(
                    r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
                )
                .expect("valid PEM regex"),
            ),
            (
                "xAI API key",
                Regex::new(r"\bxai-[A-Za-z0-9_-]{20,}\b").expect("valid xAI key regex"),
            ),
            (
                "Anthropic API key",
                Regex::new(r"\bsk-ant-[A-Za-z0-9_-]{20,}\b").expect("valid Anthropic key regex"),
            ),
            (
                "OpenAI API key",
                Regex::new(r"\bsk-(?:proj-)?[A-Za-z0-9_-]{20,}\b")
                    .expect("valid OpenAI key regex"),
            ),
            (
                "Google API key",
                Regex::new(r"\bAIza[0-9A-Za-z_-]{35}\b").expect("valid Google key regex"),
            ),
            (
                "Stripe key",
                Regex::new(r"\b(?:sk|rk)_(?:live|test)_[0-9A-Za-z]{16,}\b")
                    .expect("valid Stripe key regex"),
            ),
            (
                "GitHub token",
                Regex::new(r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})\b")
                    .expect("valid GitHub token regex"),
            ),
            (
                "AWS access key",
                Regex::new(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b").expect("valid AWS key regex"),
            ),
            (
                "Slack token",
                Regex::new(r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b").expect("valid Slack token regex"),
            ),
            (
                "JWT token",
                Regex::new(r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b")
                    .expect("valid JWT regex"),
            ),
        ]
    })
}

fn url_credential_pattern() -> &'static Regex {
    static URL_RE: OnceLock<Regex> = OnceLock::new();
    URL_RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b((?:postgres(?:ql)?|mysql|mongodb(?:\+srv)?|redis|rediss|amqp|https?)://[^:\s/@]+:)([^@\s/]+)(@)",
        )
        .expect("valid url credential regex")
    })
}

fn quoted_assignment_pattern() -> &'static Regex {
    static QUOTED: OnceLock<Regex> = OnceLock::new();
    QUOTED.get_or_init(|| {
        Regex::new(
            r#"(?i)\b([A-Z0-9_]*(?:api[_-]?key|secret|token|password|passwd|private[_-]?key))\b(\s*[:=]\s*["'])([^"'\r\n]{8,})(["'])"#,
        )
        .expect("valid quoted secret regex")
    })
}

fn env_assignment_pattern() -> &'static Regex {
    static ENV_RE: OnceLock<Regex> = OnceLock::new();
    ENV_RE.get_or_init(|| {
        Regex::new(
            r#"(?im)^([+\-\s]*(?:export\s+)?[A-Z0-9_]*(?:API[_-]?KEY|SECRET|TOKEN|PASSWORD|PASSWD|PRIVATE[_-]?KEY))(\s*=\s*)([^\s#'"`]{8,})"#,
        )
        .expect("valid env secret regex")
    })
}

pub fn redact_secrets(input: &str) -> RedactionReport {
    let mut current = input.to_string();
    let mut count = 0usize;
    let mut categories = Vec::new();

    for (label, regex) in token_patterns() {
        let mut matched = 0usize;
        let replaced = regex.replace_all(&current, |_: &Captures| {
            matched += 1;
            REDACTED_TOKEN
        });
        if matched > 0 {
            count += matched;
            categories.push(*label);
            current = replaced.into_owned();
        }
    }

    let mut url_matches = 0usize;
    let replaced = url_credential_pattern().replace_all(&current, |caps: &Captures| {
        if &caps[2] == REDACTED_TOKEN {
            caps[0].to_string()
        } else {
            url_matches += 1;
            format!("{}{REDACTED_TOKEN}{}", &caps[1], &caps[3])
        }
    });
    if url_matches > 0 {
        count += url_matches;
        categories.push("URL credential");
        current = replaced.into_owned();
    }

    let mut quoted_matches = 0usize;
    let replaced = quoted_assignment_pattern().replace_all(&current, |caps: &Captures| {
        if &caps[3] == REDACTED_TOKEN {
            caps[0].to_string()
        } else {
            quoted_matches += 1;
            format!("{}{}{REDACTED_TOKEN}{}", &caps[1], &caps[2], &caps[4])
        }
    });
    if quoted_matches > 0 {
        count += quoted_matches;
        categories.push("hardcoded credential");
        current = replaced.into_owned();
    }

    let mut env_matches = 0usize;
    let replaced = env_assignment_pattern().replace_all(&current, |caps: &Captures| {
        if &caps[3] == REDACTED_TOKEN || caps[3].starts_with('$') {
            caps[0].to_string()
        } else {
            env_matches += 1;
            format!("{}{}{REDACTED_TOKEN}", &caps[1], &caps[2])
        }
    });
    if env_matches > 0 {
        count += env_matches;
        categories.push("unquoted env secret");
        current = replaced.into_owned();
    }

    RedactionReport {
        text: current,
        count,
        categories,
    }
}

#[cfg(test)]
mod tests {
    use super::redact_secrets;

    #[test]
    fn redacts_provider_keys_urls_and_env_secrets() {
        let diff = r#"
+const XAI = "xai-abcdefghijklmnopqrstuvwxyz123456";
+const AWS = "ASIAIOSFODNN7EXAMPLE";
+const STRIPE = "sk_live_1234567890abcdef1234";
+DATABASE_URL=postgres://admin:superpass123@db.internal:5432/prod
+DB_PASSWORD=unquoted_secret_value_99
+let password = "quoted_secret_password_99";
"#;
        let report = redact_secrets(diff);
        assert_eq!(report.count, 6);
        assert!(!report.text.contains("xai-abcdefghijklmnopqrstuvwxyz123456"));
        assert!(!report.text.contains("ASIAIOSFODNN7EXAMPLE"));
        assert!(!report.text.contains("sk_live_1234567890abcdef1234"));
        assert!(!report.text.contains("superpass123"));
        assert!(!report.text.contains("unquoted_secret_value_99"));
        assert!(!report.text.contains("quoted_secret_password_99"));
        assert!(report.text.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn leaves_clean_code_and_env_refs_untouched() {
        let diff = "fn add(a: i32, b: i32) -> i32 { a + b }\nAPI_KEY=$MY_ENV_VAR\n";
        let report = redact_secrets(diff);
        assert_eq!(report.count, 0);
        assert_eq!(report.text, diff);
    }
}
