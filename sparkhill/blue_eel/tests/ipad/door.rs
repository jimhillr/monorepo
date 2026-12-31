//! Asks Blue Eel's page in the simulator, through the way in that only the
//! app `mise run ipad` builds has (`src/native/driven.rs`).

use super::Worked;
use super::page::{Answers, PATIENCE};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub struct Door(BufReader<TcpStream>);

impl Door {
    /// The page behind `port`, once it is there.
    pub fn at(port: u16) -> Worked<Self> {
        let started = Instant::now();
        loop {
            match TcpStream::connect(("127.0.0.1", port)) {
                Ok(stream) => {
                    stream.set_read_timeout(Some(PATIENCE))?;
                    return Ok(Self(BufReader::new(stream)));
                }
                Err(e) if started.elapsed() > PATIENCE => {
                    return Err(format!("the app never answered: {e}").into());
                }
                Err(_) => sleep(Duration::from_millis(300)),
            }
        }
    }
}

impl Answers for Door {
    fn answer(&mut self, js: &str) -> Worked<Value> {
        // The app can't say what was thrown, so the page does.
        let asked = format!(
            "try {{ return {{ said: (await (async () => {{ {js} }})()) ?? null }}; }} \
             catch (e) {{ return {{ threw: String(e) }}; }}"
        );
        writeln!(self.0.get_mut(), "{}", Value::from(asked))?;
        let mut heard = String::new();
        self.0.read_line(&mut heard)?;
        let heard: Value =
            serde_json::from_str(&heard).map_err(|e| format!("{js}: {e}: {heard:?}"))?;
        match heard["value"].get("said") {
            Some(said) => Ok(said.clone()),
            None => Err(format!("{js}: {heard}").into()),
        }
    }
}
