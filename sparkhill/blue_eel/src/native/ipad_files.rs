//! Saving and choosing files on an iPad. Its web view does neither as Blue
//! Eel needs: it drops a download, and for a photo of a form its menu offers
//! the camera, which closes an app that has no permission to use it. So the
//! page (`run.js`) hands both to the iPad's own screens (`ipad/files.rs`).
//!
//! **Not for long.** What passes through is private, so it is in the folder
//! iPadOS never backs up, its `tmp`, and is deleted a minute later, or as
//! the app next opens.

use super::chosen_files::{forget_soon, keep};
use super::ipad::files::{choose, save};
use super::links::Window;
use dioxus::prelude::*;
use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Hands over each file to save, `[name, base64]`, and gives the page back
/// whether someone saved it.
const SAVES: &str = "window.blueEelOnSave(async (file) => { \
                     dioxus.send(file); return await dioxus.recv(); }); \
                     await new Promise(() => {});";

/// Hands over what a field takes, `[kinds, whether more than one]`, and
/// gives the page back the files someone chose.
const CHOOSES: &str = "window.blueEelOnChoose(async (field) => { \
                       dioxus.send(field); return await dioxus.recv(); }); \
                       await new Promise(() => {});";

/// A chosen file, as `run.js` tells Dioxus of it.
#[derive(Serialize)]
struct Chosen {
    path: PathBuf,
    size: u64,
}

/// Saves and chooses for the page, for as long as the app is open. Called
/// once, at the root.
pub fn use_files() {
    let window = try_use_context::<Window>();
    use_hook(|| {
        // Left by a Blue Eel that iPadOS closed first.
        let _ = fs::remove_dir_all(passing());
    });
    let saves = window.clone();
    use_future(move || {
        let window = saves.clone();
        async move {
            let Some(window) = window else { return };
            let mut asked = window.0.eval(SAVES.to_owned());
            let mut times = 0;
            while let Ok(file) = asked.recv::<(String, String)>().await {
                times += 1;
                let here = passing().join(format!("save-{times}"));
                let saved = match keep(&here, &[file]).as_deref() {
                    Ok([file]) => save(file).await,
                    _ => false,
                };
                forget_soon(here);
                let _ = asked.send(saved);
            }
        }
    });
    use_future(move || {
        let window = window.clone();
        async move {
            let Some(window) = window else { return };
            let mut asked = window.0.eval(CHOOSES.to_owned());
            let mut times = 0;
            while let Ok((kinds, many)) = asked.recv::<(Vec<String>, bool)>().await {
                times += 1;
                let here = passing().join(format!("choose-{times}"));
                let copies = choose(&kinds, many).await;
                let chosen = take(&here, &copies).unwrap_or_default();
                forget_soon(here);
                let _ = asked.send(chosen);
            }
        }
    });
}

fn passing() -> PathBuf {
    std::env::temp_dir().join("blueeel")
}

/// Moves the `copies` iPadOS made into the new folder `here`.
fn take(here: &Path, copies: &[PathBuf]) -> io::Result<Vec<Chosen>> {
    let mut chosen = Vec::new();
    for (i, copy) in copies.iter().enumerate() {
        // A folder each: two chosen files may have the same name.
        let folder = here.join(i.to_string());
        fs::create_dir_all(&folder)?;
        let path = folder.join(copy.file_name().ok_or(io::ErrorKind::InvalidFilename)?);
        fs::rename(copy, &path)?;
        let size = fs::metadata(&path)?.len();
        chosen.push(Chosen { path, size });
    }
    Ok(chosen)
}
