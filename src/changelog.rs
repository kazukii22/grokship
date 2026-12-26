use crate::error::Result;
use serde::Serialize;
use std::fs;
use std::path::Path;

pub const X_POST_MAX_CHARS: usize = 280;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReleaseBundle {
    pub changelog: String,
    pub release_notes: String,
    pub x_post: String,
}

#[derive(Copy, Clone)]
enum Section {
    Changelog,
    ReleaseNotes,
    XPost,
}

pub fn check_x_post_length(post: &str) -> (usize, bool) {
    let count = post.trim().chars().count();
    (count, count > X_POST_MAX_CHARS)
}

pub fn parse_release_bundle(markdown: &str) -> ReleaseBundle {
    let mut changelog_lines = Vec::new();
    let mut notes_lines = Vec::new();
    let mut x_lines = Vec::new();
    let mut current: Option<Section> = None;

    for line in markdown.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            let lower = heading.trim().to_lowercase();
            if lower.contains("changelog") {
                current = Some(Section::Changelog);
                continue;
            }
            if lower.contains("release notes") {
                current = Some(Section::ReleaseNotes);
                continue;
            }
            if lower == "x"
                || lower.starts_with("x ")
                || lower.starts_with("x(")
                || lower.contains("build-in-public")
            {
                current = Some(Section::XPost);
                continue;
            }
        }

        match current {
            Some(Section::Changelog) => changelog_lines.push(line),
            Some(Section::ReleaseNotes) => notes_lines.push(line),
            Some(Section::XPost) => x_lines.push(line),
            None => {}
        }
    }

    let changelog = changelog_lines.join("\n").trim().to_string();
    let mut release_notes = notes_lines.join("\n").trim().to_string();
    let x_post = x_lines.join("\n").trim().to_string();

    if changelog.is_empty() && release_notes.is_empty() && x_post.is_empty() {
        release_notes = markdown.trim().to_string();
    }

    ReleaseBundle {
        changelog,
        release_notes,
        x_post,
    }
}

pub fn prepend_changelog_content(existing: &str, entry: &str, version_label: &str) -> String {
    let clean_entry = entry.trim();
    let section = format!("## [{version_label}]\n\n{clean_entry}");
    let normalized = existing.replace("\r\n", "\n");

    if normalized.trim().is_empty() {
        return format!("# Changelog\n\n{section}\n");
    }

    let trimmed_start = normalized.trim_start();
    if trimmed_start.starts_with("# ") {
        if let Some(newline_idx) = trimmed_start.find('\n') {
            let header = trimmed_start[..newline_idx].trim_end();
            let rest = trimmed_start[newline_idx + 1..].trim_start();
            if rest.is_empty() {
                return format!("{header}\n\n{section}\n");
            }
            let mut out = format!("{header}\n\n{section}\n\n{rest}");
            if !out.ends_with('\n') {
                out.push('\n');
            }
            return out;
        }
        return format!("{}\n\n{section}\n", trimmed_start.trim_end());
    }

    let mut out = format!("# Changelog\n\n{section}\n\n{trimmed_start}");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn update_changelog_file(path: &Path, entry: &str, version_label: &str) -> Result<()> {
    let existing = if path.exists() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };
    let updated = prepend_changelog_content(&existing, entry, version_label);
    fs::write(path, updated)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{check_x_post_length, parse_release_bundle, prepend_changelog_content};

    #[test]
    fn parses_three_release_sections_cleanly() {
        let raw = "\
## Changelog
- Added secret redaction
- Fixed changelog formatting

## GitHub Release Notes
Cleaner releases with local secret protection.

## X (Build-in-Public Post)
Just shipped grokship v0.3.0 in Rust with local secret redaction and doctor checks.";

        let bundle = parse_release_bundle(raw);
        assert!(bundle.changelog.contains("Added secret redaction"));
        assert!(!bundle.changelog.contains("Just shipped"));
        assert!(bundle.release_notes.contains("Cleaner releases"));
        assert!(bundle.x_post.contains("grokship v0.3.0"));
        assert!(!check_x_post_length(&bundle.x_post).1);
    }

    #[test]
    fn inserts_new_release_under_changelog_heading() {
        let existing = "# Changelog\n\n## [v0.1.0]\n\n- Initial release\n";
        let updated = prepend_changelog_content(existing, "- Added PR command", "v0.3.0");
        assert!(updated.starts_with(
            "# Changelog\n\n## [v0.3.0]\n\n- Added PR command\n\n## [v0.1.0]"
        ));
    }

    #[test]
    fn flags_overlong_x_posts() {
        let long_post = "a".repeat(285);
        let (len, over) = check_x_post_length(&long_post);
        assert_eq!(len, 285);
        assert!(over);
    }
}
