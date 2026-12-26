mod git;
mod grok;

use clap::{Parser, Subcommand};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process;

const MAX_DIFF_CHARS: usize = 16_000;

#[derive(Parser)]
#[command(
    name = "grokship",
    version,
    about = "Fast Rust CLI powered by Grok API for commits, code reviews, release notes, and X posts."
)]
struct Cli {
    /// Grok model to use (or set GROKSHIP_MODEL env var)
    #[arg(long, env = "GROKSHIP_MODEL", default_value = "grok-4", global = true)]
    model: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a Conventional Commit message from staged changes
    Commit {
        /// Commit immediately without asking for confirmation
        #[arg(short, long)]
        yes: bool,

        /// Print the generated commit message without committing
        #[arg(long)]
        dry_run: bool,
    },

    /// Review local code changes for bugs, security issues, and leaked secrets
    Review {
        /// Only review staged changes
        #[arg(long)]
        staged: bool,
    },

    /// Generate CHANGELOG notes, GitHub Release notes, and an X build-in-public post
    Release {
        /// Starting Git tag or commit (e.g. v0.1.0)
        #[arg(long)]
        since: Option<String>,

        /// Number of recent commits to analyze when --since is omitted
        #[arg(short = 'n', long, default_value_t = 20)]
        limit: usize,

        /// Prepend the generated output into CHANGELOG.md
        #[arg(long)]
        write_changelog: bool,
    },
}

fn require_api_key() -> Result<String, String> {
    std::env::var("XAI_API_KEY")
        .ok()
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| {
            "Missing XAI_API_KEY environment variable.\n\
             Set it first:\n  Linux/macOS: export XAI_API_KEY=\"your_key\"\n  Windows PS:  $env:XAI_API_KEY=\"your_key\""
                .to_string()
        })
}

fn confirm(prompt: &str) -> bool {
    print!("{prompt} [y/N]: ");
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        let answer = input.trim().to_lowercase();
        return answer == "y" || answer == "yes";
    }
    false
}

fn handle_commit(api_key: &str, model: &str, yes: bool, dry_run: bool) -> Result<(), String> {
    let diff = git::get_staged_diff()?;
    if diff.trim().is_empty() {
        return Err("No staged changes found. Run `git add` first.".to_string());
    }

    let trimmed_diff = git::truncate_text(&diff, MAX_DIFF_CHARS);
    let system = "You are a senior software engineer. Write a single concise Conventional Commit message \
                  (e.g. feat(scope): summary) based strictly on the provided git diff. \
                  Return ONLY the commit message with no quotes or markdown fences.";

    println!("[grokship] Analyzing staged diff with {model}...");
    let raw_msg = grok::ask_grok(api_key, model, system, &trimmed_diff)?;
    let message = grok::strip_code_fences(&raw_msg);

    println!("\nSuggested commit message:\n  {message}\n");

    if dry_run {
        return Ok(());
    }

    if yes || confirm("Commit with this message?") {
        git::commit(&message)?;
        println!("[ok] Committed successfully.");
    } else {
        println!("[cancelled] Commit aborted.");
    }
    Ok(())
}

fn handle_review(api_key: &str, model: &str, staged: bool) -> Result<(), String> {
    let diff = git::get_working_diff(staged)?;
    if diff.trim().is_empty() {
        return Err("No changes detected to review.".to_string());
    }

    let trimmed_diff = git::truncate_text(&diff, MAX_DIFF_CHARS);
    let system = "You are a pragmatic code reviewer. Analyze the git diff and list ONLY actionable issues: \
                  1) Bugs or logic errors, 2) Security risks or hardcoded secrets, 3) Performance or edge cases. \
                  Keep feedback crisp with file/line hints. If everything looks clean, say 'LGTM — no blocking issues found.'";

    println!("[grokship] Reviewing diff with {model}...\n");
    let review = grok::ask_grok(api_key, model, system, &trimmed_diff)?;
    println!("{review}");
    Ok(())
}

fn handle_release(
    api_key: &str,
    model: &str,
    since: Option<&str>,
    limit: usize,
    write_changelog: bool,
) -> Result<(), String> {
    let commits = git::get_commits(since, limit)?;
    if commits.trim().is_empty() {
        return Err("No commits found in the specified range.".to_string());
    }

    let trimmed = git::truncate_text(&commits, MAX_DIFF_CHARS);
    let system = "You are a developer advocate helping an open-source maintainer ship a release. \
                  From the git log, produce exactly three clean Markdown sections:\n\
                  ## Changelog\n(grouped bullet points: Added, Changed, Fixed)\n\n\
                  ## GitHub Release Notes\n(short user-facing highlights)\n\n\
                  ## X (Build-in-Public Post)\n(one punchy developer post under 260 characters, no cringe hashtags).";

    println!("[grokship] Generating release bundle with {model}...\n");
    let output = grok::ask_grok(api_key, model, system, &trimmed)?;
    println!("{output}");

    if write_changelog {
        let path = Path::new("CHANGELOG.md");
        let existing = fs::read_to_string(path).unwrap_or_default();
        let updated = if existing.trim().is_empty() {
            format!("# Changelog\n\n{output}\n")
        } else {
            format!("{output}\n\n---\n\n{existing}")
        };
        fs::write(path, updated).map_err(|e| format!("Failed to write CHANGELOG.md: {e}"))?;
        println!("\n[ok] Updated CHANGELOG.md.");
    }

    Ok(())
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let api_key = require_api_key()?;

    match cli.command {
        Commands::Commit { yes, dry_run } => handle_commit(&api_key, &cli.model, yes, dry_run),
        Commands::Review { staged } => handle_review(&api_key, &cli.model, staged),
        Commands::Release {
            since,
            limit,
            write_changelog,
        } => handle_release(&api_key, &cli.model, since.as_deref(), limit, write_changelog),
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("[error] {err}");
        process::exit(1);
    }
}
