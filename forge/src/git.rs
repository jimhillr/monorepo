//! Plain git, authenticated by an `http.extraHeader` passed through the
//! environment, so the token is never in a URL, an argument or `.git/config`.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail};
use serde::Serialize;

pub struct Git {
    dir: PathBuf,
    url: String,
    header: String,
}

/// What a push did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "outcome", content = "detail")]
pub enum Push {
    Accepted,
    /// The host refused it (protection, hook): the line that says why.
    Refused(String),
    /// It failed for another reason (auth, network). Never a pass.
    Error(String),
}

/// Sort a push's result. An auth or network failure is not a refusal, or a
/// broken token would make cases 1 and 2 look green.
pub fn classify_push(success: bool, stderr: &str) -> Push {
    if success {
        return Push::Accepted;
    }
    let lower = stderr.to_lowercase();
    let refused = [
        "pre-receive hook declined",
        "protected branch",
        "not allowed to push",
        "not allowed to force push",
        "[remote rejected]",
        "push declined",
    ];
    let errors = [
        "authentication failed",
        "could not read",
        "unable to access",
        "403",
        "could not resolve",
        "repository not found",
    ];
    let why = stderr
        .lines()
        .find(|l| {
            let l = l.to_lowercase();
            refused.iter().any(|r| l.contains(r))
        })
        .unwrap_or("")
        .trim()
        .to_string();
    if errors.iter().any(|e| lower.contains(e)) && why.is_empty() {
        return Push::Error(first_line(stderr));
    }
    if !why.is_empty() {
        return Push::Refused(why);
    }
    Push::Error(first_line(stderr))
}

fn first_line(s: &str) -> String {
    s.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("no output")
        .to_string()
}

impl Git {
    /// Clone `branch` shallowly into `dir`.
    pub fn clone(url: &str, header: &str, branch: &str, dir: &Path) -> Result<Self> {
        let g = Self {
            dir: dir.to_path_buf(),
            url: url.into(),
            header: header.into(),
        };
        let d = dir.to_string_lossy().into_owned();
        g.run_in(
            None,
            &[
                "clone", "--quiet", "--depth", "1", "--branch", branch, url, &d,
            ],
        )?;
        Ok(g)
    }

    fn command(&self, cwd: Option<&Path>) -> Command {
        let mut c = Command::new("git");
        if let Some(cwd) = cwd {
            c.current_dir(cwd);
        }
        c.env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CONFIG_COUNT", "3")
            .env("GIT_CONFIG_KEY_0", "http.extraHeader")
            .env("GIT_CONFIG_VALUE_0", &self.header)
            .env("GIT_CONFIG_KEY_1", "user.name")
            .env("GIT_CONFIG_VALUE_1", "forge conformance")
            .env("GIT_CONFIG_KEY_2", "user.email")
            .env("GIT_CONFIG_VALUE_2", "conformance@invalid")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["-c", "credential.helper="]);
        c
    }

    fn run_in(&self, cwd: Option<&Path>, args: &[&str]) -> Result<String> {
        let out = self.command(cwd).args(args).output()?;
        if !out.status.success() {
            bail!(
                "git {}: {}",
                args.first().unwrap_or(&""),
                first_line(&String::from_utf8_lossy(&out.stderr))
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    pub fn run(&self, args: &[&str]) -> Result<String> {
        self.run_in(Some(&self.dir), args)
    }

    /// Start a new branch at the clone's main.
    pub fn branch_from(&self, base: &str, name: &str) -> Result<()> {
        self.run(&["checkout", "--quiet", "-B", name, base])?;
        Ok(())
    }

    pub fn commit_all(&self, message: &str) -> Result<String> {
        self.run(&["add", "--all"])?;
        self.run(&["commit", "--quiet", "--allow-empty", "-m", message])?;
        self.run(&["rev-parse", "HEAD"])
    }

    /// A parentless commit, for the force-push case.
    pub fn orphan_commit(&self, name: &str, message: &str) -> Result<String> {
        self.run(&["checkout", "--quiet", "--orphan", name])?;
        self.commit_all(message)
    }

    pub fn push(&self, refspec: &str, force: bool, options: &[String]) -> Result<Push> {
        let mut args: Vec<&str> = vec!["push", "--porcelain"];
        if force {
            args.push("--force");
        }
        for o in options {
            args.push("-o");
            args.push(o);
        }
        args.push(&self.url);
        args.push(refspec);
        let out = self.command(Some(&self.dir)).args(&args).output()?;
        let mut text = String::from_utf8_lossy(&out.stderr).into_owned();
        text.push('\n');
        text.push_str(&String::from_utf8_lossy(&out.stdout));
        Ok(classify_push(out.status.success(), &text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_protected_branch_refusal_is_a_refusal() {
        let gitlab = "remote: GitLab: You are not allowed to push code to protected branches on this project.\nTo https://gitlab.com/x.git\n ! [remote rejected] HEAD -> main (pre-receive hook declined)\nerror: failed to push some refs";
        assert!(matches!(classify_push(false, gitlab), Push::Refused(_)));
        let force = "remote: GitLab: You are not allowed to force push code to a protected branch on this project.\n ! [remote rejected] HEAD -> main (pre-receive hook declined)";
        assert!(matches!(classify_push(false, force), Push::Refused(_)));
    }

    #[test]
    fn an_auth_failure_is_never_a_refusal() {
        let auth = "remote: HTTP Basic: Access denied.\nfatal: Authentication failed for 'https://gitlab.com/x.git/'";
        assert!(matches!(classify_push(false, auth), Push::Error(_)));
        let net = "fatal: unable to access 'https://gitlab.com/x.git/': Could not resolve host: gitlab.com";
        assert!(matches!(classify_push(false, net), Push::Error(_)));
    }

    #[test]
    fn a_successful_push_is_accepted() {
        assert_eq!(classify_push(true, ""), Push::Accepted);
    }
}
