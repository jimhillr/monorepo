//! Opens the real window on a display of its own (Xvfb) and practices a
//! letter, a word and a capital in it with a real mouse (`xdotool`), as a
//! learner on a computer does (sparkhill decision 0009 item 1), then opens
//! its other pages. `strace` watches the whole time, and the test fails if
//! the app or its web view reaches for the network: a learner without an
//! account needs no connection (SPRK-035). A second window then finds what
//! the first one kept in the app's file (`kept_file.rs`).
//!
//! The window ends the program it runs in when it closes, so [`practicing_in_the_window_makes_no_network_request`] starts this test
//! program again for [`in_the_window`] alone, then for [`opened_again`].

use dioxus::desktop::tao::event_loop::EventLoopBuilder;
use dioxus::desktop::tao::platform::unix::EventLoopBuilderExtUnix;
use dioxus::document::{Document, document};
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::json;
use std::future::Future;
use std::path::Path;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

mod grown_up_check;
mod servers;
mod signed_in;
mod tablet;
mod worker;

/// How long each thing on screen may take to appear.
const PATIENCE: Duration = Duration::from_secs(60);

/// Held while a window is open. Two at once slow each other down, and a
/// letter traced too coarsely is rightly not passed.
static ONE_WINDOW: Mutex<()> = Mutex::new(());

fn one_window() -> MutexGuard<'static, ()> {
    ONE_WINDOW.lock().unwrap_or_else(PoisonError::into_inner)
}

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
    let worked = open(&home, "in_the_window").and_then(|()| open(&home, "opened_again"));
    let _ = std::fs::remove_dir_all(&home);
    worked.unwrap_or_else(|e| panic!("{e}"));
}

/// Opens the window for `test` with everything it keeps in `home`, and
/// says why when it fails or reaches for the network.
fn open(home: &Path, test: &str) -> Result<(), String> {
    let trace = home.join("network.txt");
    let _alone = one_window();
    let run = Command::new("xvfb-run")
        .args(["-a", "-s", "-screen 0 1024x768x24"])
        // Every process the app starts, the web view's own included.
        .args(["strace", "-f", "-qq", "--seccomp-bpf"])
        .args(["-e", "trace=connect,sendto,sendmsg,sendmmsg", "-o"])
        .arg(&trace)
        .arg(std::env::current_exe().expect("this test program"))
        .args(["--exact", &format!("native::window_test::{test}")])
        .args(["--ignored", "--nocapture"])
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .output()
        .expect("xvfb-run");
    let trace = std::fs::read(&trace).unwrap_or_default();
    let said = String::from_utf8_lossy(&run.stdout);
    if !(run.status.success() && said.contains(WORKED)) {
        let error = String::from_utf8_lossy(&run.stderr);
        return Err(format!("{said}\n{error}"));
    }
    let trace = String::from_utf8_lossy(&trace);
    // Dioxus draws the page over a socket on this device, so a trace
    // without one watched nothing.
    if !trace.lines().any(stays_here) {
        return Err("strace saw no socket".to_owned());
    }
    let requests: Vec<&str> = trace.lines().filter(|call| leaves(call)).collect();
    if !requests.is_empty() {
        let requests = requests.join("\n");
        return Err(format!("the app reached for the network:\n{requests}"));
    }
    Ok(())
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

/// What a window says once everything in it has worked.
const WORKED: &str = "the window: everything worked";

#[test]
#[ignore = "practicing_in_the_window_makes_no_network_request starts it on its own display"]
fn in_the_window() {
    launch(Practiced);
}

#[test]
#[ignore = "practicing_in_the_window_makes_no_network_request starts it after in_the_window"]
fn opened_again() {
    launch(OpenedAgain);
}

fn launch(app: fn() -> Element) {
    // The test harness runs each test on a thread of its own.
    let events = EventLoopBuilder::with_user_event()
        .with_any_thread(true)
        .build();
    LaunchBuilder::desktop()
        .with_cfg(super::config().with_event_loop(events))
        .launch(app);
}

/// Blue Eel, with someone practicing in it.
#[component]
fn Practiced() -> Element {
    use_page(|page| async move { practice(&page).await });
    rsx! { crate::App {} }
}

/// Blue Eel, opened by the same person after [`Practiced`] closed.
#[component]
fn OpenedAgain() -> Element {
    use_page(|page| async move { carry_on(&page).await });
    rsx! { crate::App {} }
}

/// Does `work` in the page once it is open, then ends the program.
fn use_page<W: Future<Output = Result<(), String>> + 'static>(work: fn(Page) -> W) {
    // Dioxus's own document, before the app puts its own in its place: the
    // test reads the page with it.
    let page = use_hook(|| Page(document()));
    use_future(move || {
        let page = page.clone();
        async move {
            match work(page.clone()).await {
                Ok(()) => {
                    println!("{WORKED}");
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("{e}\nOn screen:\n{}", page.text().await);
                    std::process::exit(1);
                }
            }
        }
    });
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
    the_websites_store_works(page).await?;
    // The first letter plays at once; a level from the menu waits for Start.
    page.press("Try a letter").await?;
    page.trace_one().await?;
    for level in ["Word Practice", "Capital Practice"] {
        page.press(level).await?;
        page.wait_for("Press Start").await?;
        page.practice_one().await?;
    }
    for (name, words) in [
        ("Practice settings", "Each student's progress"),
        ("Help", "How to practice a letter"),
        ("Privacy", "Never shared"),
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
    let in_the_web_view: usize = page.run("return localStorage.length;").await?;
    if in_the_web_view > 0 {
        return Err("the app kept something in the web view".to_owned());
    }
    Ok(())
}

/// The home page offers to go on from what the last window practiced.
async fn carry_on(page: &Page) -> Result<(), String> {
    page.press("Carry on with capitals").await?;
    page.wait_for("I'm Ready to Try").await
}

/// Runs the cases about the store itself (`../kept/cases.json`) on the
/// website's, `device.js` with this web view's `localStorage`, and leaves it
/// empty. The rest are about the rules, which are one copy in Rust.
async fn the_websites_store_works(page: &Page) -> Result<(), String> {
    let cases = crate::kept::tests::cases();
    for case in cases.iter().filter(|c| c.name().starts_with("store.")) {
        let step = json!([["device", case.name(), case.args()]]);
        let before = json!(case.before());
        let (answer, keys, after): (_, String, _) = page
            .run(&format!(
                "localStorage.clear(); \
                 for (const [k, v] of Object.entries({before})) localStorage.setItem(k, v); \
                 const answer = await window.blueEelRun(dioxus, {step}); \
                 const keys = await window.blueEelRun(dioxus, [['device', 'store.keys', ['local']]]); \
                 const after = {{ ...localStorage }}; \
                 localStorage.clear(); \
                 return [answer, keys, after];"
            ))
            .await?;
        case.check(&answer, &after)?;
        let mut keys: Vec<String> = serde_json::from_str(&keys).map_err(|e| e.to_string())?;
        keys.sort();
        if !keys.iter().eq(after.keys()) {
            return Err(format!("{}: the keys were {keys:?}", case.about));
        }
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
        self.trace_one().await
    }

    /// Traces the letter or word on show, until it is right.
    async fn trace_one(&self) -> Result<(), String> {
        self.press("I'm Ready to Try").await?;
        self.trace().await?;
        self.press("Done").await?;
        self.wait_for("Great job!").await
    }

    /// Clicks the button or link named `name`, once it is there, ready and
    /// still: a page's styles can arrive after it does and move it.
    async fn press(&self, name: &str) -> Result<(), String> {
        let find = format!(
            "if ([...document.querySelectorAll('link[rel=stylesheet]')].some((l) => !l.sheet)) return null; \
             const named = [...document.querySelectorAll('main button, main a, .rail a, .learner-header button, .session-bar button')].find((e) => \
             !e.disabled && (e.getAttribute('aria-label') || e.innerText).trim().split('\\n')[0] === {name:?}); \
             if (!named) return null; \
             named.scrollIntoView({{ block: 'center' }}); \
             const box = named.getBoundingClientRect(); \
             return {{ x: box.x + box.width / 2, y: box.y + box.height / 2 }};"
        );
        let started = Instant::now();
        let mut last = None;
        loop {
            let at = self.run::<Option<Point>>(&find).await?;
            match at {
                Some(at) if last == Some((at.x, at.y)) => return self.click(&at).await,
                at => last = at.map(|at| (at.x, at.y)),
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
        self.run::<()>(
            "window.addEventListener('mousemove', \
             (e) => { window.mouseAt = `${e.clientX} ${e.clientY}`; }, true);",
        )
        .await?;
        for stroke in &strokes {
            self.draw(stroke).await?;
        }
        Ok(())
    }

    /// Draws one stroke with the mouse's button down. Each move waits until
    /// the page has seen the last: a busy computer's web view reports only
    /// where the mouse got to, and so few points are rightly not passed.
    async fn draw(&self, stroke: &[Point]) -> Result<(), String> {
        let mut at = None;
        for point in stroke {
            let next = (pixel(point.x), pixel(point.y));
            // The page hears nothing of a move to where the mouse is.
            if at.as_ref() == Some(&next) {
                continue;
            }
            xdotool(&["mousemove", &next.0, &next.1])?;
            let seen: bool = self
                .run(&format!(
                    "const end = performance.now() + {}; \
                     while (window.mouseAt !== '{} {}') {{ \
                     if (performance.now() > end) return false; \
                     await new Promise((r) => setTimeout(r, 2)); }} \
                     return true;",
                    PATIENCE.as_millis(),
                    next.0,
                    next.1
                ))
                .await?;
            if !seen {
                return Err(format!("the page never saw the mouse at {next:?}"));
            }
            if at.is_none() {
                xdotool(&["mousedown", "1"])?;
            }
            at = Some(next);
        }
        xdotool(&["mouseup", "1"])
    }

    /// Clicks at `point`. The window is at the display's top left corner.
    async fn click(&self, point: &Point) -> Result<(), String> {
        xdotool(&["mousemove", &pixel(point.x), &pixel(point.y)])?;
        self.pause().await?;
        xdotool(&["mousedown", "1"])?;
        // The window must go on answering while the button is down.
        self.pause().await?;
        xdotool(&["mouseup", "1"])
    }
}

/// Moves or presses the display's mouse, which needs nothing of the window.
fn xdotool(does: &[&str]) -> Result<(), String> {
    let ended = Command::new("xdotool")
        .args(does)
        .stdout(Stdio::null())
        .status();
    match ended.map_err(|e| format!("xdotool: {e}"))? {
        ended if ended.success() => Ok(()),
        ended => Err(format!("xdotool: {ended}")),
    }
}

fn pixel(at: f64) -> String {
    format!("{at:.0}")
}
