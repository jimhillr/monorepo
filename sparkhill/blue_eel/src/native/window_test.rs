//! Opens the real window on a display of its own (Xvfb) and practices a
//! letter, a word and a capital in it with a real mouse (`xdotool`), as a
//! learner on a computer does (sparkhill decision 0009 item 1), then opens
//! its other pages. `strace` watches the whole time, and the test fails if
//! the app or its web view reaches for the network: a learner without an
//! account needs no connection (SPRK-035).
//!
//! The window ends the program it runs in when it closes, so [`practicing_in_the_window_makes_no_network_request`] starts this test
//! program again for [`in_the_window`] alone.

use dioxus::desktop::tao::event_loop::EventLoopBuilder;
use dioxus::desktop::tao::platform::unix::EventLoopBuilderExtUnix;
use dioxus::document::{Document, document};
use dioxus::prelude::*;
use serde::Deserialize;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How long each thing on screen may take to appear.
const PATIENCE: Duration = Duration::from_secs(60);

#[test]
fn practicing_in_the_window_makes_no_network_request() {
    let missing: Vec<&str> = ["xvfb-run", "xdotool", "strace"]
        .into_iter()
        .filter(|tool| Command::new(tool).arg("--help").output().is_err())
        .collect();
    if !missing.is_empty() {
        assert!(std::env::var_os("CI").is_none(), "CI needs {missing:?}");
        eprintln!("native: window not opened here (no {missing:?}); PR CI opens it");
        return;
    }
    // A home of its own, so nothing is kept from or for another run.
    let home = std::env::temp_dir().join(format!("blue-eel-window-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("a home folder");
    let trace = home.join("network.txt");
    let run = Command::new("xvfb-run")
        .args(["-a", "-s", "-screen 0 1024x768x24"])
        // Every process the app starts, the web view's own included.
        .args(["strace", "-f", "-qq", "--seccomp-bpf"])
        .args(["-e", "trace=connect,sendto,sendmsg,sendmmsg", "-o"])
        .arg(&trace)
        .arg(std::env::current_exe().expect("this test program"))
        .args(["--exact", "native::window_test::in_the_window"])
        .args(["--ignored", "--nocapture"])
        .env("HOME", &home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .output()
        .expect("xvfb-run");
    let trace = std::fs::read(&trace).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&home);
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && said.contains(PRACTICED),
        "{said}\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let trace = String::from_utf8_lossy(&trace);
    // Dioxus draws the page over a socket on this device, so a trace
    // without one watched nothing.
    assert!(trace.lines().any(stays_here), "strace saw no socket");
    let requests: Vec<&str> = trace.lines().filter(|call| leaves(call)).collect();
    assert!(
        requests.is_empty(),
        "the app reached for the network:\n{}",
        requests.join("\n")
    );
}

/// Whether `call`, a line of `strace`, is to an internet address.
fn to_an_address(call: &str) -> bool {
    call.contains("sa_family=AF_INET")
}

/// Whether `call` is to this device itself. Port 53 isn't: a computer's own
/// name server passes the question on.
fn stays_here(call: &str) -> bool {
    to_an_address(call)
        && (call.contains("\"127.0.0.1\"") || call.contains("\"::1\""))
        && !call.contains("htons(53)")
}

/// Whether `call` reaches for the network: another device's address, or
/// the system asked to look up a name.
fn leaves(call: &str) -> bool {
    (to_an_address(call) && !stays_here(call)) || call.contains("io.systemd.Resolve")
}

#[test]
fn a_request_or_a_name_lookup_counts_as_the_network() {
    for call in [
        r#"9 connect(5, {sa_family=AF_INET, sin_port=htons(443), sin_addr=inet_addr("192.0.2.1")}, 16) = 0"#,
        r#"9 connect(5, {sa_family=AF_INET6, sin6_port=htons(443), sin6_flowinfo=htonl(0), inet_pton(AF_INET6, "2001:db8::1", &sin6_addr), sin6_scope_id=0}, 28 <unfinished ...>"#,
        r#"9 connect(5, {sa_family=AF_INET, sin_port=htons(53), sin_addr=inet_addr("127.0.0.53")}, 16) = 0"#,
        r#"9 connect(5, {sa_family=AF_INET, sin_port=htons(53), sin_addr=inet_addr("127.0.0.1")}, 16) = 0"#,
        r#"9 connect(5, {sa_family=AF_UNIX, sun_path="/run/systemd/resolve/io.systemd.Resolve"}, 42) = 0"#,
    ] {
        assert!(leaves(call) && !stays_here(call), "{call}");
    }
    for call in [
        r#"9 connect(5, {sa_family=AF_INET, sin_port=htons(40001), sin_addr=inet_addr("127.0.0.1")}, 16) = 0"#,
        r#"9 connect(5, {sa_family=AF_UNIX, sun_path=@"/tmp/.X11-unix/X99"}, 20) = 0"#,
        r#"9 sendmsg(5, {msg_name=NULL, msg_namelen=0}, MSG_NOSIGNAL) = 8"#,
    ] {
        assert!(!leaves(call), "{call}");
    }
}

/// What [`in_the_window`] says once every page has worked.
const PRACTICED: &str = "the window: Great job!";

#[test]
#[ignore = "practicing_in_the_window_makes_no_network_request starts it on its own display"]
fn in_the_window() {
    // The test harness runs each test on a thread of its own.
    let events = EventLoopBuilder::with_user_event()
        .with_any_thread(true)
        .build();
    LaunchBuilder::desktop()
        .with_cfg(super::config().with_event_loop(events))
        .launch(Practiced);
}

/// Blue Eel, with someone practicing in it.
#[component]
fn Practiced() -> Element {
    // Dioxus's own document, before the app puts its own in its place: the
    // test reads the page with it.
    let page = use_hook(|| Page(document()));
    use_future(move || {
        let page = page.clone();
        async move {
            match practice(&page).await {
                Ok(()) => {
                    println!("{PRACTICED}");
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("{e}\nOn screen:\n{}", page.text().await);
                    std::process::exit(1);
                }
            }
        }
    });
    rsx! { crate::App {} }
}

/// Traces a letter, a word and a capital, then opens the other pages.
async fn practice(page: &Page) -> Result<(), String> {
    page.run::<()>(
        "window.refused = []; \
         document.addEventListener('securitypolicyviolation', \
         (e) => window.refused.push(e.violatedDirective + ' ' + e.blockedURI));",
    )
    .await?;
    every_call_is_answered(page).await?;
    page.press("Try a letter").await?;
    page.practice_one().await?;
    for level in ["Word Practice", "Capital Practice"] {
        page.press(level).await?;
        page.wait_for("Click start").await?;
        page.practice_one().await?;
    }
    for (name, words) in [
        ("Practice settings", "Each student's progress"),
        ("Help", "How to practice a letter"),
        ("Privacy", "What is never kept"),
    ] {
        page.press(name).await?;
        page.wait_for(words).await?;
    }
    let styled: String = page
        .run("return getComputedStyle(document.querySelector('.app-header-row')).display;")
        .await?;
    if styled != "flex" {
        return Err(format!(
            "app.css is not on the page: the header is {styled}"
        ));
    }
    let fonts: usize = page
        .run("return (await document.fonts.load('20px \"Blue Eel Letters\"')).length;")
        .await?;
    if fonts == 0 {
        return Err("the letters font did not load".to_owned());
    }
    let refused: Vec<String> = page.run("return window.refused;").await?;
    if !refused.is_empty() {
        return Err(format!("the page's policy refused {refused:?}"));
    }
    Ok(())
}

/// Makes calls the app's way while the page's garbage collector and the
/// app are both busy: none may lose its answer, or a tracing could be
/// judged empty (`KEEP_MS` in `run.js`; without it, about one in ten did).
async fn every_call_is_answered(page: &Page) -> Result<(), String> {
    const GARBAGE: &str = "let a = []; for (let i = 0; i < 30000; i++) a.push({ i });";
    for i in 0..100 {
        let answer = document().eval(crate::device::call("clock.now", ()));
        page.0.eval(GARBAGE.to_owned());
        std::thread::sleep(Duration::from_millis(60));
        let answer = answer.join::<String>().await;
        answer.map_err(|e| format!("call {i} lost its answer: {e:?}"))?;
    }
    Ok(())
}

#[derive(Deserialize)]
struct Point {
    x: f64,
    y: f64,
    #[serde(default, rename = "type")]
    kind: String,
}

#[derive(Clone)]
struct Page(Rc<dyn Document>);

impl Page {
    /// Runs the test's own `js` in the page.
    async fn run<T: serde::de::DeserializeOwned>(&self, js: &str) -> Result<T, String> {
        // Kept from the page's garbage collector, as `run.js` does.
        let js = format!("setTimeout(() => dioxus, 10000); {js}");
        let answer = self.0.eval(js.clone()).await;
        let answer = answer.map_err(|e| format!("{js}: {e:?}"))?;
        serde_json::from_value(answer).map_err(|e| format!("{js}: {e}"))
    }

    async fn text(&self) -> String {
        let text = self.run("return document.body.innerText;").await;
        text.unwrap_or_else(|e| e)
    }

    async fn pause(&self) -> Result<(), String> {
        self.run("await new Promise((r) => setTimeout(r, 50)); return null;")
            .await
    }

    async fn wait_for(&self, words: &str) -> Result<(), String> {
        let started = Instant::now();
        while !self.text().await.contains(words) {
            if started.elapsed() > PATIENCE {
                return Err(format!("never saw {words:?}"));
            }
            self.pause().await?;
        }
        Ok(())
    }

    /// Traces what this level shows first, until it is right.
    async fn practice_one(&self) -> Result<(), String> {
        self.press("Start").await?;
        self.press("I'm Ready to Try").await?;
        self.trace().await?;
        self.press("Done").await?;
        self.wait_for("Great job!").await
    }

    /// Clicks the button or link named `name`, once it is there and ready.
    async fn press(&self, name: &str) -> Result<(), String> {
        let find = format!(
            "const named = [...document.querySelectorAll('main button, main a, .rail a')].find((e) => \
             !e.disabled && (e.getAttribute('aria-label') || e.innerText).trim().split('\\n')[0] === {name:?}); \
             if (!named) return null; \
             named.scrollIntoView({{ block: 'center' }}); \
             const box = named.getBoundingClientRect(); \
             return {{ x: box.x + box.width / 2, y: box.y + box.height / 2 }};"
        );
        let started = Instant::now();
        loop {
            if let Some(at) = self.run::<Option<Point>>(&find).await? {
                return self.mouse(&[at], true).await;
            }
            if started.elapsed() > PATIENCE {
                return Err(format!("never could press {name:?}"));
            }
            self.pause().await?;
        }
    }

    /// Draws each stroke of the letter on show, along its demonstration.
    async fn trace(&self) -> Result<(), String> {
        let path: Vec<Point> = self
            .run(
                "const box = document.querySelector('#eel-canvas').getBoundingClientRect(); \
                 return window.eelCanvas.demonstrationPath().map((p) => \
                 ({ x: box.x + p.x, y: box.y + p.y, type: p.type || '' }));",
            )
            .await?;
        let mut strokes: Vec<Vec<Point>> = Vec::new();
        for point in path {
            match strokes.last_mut() {
                Some(stroke) if point.kind != "start" => stroke.push(point),
                _ => strokes.push(vec![point]),
            }
        }
        for stroke in &strokes {
            self.mouse(stroke, false).await?;
        }
        Ok(())
    }

    /// Moves the mouse to the first of `points`, then with its button down
    /// along the rest. The window is at the display's top left corner.
    async fn mouse(&self, points: &[Point], click: bool) -> Result<(), String> {
        let mut xdotool = Command::new("xdotool");
        for (i, point) in points.iter().enumerate() {
            xdotool.args([
                "mousemove",
                &pixel(point.x),
                &pixel(point.y),
                "sleep",
                "0.02",
            ]);
            if i == 0 {
                xdotool.args(["mousedown", "1"]);
            }
        }
        if click {
            xdotool.args(["sleep", "0.05"]);
        }
        let mut moving = xdotool
            .args(["mouseup", "1"])
            .stdout(Stdio::null())
            .spawn()
            .map_err(|e| format!("xdotool: {e}"))?;
        // The window must go on answering while the mouse moves.
        loop {
            match moving.try_wait().map_err(|e| e.to_string())? {
                Some(ended) if ended.success() => return Ok(()),
                Some(ended) => return Err(format!("xdotool: {ended}")),
                None => self.pause().await?,
            }
        }
    }
}

fn pixel(at: f64) -> String {
    format!("{at:.0}")
}
