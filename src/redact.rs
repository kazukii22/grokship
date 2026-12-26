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
                "OpenAI API key",
                Regex::new(r"\bsk-(?:proj-)?[A-Za-z0-9_-]{20,}\b")
                    .expect("valid OpenAI key regex"),
            ),
            (
                "GitHub token",
                Regex::new(r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})\b")
                    .expect("valid GitHub token regex"),
            ),
            (
                "AWS access key",
                Regex::new(r"\bAKIA[0-9A-Z]{16}\b").expect("valid AWS key regex"),
            ),
            (
                "Slack token",
                Regex::new(r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b").expect("valid Slack token regex"),
            ),
        ]
    })
}

fn generic_assignment_pattern() -> &'static Regex {
    static GENERIC: OnceLock<Regex> = OnceLock::new();
    GENERIC.get_or_init(|| {
        Regex::new(
            r#"(?i)\b(api[_-]?key|secret|token|password|passwd|private[_-]?key)\b(\s*[:=]\s*["'])([^"'\r\n]{8,})(["'])"#,
        )
        .expect("valid generic secret regex")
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

    let mut generic_matches = 0usize;
    let replaced = generic_assignment_pattern().replace_all(&current, |caps: &Captures| {
        if &caps[3] == REDACTED_TOKEN {
            caps[0].to_string()
        } else {
            generic_matches += 1;
            format!("{}{}{}{}", &caps[1], &caps[2], REDACTED_TOKEN, &caps[4])
        }
    });
    if generic_matches > 0 {
        count += generic_matches;
        categories.push("hardcoded credential");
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
    fn redacts_provider_keys_and_assignments() {
        let diff = r#"
+const XAI = "xai-abcdefghijklmnopqrstuvwxyz123456";
+const AWS = "AKIAIOSFODNN7EXAMPLE";
+let password = "super_secret_password_99";
"#;
        let report = redact_secrets(diff);
        assert_eq!(report.count, 3);
        assert!(!report.text.contains("xai-abcdefghijklmnopqrstuvwxyz123456"));
        assert!(!report.text.contains("AKIAIOSFODNN7EXAMPLE"));
        assert!(!report.text.contains("super_secret_password_99"));
        assert!(report.text.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn leaves_clean_code_untouched() {
        let diff = "fn add(a: i32, b: i32) -> i32 { a + b }";
        let report = redact_secrets(diff);
        assert_eq!(report.count, 0);
        assert_eq!(report.text, diff);
    }
}
