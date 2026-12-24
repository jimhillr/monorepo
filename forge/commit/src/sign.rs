//! The gate's commit signature: one Ed25519 SSH signature in git's own
//! `gpgsig` header (forge decision 0022).
//!
//! GitHub and GitLab each check it against the public key on an account
//! that has confirmed the committer's email, so the same bytes, and the same
//! SHA, verify on both. The format is OpenSSH's `PROTOCOL.sshsig` with
//! git's namespace. Ed25519 is deterministic: the same commit and key
//! always give the same signature, so a retried landing keeps its SHA.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signer as _, SigningKey};
use sha2::{Digest, Sha512};

const MAGIC: &[u8] = b"SSHSIG";
const NAMESPACE: &[u8] = b"git";
const HASH: &[u8] = b"sha512";
const ALGORITHM: &[u8] = b"ssh-ed25519";
/// `ssh-keygen` wraps the armor at 70 characters.
const WRAP: usize = 70;

/// The gate's signing key. It has no `Debug`, so it can't be logged.
pub struct Signer(SigningKey);

/// SSH's length-prefixed string.
fn put(out: &mut Vec<u8>, part: &[u8]) {
    // Every part here is a constant, a key, a hash or a signature.
    let len = u32::try_from(part.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(part);
}

impl Signer {
    /// The key made from 32 random bytes.
    #[must_use]
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        Self(SigningKey::from_bytes(seed))
    }

    /// The key from its secret's text ([`Signer::to_secret`]).
    #[must_use]
    pub fn from_secret(text: &str) -> Option<Self> {
        let seed: [u8; 32] = STANDARD.decode(text.trim()).ok()?.try_into().ok()?;
        Some(Self::from_seed(&seed))
    }

    /// The secret's text: the seed in base64, on one line.
    #[must_use]
    pub fn to_secret(&self) -> String {
        STANDARD.encode(self.0.to_bytes())
    }

    fn public_blob(&self) -> Vec<u8> {
        let mut out = Vec::new();
        put(&mut out, ALGORITHM);
        put(&mut out, self.0.verifying_key().as_bytes());
        out
    }

    /// The public key as a forge's key form takes it: `ssh-ed25519 AAAA...`.
    #[must_use]
    pub fn public_key(&self) -> String {
        format!("ssh-ed25519 {}", STANDARD.encode(self.public_blob()))
    }

    /// The armored signature over `message` in git's namespace.
    #[must_use]
    pub fn signature(&self, message: &[u8]) -> String {
        let mut signed = MAGIC.to_vec();
        put(&mut signed, NAMESPACE);
        put(&mut signed, b"");
        put(&mut signed, HASH);
        put(&mut signed, &Sha512::digest(message));
        let mut raw = Vec::new();
        put(&mut raw, ALGORITHM);
        put(&mut raw, &self.0.sign(&signed).to_bytes());

        let mut blob = MAGIC.to_vec();
        blob.extend_from_slice(&1u32.to_be_bytes());
        put(&mut blob, &self.public_blob());
        put(&mut blob, NAMESPACE);
        put(&mut blob, b"");
        put(&mut blob, HASH);
        put(&mut blob, &raw);

        let text = STANDARD.encode(blob);
        let mut out = String::from("-----BEGIN SSH SIGNATURE-----\n");
        let mut rest = text.as_str();
        while !rest.is_empty() {
            let (line, more) = rest.split_at(rest.len().min(WRAP));
            out.push_str(line);
            out.push('\n');
            rest = more;
        }
        out.push_str("-----END SSH SIGNATURE-----\n");
        out
    }

    /// The commit `body` with its signature, `None` when it has no message.
    #[must_use]
    pub fn sign_commit(&self, body: &[u8]) -> Option<Vec<u8>> {
        crate::with_signature(body, &self.signature(body))
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use alloc::string::ToString;
    use std::process::{Command, Stdio};

    const BODY: &[u8] = b"tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\n\
        author Claude <noreply@anthropic.com> 1798090850 +0000\n\
        committer jimhillr-gate <jimhillr-gate@jimhillr.com> 1798090850 +0000\n\n\
        forge: a change (#1)\n\nApproved-by: Jim\n";

    /// A key for these tests only.
    fn signer() -> Signer {
        Signer::from_seed(&[7; 32])
    }

    #[test]
    fn the_secret_round_trips_and_nothing_else_parses() {
        let s = signer();
        let again = Signer::from_secret(&format!(" {}\n", s.to_secret()));
        assert_eq!(again.map(|a| a.public_key()), Some(s.public_key()));
        for bad in ["", "not base64!", "AAAA"] {
            assert!(Signer::from_secret(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn the_same_commit_always_gets_the_same_bytes() {
        assert_eq!(signer().sign_commit(BODY), signer().sign_commit(BODY));
        assert!(signer().sign_commit(b"no message").is_none());
    }

    #[test]
    fn the_header_sits_before_the_message_and_the_rest_is_unchanged() {
        let signed =
            String::from_utf8(signer().sign_commit(BODY).unwrap_or_default()).unwrap_or_default();
        let (head, message) = signed.split_once("\n\n").unwrap_or_default();
        assert_eq!(message, "forge: a change (#1)\n\nApproved-by: Jim\n");
        assert!(head.contains("+0000\ngpgsig -----BEGIN SSH SIGNATURE-----\n "));
        assert!(head.ends_with("\n -----END SSH SIGNATURE-----"));
    }

    /// Git itself, with `ssh-keygen`, accepts the commit and rejects a
    /// changed one. Skipped where either isn't installed.
    #[test]
    fn git_verifies_the_commit() {
        let have = |c: &str| {
            Command::new(c)
                .arg("--version")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok()
        };
        if !have("git") || !have("ssh-keygen") {
            return;
        }
        let dir = std::env::temp_dir().join(format!("forge-sign-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let allowed = dir.join("allowed");
        let line = format!("jimhillr-gate@jimhillr.com {}\n", signer().public_key());
        std::fs::write(&allowed, line).unwrap_or_else(|e| panic!("{e}"));
        let git = |args: &[&str]| {
            Command::new("git")
                .current_dir(&dir)
                .args(args)
                .output()
                .unwrap_or_else(|e| panic!("{e}"))
        };
        assert!(git(&["init", "-q"]).status.success());
        let signed = signer().sign_commit(BODY).unwrap_or_default();
        let mut changed = signed.clone();
        if let Some(b) = changed.iter_mut().rev().nth(1) {
            *b = b'x';
        }
        for (name, body, good) in [("good", signed, true), ("changed", changed, false)] {
            std::fs::write(dir.join(name), body).unwrap_or_else(|e| panic!("{e}"));
            let out = git(&["hash-object", "-t", "commit", "-w", "--literally", name]);
            let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let file = format!("gpg.ssh.allowedSignersFile={}", allowed.display());
            let check = git(&[
                "-c",
                &file,
                "-c",
                "gpg.ssh.program=ssh-keygen",
                "verify-commit",
                &sha,
            ]);
            assert_eq!(
                check.status.success(),
                good,
                "{name}: {}",
                String::from_utf8_lossy(&check.stderr)
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
