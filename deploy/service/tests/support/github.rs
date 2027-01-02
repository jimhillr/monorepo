//! What stands in for GitHub: a signing key of its own, and the identity
//! tokens it gives a job. `openssl` does the RSA, so no key is committed.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};

use super::Result;

pub struct GitHub {
    /// The private key's file, in the test's temporary folder.
    key: PathBuf,
}

fn openssl(args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new("openssl")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    child.stdin.take().ok_or("no stdin")?.write_all(input)?;
    let out = child.wait_with_output()?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!("openssl {args:?} failed").into())
    }
}

fn base64url(bytes: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

impl GitHub {
    /// A GitHub with a new key.
    pub fn start() -> Result<Self> {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let name = format!("github-{}.pem", MADE.fetch_add(1, Ordering::Relaxed));
        let key = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::write(&key, openssl(&["genrsa", "2048"], b"")?)?;
        Ok(Self { key })
    }

    fn file(&self) -> Result<&str> {
        Ok(self.key.to_str().ok_or("not a UTF-8 path")?)
    }

    /// The keys it publishes.
    pub fn keys(&self) -> Result<String> {
        let args = ["rsa", "-noout", "-modulus", "-in", self.file()?];
        let shown = String::from_utf8(openssl(&args, b"")?)?;
        let hex = shown.trim().strip_prefix("Modulus=").ok_or("no modulus")?;
        let modulus = (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16))
            .collect::<std::result::Result<Vec<u8>, _>>()?;
        let key = json!({ "kid": "test", "kty": "RSA", "alg": "RS256", "use": "sig",
            "n": base64url(modulus), "e": "AQAB" });
        Ok(json!({ "keys": [key] }).to_string())
    }

    /// The token of a job in `workflow` for a push that put `commit` on
    /// `main`.
    pub fn token(&self, commit: &str, workflow: &str) -> Result<String> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let file = "jimhillr/monorepo/.github/workflows";
        let claims = json!({
            "iss": "https://token.actions.githubusercontent.com",
            "aud": "jimhillr-deploy", "iat": now, "exp": now + 300,
            "repository": "jimhillr/monorepo", "ref": "refs/heads/main",
            "event_name": "push", "sha": commit, "run_id": "1",
            "job_workflow_ref": format!("{file}/{workflow}@refs/heads/main"),
        });
        let part = |json: &Value| base64url(json.to_string());
        let header = json!({ "alg": "RS256", "typ": "JWT", "kid": "test" });
        let signed = format!("{}.{}", part(&header), part(&claims));
        let args = ["dgst", "-sha256", "-sign", self.file()?];
        let signature = openssl(&args, signed.as_bytes())?;
        Ok(format!("{signed}.{}", base64url(signature)))
    }

    /// The SHA-256 of `text`, in hex.
    pub fn sha256(text: &str) -> Result<String> {
        let shown = String::from_utf8(openssl(&["dgst", "-sha256", "-r"], text.as_bytes())?)?;
        Ok(shown.split(' ').next().unwrap_or_default().to_owned())
    }
}
