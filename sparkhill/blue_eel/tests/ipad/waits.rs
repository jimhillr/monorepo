//! A stand-in for Auth0 whose sign-in page waits for someone, for as long as
//! they like.

use super::Worked;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Waits {
    pub issuer: String,
    shown: Arc<AtomicBool>,
}

impl Waits {
    /// Starts it, until the test ends.
    pub fn start() -> Worked<Self> {
        let here = TcpListener::bind(("127.0.0.1", 0))?;
        let issuer = format!("http://{}/", here.local_addr()?);
        let shown = Arc::new(AtomicBool::new(false));
        let waits = Self {
            issuer: issuer.clone(),
            shown: shown.clone(),
        };
        std::thread::spawn(move || {
            for stream in here.incoming().flatten() {
                // One that goes away is none of the others' business.
                let _ = answer(stream, &issuer, &shown);
            }
        });
        Ok(waits)
    }

    /// Whether anyone has been shown the sign-in page.
    pub fn shown(&self) -> bool {
        self.shown.load(Ordering::Relaxed)
    }
}

fn answer(mut stream: TcpStream, issuer: &str, shown: &AtomicBool) -> std::io::Result<()> {
    let mut asked = String::new();
    let mut lines = BufReader::new(stream.try_clone()?);
    lines.read_line(&mut asked)?;
    let mut header = String::from("-");
    while !header.trim().is_empty() {
        header.clear();
        lines.read_line(&mut header)?;
    }
    let (kind, body) = if asked.contains("/.well-known/openid-configuration") {
        let found = json!({
            "issuer": issuer,
            "authorization_endpoint": format!("{issuer}authorize"),
            "token_endpoint": format!("{issuer}oauth/token"),
            "jwks_uri": format!("{issuer}.well-known/jwks.json"),
            "id_token_signing_alg_values_supported": ["RS256"],
        });
        ("application/json", found.to_string())
    } else if asked.contains("/authorize") {
        shown.store(true, Ordering::Relaxed);
        ("text/html", "<h1>Who is it?</h1>".to_owned())
    } else {
        ("application/json", json!({ "keys": [] }).to_string())
    };
    write!(
        stream,
        "HTTP/1.1 200 OK\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}
