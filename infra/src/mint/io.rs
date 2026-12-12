//! What `infra mint` talks to: vendor APIs over HTTPS, GitHub secrets
//! through the `gh` CLI, and `keytool`. Each is a trait, so the tests run
//! the whole mint against fakes.
//!
//! Values travel only in request bodies and on stdin, never on a command
//! line, in a file or in a log (secrets stance rule 8).

use anyhow::{Context, bail};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

/// One HTTPS call: method, URL, an optional bearer token and an optional
/// JSON body. Answers the status and the body text; a non-2xx status is an
/// answer, not an error.
pub trait Http {
    fn call(
        &mut self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&str>,
    ) -> anyhow::Result<(u16, String)>;
}

/// GitHub secrets and variables of one repository. A target is `repo` or
/// an environment name.
pub trait Store {
    /// The repository's environments. A secret can't be written to one
    /// that doesn't exist yet (the `github` stack makes them).
    fn environments(&mut self) -> anyhow::Result<Vec<String>>;
    fn list_secrets(&mut self, target: &str) -> anyhow::Result<Vec<String>>;
    fn set_secret(&mut self, target: &str, name: &str, value: &str) -> anyhow::Result<()>;
    fn delete_secret(&mut self, target: &str, name: &str) -> anyhow::Result<()>;
    fn list_variables(&mut self) -> anyhow::Result<Vec<String>>;
    fn set_variable(&mut self, name: &str, value: &str) -> anyhow::Result<()>;
}

/// Makes the Android release keystore protected by a password.
pub trait Keystore {
    fn make(&mut self, password: &str) -> anyhow::Result<Vec<u8>>;
}

/// HTTPS with ureq: rustls on aws-lc-rs, so post-quantum key exchange
/// where the vendor offers it (security rule 6).
pub struct Ureq {
    agent: ureq::Agent,
}

impl Ureq {
    pub fn new() -> Self {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build()
            .into();
        Self { agent }
    }
}

impl Http for Ureq {
    fn call(
        &mut self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&str>,
    ) -> anyhow::Result<(u16, String)> {
        let mut request = ureq::http::Request::builder().method(method).uri(url);
        if let Some(token) = bearer {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        if body.is_some() {
            request = request.header("Content-Type", "application/json");
        }
        let request = request
            .body(body.unwrap_or_default().to_string())
            .with_context(|| format!("{method} {url}: bad request"))?;
        // The error names the URL only: a value never reaches a message.
        let mut response = self
            .agent
            .run(request)
            .map_err(|e| anyhow::anyhow!("{method} {url}: {e}"))?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| anyhow::anyhow!("{method} {url}: reading the answer: {e}"))?;
        Ok((status, text))
    }
}

/// GitHub through the `gh` CLI, which seals each value for GitHub. `gh`
/// reads its token from `GH_TOKEN`; values go in on stdin.
pub struct Gh {
    pub repository: String,
}

impl Gh {
    fn command(&self, args: &[&str], target: Option<&str>) -> Command {
        let mut cmd = Command::new("gh");
        cmd.args(args).args(["--repo", &self.repository]);
        if let Some(env) = target.filter(|t| *t != "repo") {
            cmd.args(["--env", env]);
        }
        cmd
    }

    fn output(mut cmd: Command, what: &str) -> anyhow::Result<String> {
        let out = cmd.output().with_context(|| format!("running gh {what}"))?;
        if !out.status.success() {
            bail!("gh {what}: {}", String::from_utf8_lossy(&out.stderr).trim());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn lines(text: &str) -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect()
    }
}

impl Store for Gh {
    fn environments(&mut self) -> anyhow::Result<Vec<String>> {
        let path = format!("repos/{}/environments?per_page=100", self.repository);
        let mut cmd = Command::new("gh");
        cmd.args(["api", &path, "--jq", ".environments[].name"]);
        Ok(Self::lines(&Self::output(cmd, "api environments")?))
    }

    fn list_secrets(&mut self, target: &str) -> anyhow::Result<Vec<String>> {
        let cmd = self.command(
            &["secret", "list", "--json", "name", "-q", ".[].name"],
            Some(target),
        );
        Ok(Self::lines(&Self::output(cmd, "secret list")?))
    }

    fn set_secret(&mut self, target: &str, name: &str, value: &str) -> anyhow::Result<()> {
        let mut cmd = self.command(&["secret", "set", name], Some(target));
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("running gh secret set")?;
        child
            .stdin
            .take()
            .context("gh secret set: no stdin")?
            .write_all(value.as_bytes())?;
        let mut err = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            stderr.read_to_string(&mut err)?;
        }
        if !child.wait()?.success() {
            bail!("gh secret set {name} ({target}): {}", err.trim());
        }
        Ok(())
    }

    fn delete_secret(&mut self, target: &str, name: &str) -> anyhow::Result<()> {
        let cmd = self.command(&["secret", "delete", name], Some(target));
        Self::output(cmd, "secret delete").map(|_| ())
    }

    fn list_variables(&mut self) -> anyhow::Result<Vec<String>> {
        let cmd = self.command(
            &["variable", "list", "--json", "name", "-q", ".[].name"],
            None,
        );
        Ok(Self::lines(&Self::output(cmd, "variable list")?))
    }

    fn set_variable(&mut self, name: &str, value: &str) -> anyhow::Result<()> {
        // A variable is not a secret, so its value may be an argument.
        let cmd = self.command(&["variable", "set", name, "--body", value], None);
        Self::output(cmd, "variable set").map(|_| ())
    }
}

/// `keytool`, which reads the password from the environment.
pub struct Keytool;

impl Keystore for Keytool {
    fn make(&mut self, password: &str) -> anyhow::Result<Vec<u8>> {
        let dir = std::env::temp_dir().join(format!(
            "infra-mint-{}-{}",
            std::process::id(),
            super::local::random_hex(8)?
        ));
        std::fs::create_dir(&dir)?;
        let path = dir.join("release.keystore");
        let status = Command::new("keytool")
            .args(["-genkeypair", "-noprompt", "-keystore"])
            .arg(&path)
            .args([
                "-alias",
                "release",
                "-keyalg",
                "RSA",
                "-keysize",
                "2048",
                "-validity",
                "10000",
                "-dname",
                "CN=jimhillr playtest",
                "-storepass:env",
                "KS_PASS",
                "-keypass:env",
                "KS_PASS",
            ])
            .env("KS_PASS", password)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let bytes = std::fs::read(&path);
        let _ = std::fs::remove_dir_all(&dir);
        if !status.context("running keytool")?.success() {
            bail!("keytool failed");
        }
        Ok(bytes?)
    }
}
