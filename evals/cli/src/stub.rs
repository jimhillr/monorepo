//! `evals stub`: a stand-in upstream for a load run (PERF-107). It listens
//! on this machine's loopback address only and answers every request `200`
//! with one JSON file, so a Worker under load never asks the real service.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

/// The largest request body read; anything longer is cut off.
const MAX_BODY: u64 = 1024 * 1024;
/// A caller that stalls is dropped after this long.
const TIMEOUT: Duration = Duration::from_secs(10);

/// Listens on `port` of 127.0.0.1 (0 picks a free one).
pub fn listen(port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port))
}

/// Answers every request with `json`, until the process ends.
pub fn serve(listener: &TcpListener, json: &str) {
    for stream in listener.incoming().flatten() {
        // A caller that hung up is its own problem, not the stub's.
        let _ = answer(&stream, json);
    }
}

fn answer(mut stream: &TcpStream, json: &str) -> std::io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    let mut reader = BufReader::new(stream);
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    // Read the body before answering, or the caller sees a reset.
    std::io::copy(&mut reader.take(length.min(MAX_BODY)), &mut std::io::sink())?;
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
        json.len()
    )
}

#[cfg(test)]
pub mod tests {
    use std::thread::JoinHandle;

    use super::*;

    /// A stub answering `json` on a free port, and its URL.
    pub fn serving(json: &'static str) -> Result<(String, JoinHandle<()>), String> {
        let listener = listen(0).map_err(|e| e.to_string())?;
        let at = listener.local_addr().map_err(|e| e.to_string())?;
        assert!(at.ip().is_loopback());
        let thread = std::thread::spawn(move || serve(&listener, json));
        Ok((format!("http://{at}"), thread))
    }

    #[test]
    fn answers_every_request_with_the_file() -> Result<(), String> {
        let (url, _stub) = serving(r#"{"success":true}"#)?;
        for _ in 0..3 {
            let mut answer = ureq::post(&url)
                .send(r#"{"secret":"s","response":"t"}"#)
                .map_err(|e| e.to_string())?;
            assert_eq!(answer.status().as_u16(), 200);
            assert_eq!(
                answer.body_mut().read_to_string().ok().as_deref(),
                Some(r#"{"success":true}"#)
            );
        }
        Ok(())
    }
}
