//! The little HTTP the test needs, over plain sockets on this machine.

use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use super::Result;

/// Sends one request and gives the status and body.
pub fn send(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Result<(u16, String)> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        write!(head, "{name}: {value}\r\n")?;
    }
    stream.write_all(format!("{head}\r\n{body}").as_bytes())?;
    let (head, body) = read(&mut stream, true)?;
    let status = head.split(' ').nth(1).ok_or("no status")?.parse()?;
    Ok((status, body))
}

/// Answers every request with `answer(method, path)`, each in its own
/// thread, until the test ends. Gives the port.
pub fn serve(answer: impl Fn(&str, &str) -> (u16, String) + Send + Sync + 'static) -> Result<u16> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    let answer = Arc::new(answer);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let answer = Arc::clone(&answer);
            std::thread::spawn(move || -> Result<()> {
                let (head, _) = read(&mut stream, false)?;
                let mut line = head.split(' ');
                let method = line.next().unwrap_or_default();
                let (status, body) = answer(method, line.next().unwrap_or_default());
                let length = body.len();
                let head = format!("HTTP/1.1 {status} Done\r\nContent-Length: {length}");
                stream
                    .write_all(format!("{head}\r\nConnection: close\r\n\r\n{body}").as_bytes())?;
                Ok(())
            });
        }
    });
    Ok(port)
}

/// A port nothing listens on.
pub fn free_port() -> Result<u16> {
    Ok(TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port())
}

/// One whole message: its head and its body. An `answer` that doesn't say
/// its length ends with the stream; a request that doesn't has no body.
fn read(stream: &mut TcpStream, answer: bool) -> Result<(String, String)> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf)?;
        raw.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&raw);
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let head_lower = head.to_ascii_lowercase();
            let field = |name: &str| {
                head_lower
                    .lines()
                    .find_map(|l| l.strip_prefix(name))
                    .map(|v| v.trim().to_owned())
            };
            let length = field("content-length:").and_then(|v| v.parse::<usize>().ok());
            let whole = length.map_or(!answer || n == 0, |length| body.len() >= length);
            if whole {
                return Ok((head.to_owned(), body.to_owned()));
            }
        }
        if n == 0 {
            return Err("the connection closed half way".into());
        }
    }
}
