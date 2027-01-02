//! Files someone chooses on Android, such as a signed consent form. Dioxus
//! opens a computer's own window for that and reads the file by its place on
//! the disk; it has neither on a tablet. So there the page opens the
//! tablet's chooser itself, reads what was chosen (`run.js`) and hands it to
//! here, to be kept as a file for Dioxus to read.
//!
//! **Not for long.** A signed form is private: the file is in the folder
//! Android never backs up (`kept_file.rs`), and is deleted a minute later,
//! or as the app next opens.

//! An iPad has screens of its own for it (`ipad_files.rs`).

#![cfg_attr(test, allow(dead_code, reason = "only a tablet needs it"))]

#[cfg(any(target_os = "android", test))]
use super::kept_file::Kept;
#[cfg(any(target_os = "android", test))]
use super::links::Window;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
#[cfg(any(target_os = "android", test))]
use dioxus::prelude::*;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Reading a file takes Blue Eel's pages far less.
const KEPT: Duration = Duration::from_mins(1);

/// Deletes `here` once the page has had time to read what is in it.
pub fn forget_soon(here: PathBuf) {
    // Not the page's own task: a sign-out must not leave it there.
    dioxus::core::spawn_forever(async move {
        tokio::time::sleep(KEPT).await;
        let _ = fs::remove_dir_all(here);
    });
}

/// Hands over the files chosen each time, `[name, base64]` each, and gives
/// the page back where each one now is.
#[cfg(any(target_os = "android", test))]
const LISTEN: &str = "window.blueEelOnChosen(async (files) => { \
                      dioxus.send(files); return await dioxus.recv(); }); \
                      await new Promise(() => {});";

/// Keeps what is chosen, each time, for as long as the app is open. Called
/// once, at the root.
#[cfg(any(target_os = "android", test))]
pub fn use_chosen_files() {
    let window = try_use_context::<Window>();
    use_future(move || {
        let window = window.clone();
        async move {
            let folder = Kept::on_this_device()
                .folder()
                .map(|kept| kept.join("chosen"));
            let (Some(window), Some(folder)) = (window, folder) else {
                return;
            };
            // Left by a Blue Eel that Android closed first.
            let _ = fs::remove_dir_all(&folder);
            let mut chosen = window.0.eval(LISTEN.to_owned());
            let mut times = 0;
            while let Ok(files) = chosen.recv::<Vec<(String, String)>>().await {
                times += 1;
                let here = folder.join(times.to_string());
                let kept = keep(&here, &files).unwrap_or_default();
                let _ = chosen.send(kept);
                forget_soon(here);
            }
        }
    });
}

/// Writes `files` in the new folder `here`, and says where each one is.
pub fn keep(here: &Path, files: &[(String, String)]) -> io::Result<Vec<PathBuf>> {
    files
        .iter()
        .enumerate()
        .map(|(i, (name, data))| {
            // A folder each: two chosen files may have the same name.
            let folder = here.join(i.to_string());
            fs::create_dir_all(&folder)?;
            let file = folder.join(plain(name));
            let data = STANDARD.decode(data).map_err(io::Error::other)?;
            fs::write(&file, data)?;
            Ok(file)
        })
        .collect()
}

/// `name` as only the name of a file, whatever another app called it.
fn plain(name: &str) -> &str {
    let last = name.rsplit(['/', '\\', '\0']).next().unwrap_or_default();
    if matches!(last, "" | "." | "..") || last.len() > 200 {
        "file"
    } else {
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_file_is_kept_whole_and_inside_its_folder() {
        let here = std::env::temp_dir().join(format!("blue-eel-chosen-{}", std::process::id()));
        let signed = ("signed.pdf".to_owned(), STANDARD.encode(b"%PDF-1.7"));
        let sly = ("../../kept.json".to_owned(), String::new());
        let kept = keep(&here, &[signed.clone(), signed, sly]).unwrap();
        assert_eq!(fs::read(&kept[0]).unwrap(), b"%PDF-1.7");
        assert_eq!(kept[1], here.join("1/signed.pdf"));
        assert_eq!(kept[2], here.join("2/kept.json"));
        assert!(keep(&here, &[("a".to_owned(), "not base64!".to_owned())]).is_err());
        fs::remove_dir_all(&here).unwrap();
    }

    #[test]
    fn a_name_is_only_a_name() {
        for (name, kept) in [
            ("form.pdf", "form.pdf"),
            ("a/b\\c.pdf", "c.pdf"),
            ("/", "file"),
            ("..", "file"),
            ("", "file"),
        ] {
            assert_eq!(plain(name), kept, "{name}");
        }
        assert_eq!(plain(&"a".repeat(300)), "file");
    }
}
