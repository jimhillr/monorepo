//! The driver for release 5.12.8 on Windows: it starts the program and
//! does a plan's click steps on its real windows.
//!
//! **Unproven.** The sandbox this was written in cannot run the demo,
//! so this file has been checked to build for Windows and nothing more.
//! Its first run is on Jim's computer (`issues/parity-windows-hands.md`).
//!
//! What it does today: opens and closes each window, presses buttons,
//! tick boxes and menu entries by caption, answers and writes down
//! message boxes, backs out of file windows, reads every window's
//! words, takes a picture, and hands over the database file at each
//! stage. Data steps answer "could not" until their keys are written
//! (`issues/parity-data-step-keys.md`).

use std::io;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::thread::sleep;
use std::time::Duration;

use serde_json::json;

use crate::choose::{self, plain};
use crate::disk;
use crate::driver::{Driver, MessageBox, Seen, Trouble, Window};
use crate::plan::{Action, Answer, Step};
use crate::screens::{self, Kind, SCREENS};
use crate::win32::{self, BM_CLICK, Handle, VK_MENU, WM_CLOSE, WM_COMMAND};

/// How Windows names a message box or a file window.
const DIALOG: &str = "#32770";
/// The pause between looks for something to happen.
const PAUSE: Duration = Duration::from_millis(250);
/// Looks for the main window at start-up before giving up (a minute).
const START_LOOKS: u32 = 240;
/// Looks for a window to open before giving up (ten seconds).
const OPEN_LOOKS: u32 = 40;
/// The most message boxes answered in one step.
const MOST_BOXES: usize = 20;

/// Release 5.12.8, running.
pub struct Classic {
    program: Child,
    database: PathBuf,
    campaign_word: String,
    main: Option<Handle>,
    screen: Option<Handle>,
}

impl Classic {
    /// Starts the program at `program`. `database` is the database file
    /// it will have open, which must be a new, empty one made for the
    /// run.
    ///
    /// # Errors
    ///
    /// Fails when the program cannot be started.
    #[expect(
        clippy::disallowed_types,
        reason = "starts the program under test, which is what a driver is for"
    )]
    pub fn start(program: &Path, database: &Path) -> io::Result<Self> {
        Ok(Self {
            program: std::process::Command::new(program).spawn()?,
            database: database.to_path_buf(),
            campaign_word: "Campaign".to_owned(),
            main: None,
            screen: None,
        })
    }

    fn windows(&self) -> Vec<Handle> {
        win32::top_windows(self.program.id())
    }

    fn gone(&mut self) -> bool {
        !matches!(self.program.try_wait(), Ok(None))
    }

    /// Answers every message box that is up, and backs out of every
    /// file window, until none is left.
    fn settle(&mut self, answer: Answer) -> Result<Vec<MessageBox>, Trouble> {
        let mut answered = Vec::new();
        let mut quiet = 0;
        while quiet < 2 {
            sleep(PAUSE);
            let boxes: Vec<Handle> = self
                .windows()
                .into_iter()
                .filter(|&window| win32::class(window) == DIALOG)
                .collect();
            if boxes.is_empty() {
                quiet += 1;
                continue;
            }
            quiet = 0;
            for window in boxes {
                if answered.len() >= MOST_BOXES {
                    return Err(Trouble::Stopped("message boxes keep coming".to_owned()));
                }
                answered.push(Self::answer(window, answer));
            }
        }
        Ok(answered)
    }

    fn answer(window: Handle, answer: Answer) -> MessageBox {
        let parts = win32::children(window);
        let class_of = |part: &Handle| win32::class(*part);
        let is_file_window = parts.iter().any(|part| {
            ["ComboBoxEx32", "DirectUIHWND", "SHELLDLL_DefView"].contains(&class_of(part).as_str())
        });
        let buttons: Vec<(Handle, String)> = parts
            .iter()
            .filter(|part| class_of(part) == "Button" && win32::visible(**part))
            .map(|&part| (part, win32::text(part)))
            .collect();
        let captions: Vec<String> = buttons.iter().map(|(_, caption)| caption.clone()).collect();
        let chosen =
            choose::button(&captions, is_file_window, answer).and_then(|at| buttons.get(at));
        let pressed = chosen.map_or_else(
            || {
                win32::post(window, WM_CLOSE, 0);
                "(closed)".to_owned()
            },
            |(button, caption)| {
                win32::post(*button, BM_CLICK, 0);
                caption.clone()
            },
        );
        let text = if is_file_window {
            "(a file window)".to_owned()
        } else {
            parts
                .iter()
                .filter(|part| class_of(part) == "Static")
                .map(|&part| win32::text(part))
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        };
        MessageBox {
            title: win32::text(window),
            text,
            pressed,
        }
    }

    /// Closes any window that is neither the main window nor the one
    /// the plan has open: a print preview a press brought up, say.
    fn tidy(&mut self) {
        for window in self.windows() {
            let ours = Some(window) == self.main || Some(window) == self.screen;
            if !ours && win32::class(window) != DIALOG {
                win32::post(window, WM_CLOSE, 0);
            }
        }
    }

    /// Waits for the main window, answering whatever comes up first
    /// (evaluation mode's notice, say) and writing it into `boxes`.
    fn find_main(&mut self, boxes: &mut Vec<MessageBox>) -> Result<Handle, Trouble> {
        for _ in 0..START_LOOKS {
            if self.gone() {
                return Err(Trouble::Stopped(
                    "the program ended before its main window came up".to_owned(),
                ));
            }
            let windows = self.windows();
            // Visual Basic also keeps a small owner window with the
            // program's name; the real one is the one with controls.
            let found = windows
                .iter()
                .copied()
                .filter(|&window| {
                    win32::class(window) != DIALOG && win32::text(window).starts_with("AV4")
                })
                .max_by_key(|&window| win32::children(window).len())
                .filter(|&window| !win32::children(window).is_empty());
            if let Some(main) = found {
                self.main = Some(main);
                return Ok(main);
            }
            for window in windows
                .into_iter()
                .filter(|&window| win32::class(window) == DIALOG)
            {
                if boxes.len() >= MOST_BOXES {
                    return Err(Trouble::Stopped(
                        "message boxes keep coming at start-up".to_owned(),
                    ));
                }
                boxes.push(Self::answer(window, Answer::Agree));
            }
            sleep(PAUSE);
        }
        let titles: Vec<String> = self.windows().into_iter().map(win32::text).collect();
        Err(Trouble::Stopped(format!(
            "no main window; open windows: {}",
            titles.join(" | ")
        )))
    }

    fn window_for(&self, screen: &str) -> Result<Handle, Trouble> {
        let window = if screen == "Main" {
            self.main
        } else {
            self.screen
        };
        window
            .filter(|&window| win32::alive(window))
            .ok_or_else(|| Trouble::CouldNot(format!("the {screen} window is not open")))
    }

    fn press(&self, screen: &str, caption: &str) -> Result<(), Trouble> {
        let window = self.window_for(screen)?;
        let kind = screens::screen(screen)
            .and_then(|known| {
                known
                    .targets
                    .iter()
                    .find(|target| target.caption == caption)
            })
            .map_or(Kind::Button, |target| target.kind);
        let shown = screens::shown(caption, &self.campaign_word);
        win32::to_front(window);
        match kind {
            Kind::Menu => {
                let entry = win32::menu_entries(window)
                    .into_iter()
                    .find(|entry| choose::is_menu_path(&entry.path, &shown))
                    .ok_or_else(|| Trouble::CouldNot(format!("no menu entry {shown}")))?;
                if entry.grayed {
                    return Err(Trouble::CouldNot(format!("{shown} is grayed out")));
                }
                win32::post(window, WM_COMMAND, entry.id as usize);
            }
            Kind::Tab => {
                // A tab is not a control of its own. One with an
                // underlined letter answers to Alt and that letter.
                let key = choose::alt_key(&shown).ok_or_else(|| {
                    Trouble::CouldNot(format!("the tab {shown} has no letter to press"))
                })?;
                win32::key(VK_MENU, true);
                win32::key(key, true);
                win32::key(key, false);
                win32::key(VK_MENU, false);
            }
            Kind::Button | Kind::Tick | Kind::Choice => {
                let control = win32::children(window)
                    .into_iter()
                    .find(|&part| {
                        win32::visible(part) && plain(&win32::text(part)) == plain(&shown)
                    })
                    .ok_or_else(|| Trouble::CouldNot(format!("nothing captioned {shown}")))?;
                if !win32::enabled(control) {
                    return Err(Trouble::CouldNot(format!("{shown} cannot be used now")));
                }
                win32::post(control, BM_CLICK, 0);
            }
        }
        Ok(())
    }

    fn open(&mut self, screen: &str) -> Result<(), Trouble> {
        let known = screens::screen(screen)
            .ok_or_else(|| Trouble::CouldNot(format!("no window named {screen}")))?;
        let before = self.windows();
        self.press("Main", known.opened_by)?;
        for _ in 0..OPEN_LOOKS {
            sleep(PAUSE);
            let opened = self
                .windows()
                .into_iter()
                .find(|window| !before.contains(window) && win32::class(*window) != DIALOG);
            if let Some(window) = opened {
                self.screen = Some(window);
                return Ok(());
            }
            if self
                .windows()
                .iter()
                .any(|&window| win32::class(window) == DIALOG)
            {
                // A message box came up in place of the window; the
                // step's settle writes it down.
                break;
            }
        }
        Err(Trouble::CouldNot(format!(
            "the {screen} window did not open"
        )))
    }

    fn seen_windows(&self) -> Vec<Window> {
        self.windows()
            .into_iter()
            .map(|window| Window {
                title: win32::text(window),
                texts: win32::children(window)
                    .into_iter()
                    .filter(|&part| win32::visible(part))
                    .map(win32::text)
                    .filter(|text| !text.is_empty())
                    .collect(),
            })
            .collect()
    }

    fn picture(&self) -> Option<Vec<u8>> {
        let front = self.windows().into_iter().next()?;
        let (width, height, colors) = win32::picture(front)?;
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .ok()?
            .write_image_data(&colors)
            .ok()?;
        Some(file)
    }

    /// Writes down every window as it really is: for the main window
    /// and each window it opens, a JSON file of its controls and menu
    /// entries and a picture, in `out`. No data is read or typed.
    ///
    /// # Errors
    ///
    /// Fails when the program is gone or `out` cannot be written.
    pub fn map(&mut self, out: &Path) -> Result<(), Trouble> {
        let disk_trouble = |error: io::Error| Trouble::Stopped(error.to_string());
        self.find_main(&mut Vec::new())?;
        for known in SCREENS {
            if !known.opened_by.is_empty() {
                let opened = self.open(known.name);
                let boxes = self.settle(Answer::Refuse)?;
                if opened.is_err() {
                    let note =
                        json!({ "window": known.name, "did_not_open": true, "boxes": boxes });
                    disk::write(
                        &out.join(format!("{}.json", known.name)),
                        note.to_string().as_bytes(),
                    )
                    .map_err(disk_trouble)?;
                    continue;
                }
            }
            let Ok(window) = self.window_for(known.name) else {
                continue;
            };
            let controls: Vec<_> = win32::children(window)
                .into_iter()
                .map(|part| {
                    json!({
                        "class": win32::class(part),
                        "text": win32::text(part),
                        "place": win32::place(part),
                        "id": win32::id(part),
                        "visible": win32::visible(part),
                        "enabled": win32::enabled(part),
                    })
                })
                .collect();
            let menus: Vec<_> = win32::menu_entries(window)
                .into_iter()
                .map(|entry| json!({ "path": entry.path, "id": entry.id, "grayed": entry.grayed }))
                .collect();
            let page = json!({
                "window": known.name,
                "title": win32::text(window),
                "class": win32::class(window),
                "place": win32::place(window),
                "controls": controls,
                "menus": menus,
            });
            let text = serde_json::to_string_pretty(&page).unwrap_or_default();
            disk::write(&out.join(format!("{}.json", known.name)), text.as_bytes())
                .map_err(disk_trouble)?;
            if let Some(picture) = self.picture() {
                disk::write(&out.join(format!("{}.png", known.name)), &picture)
                    .map_err(disk_trouble)?;
            }
            if !known.opened_by.is_empty() {
                win32::post(window, WM_CLOSE, 0);
                self.screen = None;
                self.settle(Answer::Refuse)?;
            }
        }
        Ok(())
    }
}

impl Driver for Classic {
    fn program(&self) -> String {
        self.main
            .map_or_else(|| "AV4 (not started)".to_owned(), win32::text)
    }

    fn perform(&mut self, step: &Step) -> Result<Seen, Trouble> {
        if self.gone() {
            return Err(Trouble::Stopped("the program has ended".to_owned()));
        }
        let mut seen = Seen::default();
        let mut answer = Answer::Refuse;
        let done = match &step.action {
            Action::Begin { .. } => self.find_main(&mut seen.boxes).map(|_| ()),
            Action::Open { screen } => {
                self.tidy();
                self.open(screen)
            }
            Action::Close { screen } => self.window_for(screen).map(|window| {
                win32::post(window, WM_CLOSE, 0);
                self.screen = None;
            }),
            Action::Press {
                screen,
                caption,
                answer: planned,
            } => {
                self.tidy();
                answer = *planned;
                self.press(screen, caption)
            }
            Action::Look => {
                seen.picture = self.picture();
                Ok(())
            }
            Action::Export { .. } => {
                // The file is copied while the program has it open. The
                // pause lets the last save reach the disk first.
                sleep(Duration::from_secs(1));
                seen.database = Some(self.database.clone());
                Ok(())
            }
            Action::End => self.window_for("Main").map(|window| {
                win32::post(window, WM_CLOSE, 0);
            }),
            _ => Err(Trouble::CouldNot(
                "the keys for this step are not written yet".to_owned(),
            )),
        };
        seen.boxes.extend(self.settle(answer)?);
        seen.windows = self.seen_windows();
        match done {
            Ok(()) => {}
            // What came up in place of the step is kept with it.
            Err(Trouble::CouldNot(why)) => seen.could_not = Some(why),
            Err(stop) => return Err(stop),
        }
        Ok(seen)
    }
}
