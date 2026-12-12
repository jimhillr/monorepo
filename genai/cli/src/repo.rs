//! Thin I/O adapters for git, `chores`, and authenticated GitHub REST calls.

use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// In-memory forge token that never exposes its value in `Debug` output.
pub struct SecretToken(String);

impl SecretToken {
    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretToken(<redacted>)")
    }
}

/// Summary of an open GitHub pull request from the REST API.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubPull {
    pub number: u64,
    pub title: String,
    pub html_url: String,
    pub draft: bool,
    pub updated_at: String,
    pub user: GitHubUser,
    pub head: GitHubHead,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubUser {
    pub login: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubHead {
    #[serde(rename = "ref")]
    pub ref_name: String,
}

/// Result of querying open GitHub PRs.
#[derive(Debug)]
pub enum GitHubPullsResult {
    Ok(Vec<GitHubPull>),
    RateLimited { status: u16, message: String },
}

/// Locate the monorepo root from `explicit` or by walking up from cwd.
///
/// # Errors
///
/// Returns an error if no directory containing `AGENTS.md` and `issues/README.md` is found.
pub fn find_root(explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(root) = explicit {
        return Ok(root);
    }
    let cwd = std::env::current_dir().context("reading current directory")?;
    for dir in cwd.ancestors() {
        if dir.join("AGENTS.md").is_file() && dir.join("issues/README.md").is_file() {
            return Ok(dir.to_path_buf());
        }
    }
    bail!(
        "no repo root (AGENTS.md + issues/README.md) above {}; pass --root",
        cwd.display()
    )
}

/// Run `chores --root <root> <args...>`, preferring a prebuilt binary before `cargo run`.
///
/// # Errors
///
/// Returns an error if invoking `chores` fails at the OS process level.
pub fn run_chores(root: &Path, args: &[&str]) -> Result<Output> {
    let local_bin = root.join("chores/target/debug/chores");
    if local_bin.is_file() {
        return Command::new(&local_bin)
            .arg("--root")
            .arg(root)
            .args(args)
            .output()
            .with_context(|| format!("running {}", local_bin.display()));
    }

    match Command::new("chores")
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
    {
        Ok(out) => Ok(out),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Command::new("cargo")
            .args(["run", "--quiet", "--manifest-path"])
            .arg(root.join("chores/Cargo.toml"))
            .args(["--", "--root"])
            .arg(root)
            .args(args)
            .output()
            .context("running chores via cargo"),
        Err(err) => Err(err).context("running chores"),
    }
}

/// Check `chores creds token github.com` and capture the token without logging or printing it.
///
/// # Errors
///
/// Returns an error only if running `chores` fails; a non-zero exit returns `Ok(None)`.
pub fn github_token(root: &Path) -> Result<Option<SecretToken>> {
    let out = run_chores(root, &["creds", "token", "github.com"])?;
    if !out.status.success() {
        return Ok(None);
    }
    let token = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if token.is_empty() {
        return Ok(None);
    }
    Ok(Some(SecretToken(token)))
}

/// Run a `git -C <root>` command and return its `Output`.
///
/// # Errors
///
/// Returns an error if spawning `git` fails.
pub fn git(root: &Path, args: &[&str]) -> Result<Output> {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .with_context(|| format!("running git {}", args.join(" ")))
}

/// Build the `curl -sS -K -` config string passed on stdin (never argv).
pub fn github_curl_config(url: &str, token: &SecretToken) -> String {
    let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        "url = \"{}\"\nheader = \"Authorization: Bearer {}\"\nheader = \"Accept: application/vnd.github+json\"\nheader = \"X-GitHub-Api-Version: 2022-11-28\"\nuser-agent = \"jimhillr-genai\"\nwrite-out = \"\\n%{{http_code}}\"\n",
        q(url),
        q(token.as_str())
    )
}

/// Fetch open pull requests for `jimhillr/monorepo` using `curl -sS -K -` with stdin auth.
///
/// # Errors
///
/// Returns an error if `curl` fails to spawn or GitHub returns an unexpected HTTP error or malformed JSON.
pub fn fetch_open_pulls(token: &SecretToken) -> Result<GitHubPullsResult> {
    let mut all = Vec::new();
    for page in 1..=10 {
        let url = format!(
            "https://api.github.com/repos/jimhillr/monorepo/pulls?state=open&per_page=100&page={page}"
        );
        let (body, status) = curl_get_github(&url, token)?;
        if status == 403 || status == 429 {
            let msg = parse_error_message(&body);
            return Ok(GitHubPullsResult::RateLimited {
                status,
                message: msg,
            });
        }
        if status != 200 {
            bail!(
                "GitHub pulls API returned HTTP {status}: {}",
                parse_error_message(&body)
            );
        }
        let batch: Vec<GitHubPull> =
            serde_json::from_str(&body).context("parsing GitHub open pulls JSON")?;
        let count = batch.len();
        all.extend(batch);
        if count < 100 {
            break;
        }
    }
    Ok(GitHubPullsResult::Ok(all))
}

fn curl_get_github(url: &str, token: &SecretToken) -> Result<(String, u16)> {
    let mut child = Command::new("curl")
        .args(["-sS", "-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("spawning curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(github_curl_config(url, token).as_bytes())?;
    }
    let out = child.wait_with_output().context("waiting for curl")?;
    if !out.status.success() && out.stdout.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!("curl failed: {}", err.trim());
    }
    Ok(split_http_status(&String::from_utf8_lossy(&out.stdout)))
}

fn split_http_status(out: &str) -> (String, u16) {
    match out.rsplit_once('\n') {
        Some((body, code)) => (body.to_string(), code.trim().parse().unwrap_or(0)),
        None => (String::new(), out.trim().parse().unwrap_or(0)),
    }
}

fn parse_error_message(body: &str) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["message"].as_str().map(str::to_string))
        .unwrap_or_else(|| "no message".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_token_debug_is_redacted() {
        let tok = SecretToken("ghs_super_secret".to_string());
        assert_eq!(format!("{tok:?}"), "SecretToken(<redacted>)");
        assert!(!format!("{tok:?}").contains("ghs_super_secret"));
    }

    #[test]
    fn curl_config_places_auth_on_stdin_config() {
        let tok = SecretToken("tok\"1".to_string());
        let cfg = github_curl_config("https://api.github.com/repos/jimhillr/monorepo/pulls", &tok);
        assert!(cfg.contains("header = \"Authorization: Bearer tok\\\"1\""));
        assert!(cfg.contains("user-agent = \"jimhillr-genai\""));
    }

    #[test]
    fn splits_status_from_body() {
        assert_eq!(split_http_status("[]\n200"), ("[]".into(), 200));
        assert_eq!(split_http_status("403"), (String::new(), 403));
    }

    #[test]
    fn error_message_comes_from_the_json_body() {
        assert_eq!(
            parse_error_message(r#"{"message":"API rate limit exceeded"}"#),
            "API rate limit exceeded"
        );
        assert_eq!(parse_error_message("<html>"), "no message");
        assert_eq!(parse_error_message(r#"{"other":1}"#), "no message");
    }

    #[test]
    fn explicit_root_wins_over_the_working_directory() -> Result<()> {
        let root = PathBuf::from("/somewhere/else");
        assert_eq!(find_root(Some(root.clone()))?, root);
        Ok(())
    }

    #[test]
    fn run_chores_prefers_the_built_binary_in_the_repo() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir()?;
        let bin = dir.path().join("chores/target/debug/chores");
        crate::test_git::write(
            dir.path(),
            "chores/target/debug/chores",
            "#!/bin/sh\necho \"$@\"\n",
        );
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755))?;
        let out = run_chores(dir.path(), &["next-task", "--json"])?;
        assert!(out.status.success());
        let echoed = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            echoed.trim(),
            format!("--root {} next-task --json", dir.path().display())
        );
        Ok(())
    }

    #[test]
    fn github_token_is_none_when_chores_fails_or_prints_nothing() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir()?;
        let bin = dir.path().join("chores/target/debug/chores");
        for (script, want) in [
            ("#!/bin/sh\nexit 1\n", None),
            ("#!/bin/sh\necho\n", None),
            ("#!/bin/sh\necho ghs_fixture\n", Some("ghs_fixture")),
        ] {
            crate::test_git::write(dir.path(), "chores/target/debug/chores", script);
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755))?;
            let token = github_token(dir.path())?;
            assert_eq!(token.as_ref().map(SecretToken::as_str), want);
        }
        Ok(())
    }
}
