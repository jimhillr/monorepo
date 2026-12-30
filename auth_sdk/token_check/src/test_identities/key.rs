//! The stand-in tenant's RS256 key. `openssl` makes it and signs with it,
//! as the Workers' end-to-end tests already did, so no RSA crate (and
//! none of RUSTSEC-2023-0071) comes in even for tests. RS256 is
//! classical-only because Auth0 offers nothing else; this key only ever
//! lives in a test's temporary folder.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};

use super::{Error, MARKER};

/// The key file's name in the tenant's folder.
const KEY_FILE: &str = "tenant.pem";

/// An RS256 key in a folder, and its public JWK.
#[derive(Debug, Clone)]
pub struct SigningKey {
    pem: PathBuf,
    jwk: Value,
}

fn openssl(args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>, Error> {
    let mut child = Command::new("openssl")
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::new(format!("the test signer needs openssl on the PATH: {e}")))?;
    if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin.write_all(bytes)?;
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err(Error::new(format!(
            "openssl {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

/// The SHA-256 of `bytes`.
pub(super) fn sha256(bytes: &[u8]) -> Result<Vec<u8>, Error> {
    openssl(&["dgst", "-sha256", "-binary"], Some(bytes))
}

impl SigningKey {
    /// The key in `dir`, made there first if it isn't yet, so every test
    /// process sharing the folder signs with the same key.
    ///
    /// # Errors
    ///
    /// `openssl` missing or failing, or the folder can't be written.
    pub fn in_dir(dir: &Path) -> Result<Self, Error> {
        std::fs::create_dir_all(dir)?;
        let pem = dir.join(KEY_FILE);
        if !pem.exists() {
            // Made beside it and renamed, so a second process never reads
            // half a key.
            let partial = dir.join(format!("{KEY_FILE}.{}", std::process::id()));
            let path = partial.to_string_lossy().into_owned();
            openssl(&["genrsa", "-out", &path, "2048"], None)?;
            std::fs::rename(&partial, &pem)?;
        }
        let path = pem.to_string_lossy().into_owned();
        let modulus = String::from_utf8_lossy(&openssl(
            &["rsa", "-in", &path, "-noout", "-modulus"],
            None,
        )?)
        .into_owned();
        let hex = modulus.trim().trim_start_matches("Modulus=");
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("zz"), 16))
            .collect::<Result<Vec<u8>, _>>()
            .map_err(|_| Error::new(format!("openssl printed a modulus that isn't hex: {hex}")))?;
        let jwk = json!({
            "kid": MARKER, "kty": "RSA", "alg": "RS256", "use": "sig",
            "n": URL_SAFE_NO_PAD.encode(bytes), "e": "AQAB",
        });
        Ok(Self { pem, jwk })
    }

    /// The key ID: [`MARKER`].
    #[must_use]
    pub fn kid(&self) -> &str {
        MARKER
    }

    /// The JWKS document the tenant publishes.
    #[must_use]
    pub fn jwks(&self) -> String {
        json!({ "keys": [self.jwk] }).to_string()
    }

    /// A compact JWT with `claims`, signed RS256.
    ///
    /// # Errors
    ///
    /// `openssl` failing.
    pub fn sign(&self, claims: &Value) -> Result<String, Error> {
        let header = json!({"alg": "RS256", "typ": "JWT", "kid": MARKER});
        let input = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(header.to_string()),
            URL_SAFE_NO_PAD.encode(claims.to_string())
        );
        let path = self.pem.to_string_lossy().into_owned();
        let signature = openssl(&["dgst", "-sha256", "-sign", &path], Some(input.as_bytes()))?;
        Ok(format!("{input}.{}", URL_SAFE_NO_PAD.encode(signature)))
    }

    /// Whether `token` is signed by this key, checked with `openssl`, for
    /// the signer's own tests.
    ///
    /// # Errors
    ///
    /// `openssl` failing to run.
    pub fn verifies(&self, token: &str) -> Result<bool, Error> {
        let Some((input, signature)) = token.rsplit_once('.') else {
            return Ok(false);
        };
        let Ok(signature) = URL_SAFE_NO_PAD.decode(signature) else {
            return Ok(false);
        };
        let dir = self.pem.parent().unwrap_or(Path::new("."));
        let n = std::process::id();
        let public = dir.join(format!("public.{n}.pem"));
        let sig = dir.join(format!("sig.{n}.bin"));
        let path = self.pem.to_string_lossy().into_owned();
        let public_path = public.to_string_lossy().into_owned();
        let sig_path = sig.to_string_lossy().into_owned();
        openssl(
            &["rsa", "-in", &path, "-pubout", "-out", &public_path],
            None,
        )?;
        std::fs::write(&sig, signature)?;
        let ok = openssl(
            &[
                "dgst",
                "-sha256",
                "-verify",
                &public_path,
                "-signature",
                &sig_path,
            ],
            Some(input.as_bytes()),
        )
        .is_ok();
        let _ = std::fs::remove_file(public);
        let _ = std::fs::remove_file(sig);
        Ok(ok)
    }
}
