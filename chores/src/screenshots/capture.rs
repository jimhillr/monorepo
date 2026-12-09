//! `chores screenshots capture`: screenshot one page of a running app (or
//! a prerendered page) at phone and desktop sizes with headless Chrome,
//! before and after a change. Chrome's own `--screenshot` flag does the
//! work, so there is no browser-driver dependency.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

/// A screen size, in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
}

/// The sizes a capture takes by default: a common phone and a laptop.
pub const VIEWPORTS: [Viewport; 2] = [
    Viewport {
        name: "phone",
        width: 390,
        height: 844,
    },
    Viewport {
        name: "desktop",
        width: 1280,
        height: 800,
    },
];

/// Which side of the change a screenshot shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Before,
    After,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Before => "before",
            State::After => "after",
        }
    }
}

/// The viewports named in `list` (`phone,desktop`).
pub fn viewports(list: &str) -> Result<Vec<Viewport>> {
    list.split(',')
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| {
            VIEWPORTS
                .into_iter()
                .find(|v| v.name == n)
                .with_context(|| format!("unknown viewport {n:?}; use phone or desktop"))
        })
        .collect()
}

/// A page name is a lowercase slug, so file names stay parseable.
pub fn check_page(page: &str) -> Result<()> {
    let ok = !page.is_empty()
        && !page.contains("--")
        && page
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !ok {
        bail!("page name {page:?} must be lowercase letters, digits and single dashes");
    }
    Ok(())
}

/// `<page>--<viewport>--<state>.png`, read back by [`super::publish`].
pub fn file_name(page: &str, viewport: &Viewport, state: State) -> String {
    format!("{page}--{}--{}.png", viewport.name, state.as_str())
}

/// The Chrome to run: `--chrome`, else `$CHROME`, else the first of the
/// usual names on `PATH`.
pub fn find_chrome(given: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = given {
        return Ok(p.to_path_buf());
    }
    if let Ok(p) = std::env::var("CHROME")
        && !p.trim().is_empty()
    {
        return Ok(PathBuf::from(p));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    for name in ["google-chrome", "chromium", "chromium-browser", "chrome"] {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    bail!("no Chrome found; pass --chrome or set CHROME")
}

/// The Chrome arguments for one screenshot. `scale` 2 matches a phone's
/// and a retina laptop's pixels; `wait_ms` is virtual time for scripts
/// (a WebAssembly app) to render first.
pub fn chrome_args(
    url: &str,
    out: &Path,
    viewport: &Viewport,
    scale: u32,
    wait_ms: u32,
) -> Vec<String> {
    vec![
        "--headless=new".into(),
        "--no-sandbox".into(),
        "--disable-gpu".into(),
        "--hide-scrollbars".into(),
        "--no-first-run".into(),
        format!("--force-device-scale-factor={scale}"),
        format!("--window-size={},{}", viewport.width, viewport.height),
        format!("--virtual-time-budget={wait_ms}"),
        format!("--screenshot={}", out.display()),
        url.into(),
    ]
}

/// What one capture run takes.
pub struct Shot<'a> {
    pub chrome: &'a Path,
    pub dir: &'a Path,
    pub page: &'a str,
    pub scale: u32,
    pub wait_ms: u32,
}

/// Screenshot `url` at each viewport into `shot.dir`; returns the files.
pub fn capture(
    shot: &Shot,
    url: &str,
    state: State,
    viewports: &[Viewport],
) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(shot.dir)
        .with_context(|| format!("creating {}", shot.dir.display()))?;
    let mut files = Vec::new();
    for v in viewports {
        let out = shot.dir.join(file_name(shot.page, v, state));
        let _ = std::fs::remove_file(&out);
        let status = Command::new(shot.chrome)
            .args(chrome_args(url, &out, v, shot.scale, shot.wait_ms))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .with_context(|| format!("running {}", shot.chrome.display()))?;
        if !status.success() || !out.is_file() {
            bail!(
                "Chrome took no screenshot of {url} at {} ({status})",
                v.name
            );
        }
        files.push(out);
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewports_and_page_names() {
        assert_eq!(viewports("phone, desktop").unwrap_or_default(), VIEWPORTS);
        assert!(viewports("watch").is_err());
        assert!(check_page("home").is_ok());
        assert!(check_page("recipe-card-2").is_ok());
        for bad in ["", "Home", "a--b", "a/b", "a b"] {
            assert!(check_page(bad).is_err(), "{bad}");
        }
        assert_eq!(
            file_name("home", &VIEWPORTS[0], State::Before),
            "home--phone--before.png"
        );
    }

    #[test]
    fn chrome_takes_a_sized_screenshot() {
        let args = chrome_args(
            "http://localhost:8080/",
            Path::new("/tmp/x.png"),
            &VIEWPORTS[1],
            2,
            5000,
        );
        assert!(args.contains(&"--window-size=1280,800".to_string()));
        assert!(args.contains(&"--force-device-scale-factor=2".to_string()));
        assert!(args.contains(&"--screenshot=/tmp/x.png".to_string()));
        assert_eq!(
            args.last().map(String::as_str),
            Some("http://localhost:8080/")
        );
    }
}
