//! The stand-in tenant: a JWKS and a sign-in on `127.0.0.1`, and the key
//! that signs for it.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::sign_in::{Answer, SignIns};
use super::{Account, Error, SigningKey};

/// The file in the tenant's folder that names its issuer, so a second
/// process (a Playwright run, the `test-tenant persona` command) signs
/// for the tenant another process serves.
const ISSUER_FILE: &str = "issuer";
/// The file that names the account the sign-in page lets through.
const ACCOUNT_FILE: &str = "account";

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
    /// `http://127.0.0.1:<port>/.well-known/jwks.json`, and a sign-in
    /// beside it, from a thread for as long as the process runs; `port` 0
    /// picks a free one.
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
        let sign_ins = SignIns::new(&issuer, key.clone());
        let account = dir.join(ACCOUNT_FILE);
        std::thread::spawn(move || serve(&listener, jwks, sign_ins, account));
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

    /// Lets the account `name` through the sign-in page from now on; nobody
    /// gets through before that.
    ///
    /// # Errors
    ///
    /// The tenant's folder can't be written.
    pub fn signs_in(&self, name: &str) -> Result<(), Error> {
        Ok(std::fs::write(self.dir.join(ACCOUNT_FILE), name)?)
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

/// Answers the JWKS at its path, the sign-in at its own ones and 404
/// elsewhere. Each connection has a thread: a browser opens some early and
/// may never use them.
fn serve(listener: &TcpListener, jwks: String, sign_ins: SignIns, account: PathBuf) {
    let shared = Arc::new((jwks, Mutex::new(sign_ins), account));
    for mut stream in listener.incoming().flatten() {
        let shared = shared.clone();
        std::thread::spawn(move || {
            let request = read(&mut stream);
            // Anything said to a browser that asked nothing would be its
            // answer to what it asks next.
            if !request.is_empty() {
                let (jwks, sign_ins, account) = &*shared;
                let response = respond(&request, jwks, sign_ins, account);
                let _ = stream.write_all(response.as_bytes());
            }
        });
    }
}

fn respond(request: &str, jwks: &str, sign_ins: &Mutex<SignIns>, account: &Path) -> String {
    let (head, body) = request.split_once("\r\n\r\n").unwrap_or((request, ""));
    let mut line = head.split_whitespace();
    let (method, target) = (line.next().unwrap_or(""), line.next().unwrap_or(""));
    let account = std::fs::read_to_string(account).ok();
    let answer = if target == "/.well-known/jwks.json" {
        Some(Answer::Json("200 OK", jwks.to_owned()))
    } else {
        let mut sign_ins = sign_ins.lock().unwrap_or_else(PoisonError::into_inner);
        sign_ins.answer(method, target, body, account)
    };
    let (status, body, to) = match answer {
        Some(Answer::Json(status, body)) => (status, body, String::new()),
        Some(Answer::Redirect(to)) => ("302 Found", String::new(), format!("Location: {to}\r\n")),
        None => ("404 Not Found", "{}".to_owned(), String::new()),
    };
    format!(
        "HTTP/1.1 {status}\r\n{to}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// One request, whole, or nothing from a connection that asks nothing for
/// a while.
fn read(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        raw.extend_from_slice(buf.get(..n).unwrap_or_default());
        let text = String::from_utf8_lossy(&raw).into_owned();
        let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
            let length = head
                .lines()
                .filter_map(|l| l.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, n)| n.trim().parse::<usize>().ok());
            body.len() >= length.unwrap_or(0)
        });
        if whole || n == 0 {
            return text;
        }
    }
}
