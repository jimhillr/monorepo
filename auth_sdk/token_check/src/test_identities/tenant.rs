//! The stand-in tenant: a JWKS on `127.0.0.1` and the key that signs for
//! it.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{Account, Error, SigningKey};

/// The file in the tenant's folder that names its issuer, so a second
/// process (a Playwright run, the `test-tenant persona` command) signs
/// for the tenant another process serves.
const ISSUER_FILE: &str = "issuer";

/// A tenant for one test run.
#[derive(Debug)]
pub struct TestTenant {
    dir: PathBuf,
    key: SigningKey,
    issuer: String,
}

/// Seconds since the Unix epoch.
pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl TestTenant {
    /// Makes (or reuses) the key in `dir` and serves its JWKS at
    /// `http://127.0.0.1:<port>/.well-known/jwks.json` from a thread for
    /// as long as the process runs; `port` 0 picks a free one.
    ///
    /// # Errors
    ///
    /// `openssl` failing, or the port or folder can't be used.
    pub fn start(dir: &Path, port: u16) -> Result<Self, Error> {
        let key = SigningKey::in_dir(dir)?;
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        let issuer = format!("http://127.0.0.1:{}/", listener.local_addr()?.port());
        std::fs::write(dir.join(ISSUER_FILE), &issuer)?;
        let jwks = key.jwks();
        std::thread::spawn(move || serve(&listener, &jwks));
        Ok(Self {
            dir: dir.to_owned(),
            key,
            issuer,
        })
    }

    /// The tenant another process started in `dir`, to sign for it.
    ///
    /// # Errors
    ///
    /// No tenant was started in `dir`.
    pub fn open(dir: &Path) -> Result<Self, Error> {
        let issuer = std::fs::read_to_string(dir.join(ISSUER_FILE)).map_err(|_| {
            Error::new(format!(
                "no test tenant in {}: start one with `test-tenant serve --dir` first",
                dir.display()
            ))
        })?;
        Ok(Self {
            dir: dir.to_owned(),
            key: SigningKey::in_dir(dir)?,
            issuer: issuer.trim().to_owned(),
        })
    }

    /// The issuer, with its trailing slash, as the Worker's
    /// `AUTH0_ISSUER` under test.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// Its folder.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Its key.
    #[must_use]
    pub fn key(&self) -> &SigningKey {
        &self.key
    }

    /// A signed access token for `account`, valid from now.
    ///
    /// # Errors
    ///
    /// `openssl` failing.
    pub fn token(&self, account: &Account) -> Result<String, Error> {
        self.key.sign(&account.claims(&self.issuer, now()))
    }
}

/// Answers the JWKS at its path and 404 elsewhere, one connection at a
/// time; the Worker fetches it once per ten minutes.
fn serve(listener: &TcpListener, jwks: &str) {
    for mut stream in listener.incoming().flatten() {
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let line = String::from_utf8_lossy(&buf[..n]);
        let path = line.split_whitespace().nth(1).unwrap_or("");
        let (status, body) = if path == "/.well-known/jwks.json" {
            ("200 OK", jwks)
        } else {
            ("404 Not Found", "{}")
        };
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
    }
}
