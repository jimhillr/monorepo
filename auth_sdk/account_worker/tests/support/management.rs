//! A stand-in for the few Management API calls the service makes.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, PoisonError};

use super::Result;

/// The key the service is given.
pub const CLIENT_SECRET: &str = "stand-in-secret";

/// It answers until the test ends, and remembers each call on a user.
pub struct Management {
    pub url: String,
    calls: Arc<Mutex<Vec<String>>>,
}

impl Management {
    pub fn start() -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let url = format!("http://127.0.0.1:{}", listener.local_addr()?.port());
        let calls = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&calls);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = answer(stream, &seen);
            }
        });
        Ok(Self { url, calls })
    }

    /// Each call so far, such as `PATCH /api/v2/users/test%7Cada`.
    pub fn calls(&self) -> Vec<String> {
        let calls = self.calls.lock().unwrap_or_else(PoisonError::into_inner);
        calls.clone()
    }
}

fn answer(mut stream: TcpStream, calls: &Mutex<Vec<String>>) -> Result<()> {
    let request = read(&mut stream)?;
    let line = request.lines().next().unwrap_or_default();
    let call = line.trim_end_matches(" HTTP/1.1").to_owned();
    let (status, body) = if call == "POST /oauth/token" {
        if request.contains(CLIENT_SECRET) {
            ("200 OK", r#"{"access_token":"m2m","expires_in":86400}"#)
        } else {
            ("401 Unauthorized", "{}")
        }
    } else if request.to_lowercase().contains("authorization: bearer m2m") {
        let blocks = call.starts_with("PATCH") && request.ends_with(r#"{"blocked":true}"#);
        if blocks || call.starts_with("DELETE") {
            calls
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(call);
        }
        ("200 OK", "{}")
    } else {
        ("401 Unauthorized", "{}")
    };
    let length = body.len();
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close");
    stream.write_all(format!("{head}\r\n\r\n{body}").as_bytes())?;
    Ok(())
}

/// The whole request, head and body.
fn read(stream: &mut TcpStream) -> Result<String> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf)?;
        raw.extend_from_slice(&buf[..n]);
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
            return Ok(text);
        }
    }
}
