//! Asks Blue Eel's page in the emulator, over the web view's debugging
//! connection.

use super::Worked;
use super::page::{Answers, PATIENCE};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread::sleep;
use std::time::{Duration, Instant};
use tungstenite::{Message, WebSocket};

pub struct DevTools {
    socket: WebSocket<TcpStream>,
    asked: u64,
}

impl DevTools {
    /// The page behind `port`, once it is there.
    pub fn at(port: u16) -> Worked<Self> {
        let started = Instant::now();
        loop {
            match Self::found(port) {
                Ok(page) => return Ok(page),
                Err(e) if started.elapsed() > PATIENCE => return Err(e),
                Err(_) => sleep(Duration::from_millis(300)),
            }
        }
    }

    fn found(port: u16) -> Worked<Self> {
        let pages: Vec<Value> = serde_json::from_str(&get(port, "/json")?)?;
        let page = pages
            .iter()
            .find(|page| page["type"] == "page")
            .and_then(|page| page["webSocketDebuggerUrl"].as_str())
            .ok_or_else(|| format!("no page in {pages:?}"))?;
        let path = page
            .find("/devtools/")
            .map(|at| &page[at..])
            .ok_or("no path")?;
        let stream = connect(port)?;
        let (socket, _) = tungstenite::client(format!("ws://127.0.0.1:{port}{path}"), stream)
            .map_err(|e| e.to_string())?;
        Ok(Self { socket, asked: 0 })
    }
}

impl Answers for DevTools {
    fn answer(&mut self, js: &str) -> Worked<Value> {
        self.asked += 1;
        let ask = json!({
            "id": self.asked,
            "method": "Runtime.evaluate",
            "params": {
                "expression": format!("(async () => {{ {js} }})()"),
                "awaitPromise": true,
                "returnByValue": true,
            },
        });
        self.socket.send(Message::text(ask.to_string()))?;
        loop {
            let Message::Text(heard) = self.socket.read()? else {
                continue;
            };
            let heard: Value = serde_json::from_str(heard.as_str())?;
            if heard["id"] != self.asked {
                continue;
            }
            let result = &heard["result"];
            if heard.get("error").is_some() || result.get("exceptionDetails").is_some() {
                return Err(format!("{js}: {heard}").into());
            }
            return Ok(result["result"]["value"].clone());
        }
    }
}

fn connect(port: u16) -> Worked<TcpStream> {
    let stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(PATIENCE))?;
    Ok(stream)
}

/// Asks the web view for `path`.
fn get(port: u16, path: &str) -> Worked<String> {
    let mut stream = connect(port)?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )?;
    // The web view may leave the connection open, so the answer ends where
    // it says it does.
    let mut heard = Vec::new();
    let mut some = [0; 4096];
    loop {
        let got = stream.read(&mut some)?;
        heard.extend_from_slice(&some[..got]);
        let text = String::from_utf8_lossy(&heard);
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, length)| length.trim().parse::<usize>().ok());
            if length.is_some_and(|length| body.len() >= length) || got == 0 {
                return Ok(body.to_owned());
            }
        } else if got == 0 {
            return Err("the web view gave no answer".into());
        }
    }
}
