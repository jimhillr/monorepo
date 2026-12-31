//! Blue Eel's page in the emulator, read over the web view's debugging
//! connection. Buttons and tracing are touched on the screen, not here.

use super::Worked;
use super::tablet::{PATIENCE, Tablet};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread::sleep;
use std::time::{Duration, Instant};
use tungstenite::{Message, WebSocket};

const CHECK: &str = ".grown-up-check";

#[derive(Deserialize)]
struct Point {
    x: f64,
    y: f64,
    #[serde(default, rename = "type")]
    kind: String,
}

pub struct Page {
    socket: WebSocket<TcpStream>,
    asked: u64,
    place: Option<Place>,
}

/// How far the page is from the screen's corner, and how many of the screen's
/// pixels one of its own is.
#[derive(Clone, Copy)]
struct Place {
    left: f64,
    top: f64,
    scale: f64,
}

impl Place {
    fn of(self, at: &Point) -> (f64, f64) {
        (self.left + at.x * self.scale, self.top + at.y * self.scale)
    }
}

impl Page {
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
        Ok(Self {
            socket,
            asked: 0,
            place: None,
        })
    }

    /// Runs `js` in the page and reads what it returns.
    pub fn run<T: serde::de::DeserializeOwned>(&mut self, js: &str) -> Worked<T> {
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
            return Ok(serde_json::from_value(result["result"]["value"].clone())
                .map_err(|e| format!("{js}: {e}: {heard}"))?);
        }
    }

    pub fn until(&mut self, js: &str) -> Worked {
        let started = Instant::now();
        loop {
            match self.run::<bool>(js) {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                // The page was still opening.
                Err(e) if e.to_string().contains("navigated") => {}
                Err(e) => return Err(e),
            }
            if started.elapsed() > PATIENCE {
                let shown: String = self.run("return document.body.innerText;")?;
                return Err(format!("never: {js}\nOn screen:\n{shown}").into());
            }
            sleep(Duration::from_millis(100));
        }
    }

    pub fn wait_for(&mut self, words: &str) -> Worked {
        self.until(&format!(
            "return (document.body?.innerText ?? '').includes({words:?});"
        ))
    }

    /// Where the page is, from one touch it never acts on. The clock and the
    /// camera are beside or above it.
    fn place(&mut self, tablet: &Tablet) -> Worked<Place> {
        const AT: f64 = 300.0;
        if let Some(place) = self.place {
            return Ok(place);
        }
        self.run::<()>(
            "window.touched = null; \
             const kinds = ['pointerdown', 'pointerup', 'touchstart', 'touchend', 'mousedown', 'mouseup', 'click']; \
             const stop = (e) => { e.preventDefault(); e.stopImmediatePropagation(); \
               if (e.type === 'pointerdown') window.touched = { x: e.clientX, y: e.clientY, type: e.pointerType }; }; \
             for (const kind of kinds) window.addEventListener(kind, stop, { capture: true, passive: false }); \
             window.stopStopping = () => { for (const kind of kinds) window.removeEventListener(kind, stop, { capture: true }); }; \
             return null;",
        )?;
        tablet.tap((AT, AT))?;
        self.until("return window.touched !== null;")?;
        // A touch's click can come well after it on a slow emulator.
        sleep(Duration::from_secs(2));
        let touched: Point = self.run("window.stopStopping(); return window.touched;")?;
        if touched.kind != "touch" {
            return Err(format!("the page felt a {}, not a touch", touched.kind).into());
        }
        let scale: f64 = self.run("return devicePixelRatio;")?;
        let place = Place {
            left: AT - touched.x * scale,
            top: AT - touched.y * scale,
            scale,
        };
        self.place = Some(place);
        Ok(place)
    }

    /// Touches the button or link named `name`, once it is there, ready and
    /// still. A page can still move under a finger on a slow emulator, so,
    /// as a person would, it touches again when the button felt nothing.
    pub fn press(&mut self, tablet: &Tablet, name: &str) -> Worked {
        const FELT: Duration = Duration::from_secs(8);
        let place = self.place(tablet)?;
        let find = format!(
            "if ([...document.querySelectorAll('link[rel=stylesheet]')].some((l) => !l.sheet)) return null; \
             const named = [...document.querySelectorAll('main button, main a')].find((e) => \
             !e.disabled && (e.getAttribute('aria-label') || e.innerText).trim().split('\\n')[0] === {name:?}); \
             if (!named) return null; \
             named.scrollIntoView({{ block: 'center' }}); \
             if (window.watched !== named) {{ window.watched = named; window.felt = false; \
               named.addEventListener('click', () => {{ window.felt = true; window.watched = null; }}, {{ capture: true, once: true }}); }} \
             const box = named.getBoundingClientRect(); \
             return {{ x: box.x + box.width / 2, y: box.y + box.height / 2 }};"
        );
        let started = Instant::now();
        let mut last = None;
        while started.elapsed() < PATIENCE {
            match self.run::<Option<Point>>(&find)? {
                Some(at) if last == Some((at.x, at.y)) => {
                    tablet.tap(place.of(&at))?;
                    let touched = Instant::now();
                    while touched.elapsed() < FELT {
                        if self.run("return window.felt === true;")? {
                            return Ok(());
                        }
                        sleep(Duration::from_millis(100));
                    }
                    eprintln!("{name:?} felt no touch at {:?}", place.of(&at));
                    last = None;
                }
                at => last = at.map(|at| (at.x, at.y)),
            }
            sleep(Duration::from_millis(200));
        }
        let shown: String = self.run("return document.body.innerText;")?;
        Err(format!("never could press {name:?}\nOn screen:\n{shown}").into())
    }

    /// Draws each stroke of the letter on show, along its demonstration.
    pub fn trace(&mut self, tablet: &Tablet) -> Worked {
        let place = self.place(tablet)?;
        let path: Vec<Point> = self.run(
            "const box = document.querySelector('#eel-canvas').getBoundingClientRect(); \
             return window.eelCanvas.demonstrationPath().map((p) => \
             ({ x: box.x + p.x, y: box.y + p.y, type: p.type || '' }));",
        )?;
        let mut strokes: Vec<Vec<(f64, f64)>> = Vec::new();
        for point in &path {
            match strokes.last_mut() {
                Some(stroke) if point.kind != "start" => stroke.push(place.of(point)),
                _ => strokes.push(vec![place.of(point)]),
            }
        }
        if strokes.is_empty() {
            return Err("there is no letter to trace".into());
        }
        strokes.iter().try_for_each(|stroke| tablet.draw(stroke))
    }

    /// Follows a link to `address`, written as Blue Eel's pages write them.
    pub fn link(&mut self, address: &str) -> Worked {
        self.run(&format!(
            "const link = document.createElement('a'); link.href = {address:?}; \
             document.body.append(link); link.click(); link.remove(); return null;"
        ))
    }

    /// Opens Blue Eel's page at `path`, and waits for it.
    pub fn go(&mut self, path: &str) -> Worked {
        const HEADING: &str = "return document.querySelector('main h1')?.innerText ?? '';";
        let before: String = self.run(HEADING)?;
        self.link(path)?;
        self.until(&format!("return {before:?} !== (() => {{ {HEADING} }})();"))
    }

    /// Types `text` into the field `selector` finds.
    pub fn write(&mut self, selector: &str, text: &str) -> Worked {
        self.until(&format!(
            "const field = document.querySelector({selector:?}); if (!field) return false; \
             field.value = {text:?}; \
             field.dispatchEvent(new Event('input', {{ bubbles: true }})); return true;"
        ))
    }

    /// Waits for the grown-up check and reads its two numbers.
    pub fn asked(&mut self) -> Worked<(u32, u32)> {
        self.until("return document.activeElement?.name === 'grown-up-check';")?;
        let question: String = self.run(&format!(
            "return document.querySelector('{CHECK} [role=status]').innerText;"
        ))?;
        let mut numbers = question
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|number| number.parse().ok());
        match (numbers.next(), numbers.next()) {
            (Some(a), Some(b)) => Ok((a, b)),
            _ => Err(format!("the check asked {question:?}").into()),
        }
    }

    pub fn check_closed(&mut self) -> Worked {
        self.until(&format!("return !document.querySelector('{CHECK}');"))
    }

    /// A grown-up answers it.
    pub fn answers(&mut self) -> Worked {
        let (a, b) = self.asked()?;
        self.write("[name=grown-up-check]", &(a * b).to_string())?;
        self.run::<()>(&format!(
            "document.querySelector('{CHECK} [type=submit]').click(); return null;"
        ))?;
        self.check_closed()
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
