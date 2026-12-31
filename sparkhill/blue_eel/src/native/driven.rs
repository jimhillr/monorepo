//! A way in for the iPad test (`../../tests/ipad`): it reads Blue Eel's page
//! by having the page answer questions in JavaScript. On Android the web
//! view itself has this; Apple's has it only for Safari's own tools.
//!
//! Only in a build with the `driven` feature, which `mise run ipad` uses for
//! the simulator and no release does (`tests/ipad/built.rs` checks), and
//! only when the test starts the app with [`PORT`] set.

use super::links::Window;
use dioxus::prelude::*;
use serde_json::{Value, json};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::sync::mpsc::{Sender, channel};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

/// The port to answer on, on this device only.
const PORT: &str = "BLUE_EEL_DRIVEN_PORT";

/// Keeps a question's channel until its answer is read, as `run.js` does:
/// the page's garbage collector could take both.
const KEEP: &str = "setTimeout(() => dioxus, 10_000);";

/// JavaScript to run, and where its answer goes.
type Question = (String, Sender<Value>);

/// Answers the test for as long as the app is open. Called once, at the root.
pub fn use_questions() {
    use_future(|| async {
        let port = std::env::var(PORT).ok().and_then(|port| port.parse().ok());
        let (Some(port), Some(window)) = (port, try_consume_context::<Window>()) else {
            return;
        };
        let (ask, mut asked) = unbounded_channel();
        std::thread::spawn(move || listen(port, &ask));
        while let Some((js, answer)) = asked.recv().await {
            let said = match window.0.eval(format!("{KEEP} {js}")).join::<Value>().await {
                Ok(value) => json!({ "value": value }),
                Err(e) => json!({ "error": e.to_string() }),
            };
            // The test may have stopped waiting.
            let _ = answer.send(said);
        }
    });
}

/// Takes questions, one JSON text to a line, and answers each with a line.
fn listen(port: u16, ask: &UnboundedSender<Question>) -> io::Result<()> {
    for stream in TcpListener::bind((Ipv4Addr::LOCALHOST, port))?.incoming() {
        let mut stream = stream?;
        for line in BufReader::new(stream.try_clone()?)
            .lines()
            .map_while(Result::ok)
        {
            let (answer, answered) = channel();
            let Ok(js) = serde_json::from_str(&line) else {
                break;
            };
            if ask.send((js, answer)).is_err() {
                return Ok(());
            }
            let Ok(said) = answered.recv() else { break };
            if writeln!(stream, "{said}").is_err() {
                break;
            }
        }
    }
    Ok(())
}
