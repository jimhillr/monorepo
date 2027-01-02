//! The emulator, driven with `adb` as a person's hands would.

use super::built::{android_home, apk, said};
use super::devtools::DevTools;
use super::page::{Hands, PATIENCE, Page};
use super::servers::Servers;
use super::{APP, Worked};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub struct Tablet {
    adb: PathBuf,
    /// The screen as it is, in Android's pixels.
    size: (u32, u32),
}

impl Tablet {
    /// The running emulator, with the app newly installed on it.
    pub fn with_blue_eel() -> Worked<Self> {
        let mut tablet = Self {
            adb: android_home()?.join("platform-tools/adb"),
            size: (0, 0),
        };
        // Not there on a new emulator, and then this says so and fails.
        let _ = tablet.adb(&["uninstall", APP]);
        // Where another test said its servers are.
        tablet.shell("rm -rf /data/local/tmp/dx")?;
        // Straight to the page, with none of Chrome's questions to a new
        // person first.
        tablet.shell(
            "echo 'chrome --disable-fre --no-first-run --no-default-browser-check \
             --enable-features=ExternalNavigationDebugLogs' \
             >/data/local/tmp/chrome-command-line && \
             am set-debug-app --persistent com.android.chrome",
        )?;
        tablet.adb(&["install", &apk().to_string_lossy()])?;
        tablet.adb(&["logcat", "-c"])?;
        // A slow emulator's own apps would cover ours to say they are slow.
        // Crashes are still logged, and read at the end.
        tablet.shell("settings put global hide_error_dialogs 1")?;
        tablet.shell("settings put system accelerometer_rotation 0")?;
        tablet.shell("settings put system user_rotation 0")?;
        tablet.shell("wm size reset")?;
        let size = tablet.shell("wm size")?;
        let (width, height) = size
            .trim()
            .rsplit(' ')
            .next()
            .and_then(|size| size.split_once('x'))
            .ok_or_else(|| format!("wm size: {size}"))?;
        tablet.size = (width.parse()?, height.parse()?);
        Ok(tablet)
    }

    pub fn adb(&self, args: &[&str]) -> Worked<String> {
        said(Command::new(&self.adb).args(args))
    }

    pub fn shell(&self, command: &str) -> Worked<String> {
        self.adb(&["shell", command])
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

    /// Opens Blue Eel and finds its page, over the connection Android's web
    /// view gives an app that isn't a release.
    pub fn open(&self) -> Worked<Page> {
        self.shell(&format!(
            "am start -W -n {APP}/dev.dioxus.main.MainActivity"
        ))?;
        self.page()
    }

    /// Finds the page of the Blue Eel that is open.
    pub fn page(&self) -> Worked<Page> {
        let mut process = String::new();
        self.wait_until("Blue Eel started", || {
            process = self.process().unwrap_or_default();
            Ok(!process.is_empty())
        })?;
        let port = self.adb(&[
            "forward",
            "tcp:0",
            &format!("localabstract:webview_devtools_remote_{process}"),
        ])?;
        Ok(Page::new(DevTools::at(port.trim().parse()?)?))
    }

    pub fn process(&self) -> Worked<String> {
        let process = self.shell(&format!("pidof {APP}"));
        Ok(process
            .map_err(|e| format!("Blue Eel isn't running: {e}"))?
            .trim()
            .to_owned())
    }

    /// Whether Blue Eel is what the screen shows.
    pub fn on_screen(&self) -> Worked<bool> {
        let activities = self.shell("dumpsys activity activities")?;
        let shown = activities
            .lines()
            .find(|line| line.contains("topResumedActivity="));
        Ok(shown.is_some_and(|line| line.contains(APP)))
    }

    /// Opens the address a browser comes back to Blue Eel by, as any app
    /// or page can.
    pub fn opened_with(&self, back: &str) -> Worked {
        self.shell(&format!(
            "am start -a android.intent.action.VIEW -c android.intent.category.BROWSABLE \
             -d '{APP}://{back}'"
        ))?;
        Ok(())
    }

    /// Waits until the browser has come and gone: it opens twice, to sign in
    /// and to be signed out.
    pub fn back_from_the_browser(&self) -> Worked {
        let mut since = Instant::now();
        self.wait_until("the browser brought them back to Blue Eel", || {
            if !self.on_screen()? {
                since = Instant::now();
            }
            Ok(since.elapsed() > Duration::from_secs(8))
        })
    }

    /// Whether anything logged `words`.
    pub fn said(&self, words: &str) -> Worked<bool> {
        Ok(self.adb(&["logcat", "-d"])?.contains(words))
    }

    /// What Android and Chrome said of moving between Chrome and Blue Eel.
    pub fn moves(&self) -> String {
        const SAY: [&str; 8] = [
            "ActivityTaskManager",
            "ActivityStarter",
            "cr_UrlHandler",
            "ackground activity",
            "BackgroundActivity",
            "cr_CustomTab",
            "the browser stayed",
            "ajm4nd0cm://",
        ];
        let log = self.adb(&["logcat", "-d", "-t", "6000"]);
        let log = log.unwrap_or_else(|e| e.to_string());
        let said = log
            .lines()
            .filter(|line| SAY.iter().any(|tag| line.contains(tag)));
        let said: Vec<&str> = said.collect();
        said[said.len().saturating_sub(60)..].join("\n")
    }

    pub fn back_until_blue_eel(&self) -> Worked {
        self.wait_until("Back came to Blue Eel", || {
            if self.on_screen()? {
                return Ok(true);
            }
            self.back()?;
            sleep(Duration::from_secs(2));
            self.on_screen()
        })
    }

    /// Where on the screen `words` are, whichever app's they are, or the
    /// button with that name.
    fn words(&self, words: &str) -> Option<(f64, f64)> {
        // It fails while something on the screen moves.
        let screen = self.screen().ok()?;
        let named = |name: &str| format!(" {name}=\"{}\"", words.to_lowercase());
        let is = [named("text"), named("content-desc")];
        let node = screen.split("<node").find(|node| {
            let node = node.to_lowercase();
            is.iter().any(|is| node.contains(is)) && !node.contains(" enabled=\"false\"")
        })?;
        // [left,top][right,bottom]
        let bounds = node.split_once(" bounds=\"")?.1.split_once('"')?.0;
        let edges: Vec<f64> = bounds
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|edge| edge.parse().ok())
            .collect();
        let [left, top, right, bottom] = edges[..] else {
            return None;
        };
        Some((f64::midpoint(left, right), f64::midpoint(top, bottom)))
    }

    pub fn wait_for_words(&self, words: &str) -> Worked {
        self.wait_until(&format!("{words:?} on the screen"), || {
            Ok(self.words(words).is_some())
        })
    }

    /// Touches `words` on Android's screen for files until that closes. A
    /// slow emulator can miss a touch while its list still changes.
    pub fn touch_until_blue_eel(&self, words: &str) -> Worked {
        self.wait_for_words(words)?;
        self.wait_until(&format!("{words:?} closed Android's screen"), || {
            if let Some(at) = self.words(words) {
                self.tap(at)?;
                sleep(Duration::from_secs(3));
            }
            self.on_screen()
        })
    }

    /// Picks the file `name` on Android's screen for choosing one, which
    /// opens on the newest files or on the last folder used.
    pub fn choose_from_downloads(&self, name: &str) -> Worked {
        self.wait_until("Android asked for a file", || Ok(!self.on_screen()?))?;
        let started = Instant::now();
        while self.words(name).is_none() {
            if started.elapsed() > PATIENCE {
                return Err(format!("{name} is not in the list").into());
            }
            // A wide screen has the folders beside the list.
            if let Some(at) = self.words("Downloads").or_else(|| self.words("Show roots")) {
                self.tap(at)?;
            }
            sleep(Duration::from_secs(2));
        }
        self.picture("choosing")?;
        self.touch_until_blue_eel(name)
    }

    /// Every word and button on the screen, as Android tells them.
    fn screen(&self) -> Worked<String> {
        self.shell("uiautomator dump /data/local/tmp/screen.xml >/dev/null && cat /data/local/tmp/screen.xml")
    }

    pub fn connected(&self, on: bool) -> Worked {
        let airplane = if on { "disable" } else { "enable" };
        self.shell(&format!("cmd connectivity airplane-mode {airplane}"))?;
        self.wait_until("the connection changed", || {
            let networks = self.shell("dumpsys connectivity")?;
            let none = networks.contains("Active default network: none");
            Ok(none != on)
        })
    }

    /// Turns the tablet on its side, or back.
    pub fn turn(&self, side: bool) -> Worked {
        let turn = u8::from(side);
        self.shell(&format!("settings put system user_rotation {turn}"))?;
        Ok(())
    }

    pub fn half_the_screen(&self, half: bool) -> Worked {
        let (width, height) = self.size;
        self.shell(&if half {
            // The longer side, as split screen does.
            let (width, height) = if width > height {
                (width / 2, height)
            } else {
                (width, height / 2)
            };
            format!("wm size {}x{}", width.min(height), width.max(height))
        } else {
            "wm size reset".to_owned()
        })?;
        Ok(())
    }

    pub fn back(&self) -> Worked {
        self.shell("input keyevent KEYCODE_BACK")?;
        Ok(())
    }

    /// Has the app use `servers` from its next start: told in the file Dioxus
    /// reads as an app that isn't a release starts, with `adb` carrying its
    /// requests here.
    pub fn uses(&self, servers: &Servers) -> Worked {
        const FOLDER: &str = "/data/local/tmp/dx";
        let (tenant, api) = (servers.tenant.issuer(), &servers.api.address);
        for address in [tenant, api] {
            let port = address.trim_end_matches('/').rsplit(':').next();
            let port = format!("tcp:{}", port.ok_or("no port")?);
            self.adb(&["reverse", &port, &port])?;
        }
        self.shell(&format!(
            "mkdir -p {FOLDER} && echo '{api}' >{FOLDER}/servers.txt && \
             echo 'BLUE_EEL_TEST_SERVERS={FOLDER}/servers.txt' >{FOLDER}/.env && \
             echo 'BLUE_EEL_TEST_TENANT={tenant}' >>{FOLDER}/.env && \
             chmod 755 {FOLDER} && chmod 644 {FOLDER}/.env {FOLDER}/servers.txt"
        ))?;
        self.force_stop()
    }

    pub fn force_stop(&self) -> Worked {
        self.shell(&format!("am force-stop {APP}"))?;
        Ok(())
    }

    /// The app's own files with this name, in its own folder.
    pub fn files_named(&self, name: &str) -> Worked<Vec<String>> {
        let found = self.shell(&format!("run-as {APP} find . -name {name}"))?;
        Ok(found.lines().map(|line| line.trim().to_owned()).collect())
    }

    /// What Android understood from the app's manifest.
    pub fn may_be_backed_up(&self) -> Worked<bool> {
        let package = self.shell(&format!("dumpsys package {APP}"))?;
        let flags = package
            .lines()
            .find(|line| line.trim_start().starts_with("flags=["))
            .ok_or("Android doesn't know the app")?;
        Ok(flags.contains("ALLOW_BACKUP"))
    }

    /// Blue Eel's crashes. An emulator's own apps have crashes too.
    pub fn crashes(&self) -> Worked<String> {
        let log = self.adb(&["logcat", "-b", "crash", "-d"])?;
        Ok(if log.contains(APP) {
            log
        } else {
            String::new()
        })
    }

    /// What the app logged, the words on the screen and, when it runs, where
    /// Blue Eel's own code is, for whoever reads a failed run.
    pub fn what_happened(&self) -> String {
        let or_why = |said: Worked<String>| said.unwrap_or_else(|e| e.to_string());
        let mut all = String::new();
        if let Ok(process) = self.process() {
            all += "The app's log:\n";
            // The emulator's graphics say a great deal.
            let log = or_why(self.adb(&["logcat", "-d", "-t", "400", "--pid", &process]));
            let log = log.lines().filter(|line| !line.contains("s_glBind"));
            let log: Vec<&str> = log.collect();
            let end = log.len().saturating_sub(60);
            all += &log[end..].join("\n");
            // Only an emulator lets anyone ask this.
            let _ = self.adb(&["root"]);
            let _ = self.adb(&["wait-for-device"]);
            let threads = or_why(self.shell(&format!("debuggerd -b {process}")));
            all += "\nIts threads:\n";
            for line in threads
                .lines()
                .filter(|line| line.contains("blue_eel::"))
                .take(40)
            {
                all += line;
                all.push('\n');
            }
        } else {
            all += "The app isn't running.\n";
            all += &or_why(self.adb(&["logcat", "-d", "-t", "120", "*:W"]));
        }
        let screen = or_why(self.screen());
        all += "\nOn the screen:\n";
        for words in screen.split("text=\"").skip(1) {
            if let Some(words) = words.split('"').next().filter(|words| !words.is_empty()) {
                all += words;
                all.push('\n');
            }
        }
        all
    }

    /// Keeps a picture of the screen in `target/android-tablet`.
    pub fn picture(&self, name: &str) -> Worked {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/android-tablet");
        std::fs::create_dir_all(&folder)?;
        let screen = Command::new(&self.adb)
            .args(["exec-out", "screencap", "-p"])
            .output()?;
        std::fs::write(folder.join(format!("{name}.png")), screen.stdout)?;
        Ok(())
    }
}

impl Hands for Tablet {
    fn tap(&self, (x, y): (f64, f64)) -> Worked {
        self.shell(&format!("input tap {x:.1} {y:.1}"))?;
        Ok(())
    }

    /// At a child's speed: a slow emulator feels only some of a quick one.
    fn draw(&self, points: &[(f64, f64)]) -> Worked {
        let Some((last_x, last_y)) = points.last() else {
            return Ok(());
        };
        let mut finger: Vec<String> = points
            .iter()
            .enumerate()
            .map(|(i, (x, y))| {
                let does = if i == 0 { "DOWN" } else { "MOVE" };
                format!("input motionevent {does} {x:.1} {y:.1}")
            })
            .collect();
        finger.push(format!("input motionevent UP {last_x:.1} {last_y:.1}"));
        self.shell(&finger.join(" && sleep 0.05 && "))?;
        Ok(())
    }

    /// The clock and the camera are beside or above it.
    fn feels_for_the_page(&self) -> Worked<Vec<(f64, f64)>> {
        Ok(vec![(300.0, 300.0)])
    }
}
