//! The simulator, driven as a person at the Mac would: `simctl` for what a
//! cable does, and the mouse in its window for touches.

use super::door::Door;
use super::page::{Hands, PATIENCE, Page};
use super::screen;
use super::servers::Servers;
use super::{APP, Worked, built};
use core_graphics::event::{CGEvent, CGEventTapLocation, CGEventType, CGMouseButton};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use core_graphics::geometry::CGPoint;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};

/// Between two places of a moving finger.
const STEP: Duration = Duration::from_millis(16);

/// What the app can reach.
pub enum Connected<'a> {
    ToNothing,
    ToTheRealServers,
    /// The address of a stand-in for Auth0, and the rest of the servers.
    To(&'a str, &'a Servers),
}

pub struct Pad {
    /// The simulator's own ID.
    id: String,
    started: SystemTime,
}

impl Pad {
    /// The running simulator, with the app newly installed on it.
    pub fn with_blue_eel() -> Worked<Self> {
        let id = std::env::var("BLUE_EEL_SIMULATOR")
            .map_err(|_| "BLUE_EEL_SIMULATOR, a running simulator's ID, isn't set")?;
        let pad = Self {
            id,
            started: SystemTime::now(),
        };
        std::fs::create_dir_all(pictures())?;
        // Not there on a new simulator.
        let _ = pad.simctl("uninstall", &[APP]);
        pad.simctl("install", &[&built::app("debug").to_string_lossy()])?;
        pad.wait_until("the simulator's window opened", || {
            Ok(window().is_ok_and(|(_, size)| size.0 > 200.0))
        })?;
        Ok(pad)
    }

    fn simctl(&self, does: &str, args: &[&str]) -> Worked<String> {
        built::said(
            Command::new("xcrun")
                .args(["simctl", does, &self.id])
                .args(args),
        )
    }

    pub fn wait_until(&self, what: &str, mut is: impl FnMut() -> Worked<bool>) -> Worked {
        let started = Instant::now();
        while !is()? {
            if started.elapsed() > PATIENCE {
                return Err(format!("never: {what}").into());
            }
            sleep(Duration::from_millis(300));
        }
        Ok(())
    }

    /// Opens Blue Eel and finds its page. A simulator shares the Mac's
    /// connection, so without one the app is sent to a proxy that isn't
    /// there; its page itself may ask no website (`src/native/page.rs`).
    pub fn open(&self, connected: Connected<'_>) -> Worked<Page> {
        // One the Mac says is free.
        let port = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
        let log = log_file();
        let mut launch = Command::new("xcrun");
        launch
            .args(["simctl", "launch", "--terminate-running-process"])
            .arg(format!("--stdout={}", log.display()))
            .arg(format!("--stderr={}", log.display()))
            .args([&self.id, APP])
            .env("SIMCTL_CHILD_BLUE_EEL_DRIVEN_PORT", port.to_string());
        match connected {
            Connected::ToNothing => {
                launch.env("SIMCTL_CHILD_HTTPS_PROXY", "http://127.0.0.1:9");
            }
            Connected::ToTheRealServers => {}
            Connected::To(tenant, servers) => {
                // A simulator reads the Mac's files.
                let file = pictures().join("servers.txt");
                std::fs::write(&file, &servers.api.address)?;
                launch
                    .env("SIMCTL_CHILD_BLUE_EEL_TEST_TENANT", tenant)
                    .env("SIMCTL_CHILD_BLUE_EEL_TEST_SERVERS", file);
            }
        }
        built::said(&mut launch)?;
        Ok(Page::new(Door::at(port)?))
    }

    pub fn close(&self) -> Worked {
        self.simctl("terminate", &[APP])?;
        Ok(())
    }

    /// Turns the iPad, by the name of the Simulator's own menu item.
    pub fn turn(&self, way: &str) -> Worked {
        system_events(&format!(
            "click menu item \"{way}\" of menu 1 of menu bar item \"Device\" of menu bar 1"
        ))?;
        Ok(())
    }

    /// Whether Safari runs. It doesn't on a new simulator until it is needed.
    pub fn browser_is_open(&self) -> Worked<bool> {
        let running = self.simctl("spawn", &["launchctl", "list"])?;
        Ok(running.lines().any(|line| {
            line.contains("UIKitApplication:com.apple.mobilesafari") && !line.starts_with('-')
        }))
    }

    /// The app's own files with this name, where the Mac keeps them.
    pub fn files_named(&self, name: &str) -> Worked<Vec<PathBuf>> {
        let mut files = self.files()?;
        files.retain(|file| file.file_name().is_some_and(|is| is == name));
        Ok(files)
    }

    /// The app's own files with `words` in them.
    pub fn files_with(&self, words: &str) -> Worked<Vec<PathBuf>> {
        let has = |file: &PathBuf| {
            std::fs::read(file).is_ok_and(|data| {
                data.windows(words.len())
                    .any(|part| part == words.as_bytes())
            })
        };
        Ok(self.files()?.into_iter().filter(has).collect())
    }

    fn files(&self) -> Worked<Vec<PathBuf>> {
        let home = self.simctl("get_app_container", &[APP, "data"])?;
        files_in(PathBuf::from(home.trim()))
    }

    /// Where the Mac keeps what people save "On My iPad". Other groups have a
    /// folder of this name too.
    pub fn on_my_ipad(&self) -> Worked<PathBuf> {
        let home = std::env::var("HOME")?;
        let groups = Path::new(&home)
            .join("Library/Developer/CoreSimulator/Devices")
            .join(&self.id)
            .join("data/Containers/Shared/AppGroup");
        for group in std::fs::read_dir(groups)? {
            let group = group?.path();
            let about = group.join(".com.apple.mobile_container_manager.metadata.plist");
            let name = built::said(
                Command::new("plutil")
                    .args(["-extract", "MCMMetadataIdentifier", "raw"])
                    .arg(about),
            );
            if name.is_ok_and(|name| name.trim() == "group.com.apple.FileProvider.LocalStorage") {
                return Ok(group.join("File Provider Storage"));
            }
        }
        Err("the iPad keeps no files yet".into())
    }

    pub fn saved_files(&self) -> Worked<Vec<PathBuf>> {
        files_in(self.on_my_ipad()?)
    }

    /// Touches the first of `names` that iPadOS shows, again and again,
    /// until `done`: a folder may have to be opened before a file is there.
    pub fn press_until(&self, names: &[&str], mut done: impl FnMut() -> Worked<bool>) -> Worked {
        let started = Instant::now();
        let mut pressed = Vec::new();
        while !done()? {
            if started.elapsed() > PATIENCE * 2 {
                return Err(format!(
                    "never could press {names:?}, only {pressed:?}. On the screen:\n{}",
                    screen::everything()
                )
                .into());
            }
            if let Some(next) = screen::find(names)? {
                system_events("set frontmost to true")?;
                self.tap(next.at)?;
                pressed.push(next.name);
            }
            sleep(Duration::from_secs(2));
        }
        Ok(())
    }

    /// Blue Eel's crashes since the test began, as the Mac wrote them down.
    pub fn crashes(&self) -> Worked<String> {
        let home = std::env::var("HOME")?;
        let reports = Path::new(&home).join("Library/Logs/DiagnosticReports");
        let mut crashes = String::new();
        for report in std::fs::read_dir(reports).into_iter().flatten().flatten() {
            let ours = report.file_name().to_string_lossy().starts_with("blue_eel");
            if ours && report.metadata()?.modified()? > self.started {
                let text = std::fs::read_to_string(report.path())?;
                crashes.extend(text.chars().take(6000));
                crashes.push('\n');
            }
        }
        Ok(crashes)
    }

    /// The app's log and the Mac's whole screen, for whoever reads a failed
    /// run.
    pub fn what_happened(&self) -> String {
        let screen = pictures().join("the-mac.png");
        let _ = built::said(Command::new("screencapture").arg("-x").arg(screen));
        let log = std::fs::read_to_string(log_file()).unwrap_or_else(|e| e.to_string());
        let lines: Vec<&str> = log.lines().collect();
        let end = lines.len().saturating_sub(60);
        let window = window().map_or_else(|e| e.to_string(), |at| format!("{at:?}"));
        format!(
            "The simulator's window: {window}\nThe app's log:\n{}",
            lines[end..].join("\n")
        )
    }

    /// Keeps a picture of the screen in `target/ipad`.
    pub fn picture(&self, name: &str) -> Worked {
        let file = pictures().join(format!("{name}.png"));
        self.simctl("io", &["screenshot", &file.to_string_lossy()])?;
        Ok(())
    }
}

/// The mouse in the simulator's window is a finger.
impl Hands for Pad {
    fn tap(&self, at: (f64, f64)) -> Worked {
        self.draw(&[at])
    }

    fn draw(&self, points: &[(f64, f64)]) -> Worked {
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return Ok(());
        };
        mouse(CGEventType::MouseMoved, *first)?;
        sleep(STEP);
        mouse(CGEventType::LeftMouseDown, *first)?;
        sleep(STEP * 4);
        for point in points {
            mouse(CGEventType::LeftMouseDragged, *point)?;
            sleep(STEP);
        }
        mouse(CGEventType::LeftMouseUp, *last)
    }

    /// Two places on the page, far apart, with the window in front.
    fn feels_for_the_page(&self) -> Worked<Vec<(f64, f64)>> {
        system_events("set frontmost to true")?;
        sleep(Duration::from_secs(1));
        let ((left, top), (width, height)) = window()?;
        let at = |x: f64, y: f64| (left + width * x, top + height * y);
        Ok(vec![at(0.3, 0.35), at(0.7, 0.75)])
    }
}

fn mouse(does: CGEventType, (x, y): (f64, f64)) -> Worked {
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
        .map_err(|()| "the Mac gave no mouse")?;
    CGEvent::new_mouse_event(source, does, CGPoint::new(x, y), CGMouseButton::Left)
        .map_err(|()| "the Mac made no mouse event")?
        .post(CGEventTapLocation::HID);
    Ok(())
}

/// Has macOS do something to the Simulator, as an accessibility tool would.
pub fn system_events(does: &str) -> Worked<String> {
    let script = format!(
        "tell application \"System Events\"\ntell process \"Simulator\"\n{does}\nend tell\nend tell"
    );
    built::said(Command::new("osascript").args(["-e", &script]))
}

/// Every file in `folder` and the folders in it.
fn files_in(folder: PathBuf) -> Worked<Vec<PathBuf>> {
    let mut folders = vec![folder];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                folders.push(entry.path());
            } else {
                found.push(entry.path());
            }
        }
    }
    Ok(found)
}

/// Where the simulator's window is, and its size.
fn window() -> Worked<((f64, f64), (f64, f64))> {
    let said = system_events("get {position, size} of window 1")?;
    let numbers: Vec<f64> = said
        .split(',')
        .filter_map(|number| number.trim().parse().ok())
        .collect();
    match numbers.as_slice() {
        [left, top, width, height] => Ok(((*left, *top), (*width, *height))),
        _ => Err(format!("the simulator's window is at {said:?}").into()),
    }
}

/// The names of what macOS has noted on `folder` itself. A simulator's files
/// are the Mac's.
pub fn marks_on(folder: &Path) -> Worked<String> {
    built::said(Command::new("xattr").arg(folder))
}

fn pictures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ipad")
}

fn log_file() -> PathBuf {
    pictures().join("app.log")
}
