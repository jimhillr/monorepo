//! The stand-in sources over HTTP: `/api.tvmaze.com/shows/182` answers what
//! `https://api.tvmaze.com/shows/182` would.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

use super::sources;

/// Answers one request after another, for as long as the listener lives.
pub fn serve(listener: &TcpListener) {
    for stream in listener.incoming().flatten() {
        // A caller that hangs up early is no reason to stop.
        let _ = one(&stream);
    }
}

fn one(mut stream: &TcpStream) -> std::io::Result<()> {
    let mut lines = BufReader::new(stream).lines();
    let request = lines.next().transpose()?.unwrap_or_default();
    // Read to the blank line, or the caller sees a reset.
    while lines
        .next()
        .transpose()?
        .is_some_and(|line| !line.is_empty())
    {}
    let path = request.split(' ').nth(1).unwrap_or("/");
    let url = format!("https://{}", path.trim_start_matches('/'));
    let (status, body) = match sources::answer(&url) {
        Some(body) => ("200 OK", body),
        None => ("404 Not Found", String::new()),
    };
    let length = body.len();
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}"
    )
}
