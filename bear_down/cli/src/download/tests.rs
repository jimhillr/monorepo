use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use super::*;

const NO_WAIT: [Duration; 3] = [Duration::ZERO; 3];
const GOOD: &str = "HTTP/1.1 200 OK\r\nLast-Modified: Mon, 14 Dec 2026 01:02:13 GMT\r\nContent-Length: 4\r\nConnection: close\r\n\r\ngame";
const BUSY: &str =
    "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const MISSING: &str = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
/// Says ten bytes and sends four.
const CUT_OFF: &str = "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\ngame";

/// Answers one request with each of `answers`, in order, then stops
/// listening.
fn serve(answers: &'static [&'static str]) -> anyhow::Result<(String, JoinHandle<()>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/games.csv", listener.local_addr()?);
    let server = thread::spawn(move || {
        for answer in answers {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let request = BufReader::new(&stream).lines();
            request
                .map_while(Result::ok)
                .take_while(|line| !line.is_empty())
                .for_each(drop);
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    Ok((url, server))
}

/// The error of a download that should fail, as printed.
fn failure(url: &str) -> String {
    match get_waiting(url, &NO_WAIT) {
        Ok(answer) => panic!("should fail, answered {answer:?}"),
        Err(error) => format!("{error:#}"),
    }
}

#[test]
fn a_moment_of_failure_is_tried_again() -> anyhow::Result<()> {
    let (url, _server) = serve(&[BUSY, CUT_OFF, GOOD])?;
    let answer = get_waiting(&url, &NO_WAIT)?;
    assert_eq!(answer.text, "game");
    assert_eq!(
        answer.last_modified.as_deref(),
        Some("Mon, 14 Dec 2026 01:02:13 GMT")
    );
    Ok(())
}

#[test]
fn it_gives_up_after_the_last_try() -> anyhow::Result<()> {
    let (url, server) = serve(&[BUSY, BUSY, BUSY, BUSY])?;
    let error = failure(&url);
    assert!(
        error.contains("couldn't download") && error.contains("503"),
        "{error}"
    );
    // Ends only once all four answers were asked for.
    assert!(server.join().is_ok());
    Ok(())
}

#[test]
fn a_missing_file_is_not_tried_again() -> anyhow::Result<()> {
    // A second try would find nobody listening and say so instead of 404.
    let (url, _server) = serve(&[MISSING])?;
    let error = failure(&url);
    assert!(error.contains("404"), "{error}");
    Ok(())
}
