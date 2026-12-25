//! The program's own settings, kept the way the original kept them: one
//! small text file, `AV4.INI`, of `[Section]` headings and `Key=Value`
//! lines. The sections and keys are the original's, so the file reads the
//! same in both programs.
//!
//! The original kept the file beside the program. The port keeps it in the
//! user's own settings folder, because a program folder cannot be written
//! without administrator rights (AVF-112).

use std::path::PathBuf;

/// The settings file's name.
pub const FILE_NAME: &str = "AV4.INI";

/// `[Locations]`: the last database used and the last ten.
pub const LOCATIONS: &str = "Locations";
/// `[Paths]`: the folders the file windows last showed.
pub const PATHS: &str = "Paths";
/// `[AV4_MAIN]`: the main window's two tick boxes.
pub const MAIN: &str = "AV4_MAIN";
/// `[ProgramStatus]`: whether the program was closed properly.
pub const PROGRAM_STATUS: &str = "ProgramStatus";

/// The settings, in the order they were read or first set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    sections: Vec<Section>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Section {
    name: String,
    values: Vec<(String, String)>,
}

impl Settings {
    /// Reads the settings from the file's text. Lines that are not a
    /// heading or a `Key=Value` pair are skipped, as Windows skipped them.
    #[must_use]
    pub fn parse(text: &str) -> Settings {
        let mut settings = Settings::default();
        let mut current: Option<String> = None;
        for line in text.lines() {
            let line = line.trim();
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                current = Some(name.trim().to_owned());
            } else if let (Some(section), Some((key, value))) = (&current, line.split_once('='))
                && !line.starts_with(';')
            {
                settings.set(section, key.trim(), value.trim());
            }
        }
        settings
    }

    /// A value, or `None` when it was never set. Section and key names
    /// ignore upper and lower case, as Windows did.
    #[must_use]
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(section))?
            .values
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, value)| value.as_str())
    }

    /// A value, or `default` when it was never set.
    #[must_use]
    pub fn get_or<'a>(&'a self, section: &str, key: &str, default: &'a str) -> &'a str {
        self.get(section, key).unwrap_or(default)
    }

    /// Sets a value, adding its section or key if it is new.
    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        let index = self
            .sections
            .iter()
            .position(|s| s.name.eq_ignore_ascii_case(section))
            .unwrap_or_else(|| {
                self.sections.push(Section {
                    name: section.to_owned(),
                    values: Vec::new(),
                });
                self.sections.len() - 1
            });
        let values = &mut self.sections[index].values;
        match values.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
            Some(pair) => value.clone_into(&mut pair.1),
            None => values.push((key.to_owned(), value.to_owned())),
        }
    }

    /// The file's text.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        for section in &self.sections {
            text.push_str(&format!("[{}]\r\n", section.name));
            for (key, value) in &section.values {
                text.push_str(&format!("{key}={value}\r\n"));
            }
        }
        text
    }

    /// Whether a tick box of the main window was left ticked (`1`).
    #[must_use]
    pub fn ticked(&self, key: &str) -> bool {
        self.get_or(MAIN, key, "0") == "1"
    }

    /// Remembers whether a tick box of the main window is ticked.
    pub fn set_ticked(&mut self, key: &str, ticked: bool) {
        self.set(MAIN, key, if ticked { "1" } else { "0" });
    }
}

/// Where the settings file lives, given the user's settings folder
/// (`%APPDATA%` on Windows): `SierraSoftLtd\AV4\AV4.INI` inside it. The
/// original used the same two names for its place in the registry.
#[must_use]
pub fn file_in(settings_folder: &std::path::Path) -> PathBuf {
    settings_folder
        .join("SierraSoftLtd")
        .join("AV4")
        .join(FILE_NAME)
}
