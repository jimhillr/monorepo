//! What the native app keeps on the device, in a file of its own
//! (sparkhill decision 0009 item 4), where the website uses `localStorage`.
//! The rules about what is in it are the website's too (`../kept.rs`); this
//! is only the store under them.
//!
//! **Nothing half-written is ever read.** A change writes a whole new file
//! beside the old one, has the disk finish it, and only then puts it in the
//! old one's place. A crash or a flat battery leaves the old file or the
//! new one. The app's windows take turns, and each call reads the file
//! again, so two open at once don't undo each other's saves, as two tabs
//! don't.
//!
//! **It stays on the device** (SPRK-006). Only the person signed in to the
//! computer can read it. On tablets it is also left out of the system's
//! backups: on Android by its folder and `../../android/AndroidManifest.xml`,
//! and on an iPad by a mark on its folder (`ipad.rs`).

use crate::kept::{Keys, Work, before, work_for};
use serde_json::Value;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The app's folder in the system's place for apps' data.
const FOLDER: &str = "blueeel";
const FILE: &str = "kept.json";
/// The new file while it is written.
const NEW_FILE: &str = "kept.new.json";
/// Held by the window whose turn it is. It never has anything in it.
const TURN_FILE: &str = "kept.lock";

/// Where the app keeps things: the folder, or `None` when the system has no
/// place for it, and then nothing is kept, as in a private browser window.
#[derive(Clone, Debug)]
pub struct Kept(Option<PathBuf>);

impl Kept {
    /// The app's own folder. Not Windows' roaming one, which a workplace
    /// copies to its server, and on Android the one it never backs up, which
    /// only `../../android/MainActivity.kt` can ask it for.
    pub fn on_this_device() -> Kept {
        #[cfg(target_os = "android")]
        let data = std::env::var_os("BLUE_EEL_FOLDER").map(PathBuf::from);
        #[cfg(not(target_os = "android"))]
        let data = dirs::data_local_dir();
        Kept(data.map(|data| data.join(FOLDER)))
    }

    /// The folder itself.
    #[cfg(any(target_os = "android", test))]
    pub fn folder(&self) -> Option<&Path> {
        self.0.as_deref()
    }

    /// What the call `name` answers, once it is done; `None` when it isn't
    /// about what is kept, and the window answers it.
    pub fn answer(&self, name: &str, args: &[Value]) -> Option<Value> {
        Some(self.change(work_for(name, args)?, args))
    }

    /// Does what `name`, a call the window answers, needs done here first,
    /// and returns what to add to the window's answer.
    pub fn before(&self, name: &str, args: &[Value]) -> Option<Value> {
        Some(self.change(before(name)?, args))
    }

    /// Runs `work` on what is kept, and keeps what it changed. When the file
    /// can't be read or written nothing changes, and the answer is the one
    /// for a device that keeps nothing.
    fn change(&self, work: Work, args: &[Value]) -> Value {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.unwrap_or_default().as_secs_f64();
        let changed = self.0.as_deref().map(|folder| {
            let _turn = take_turn(folder)?;
            let mut keys = read(folder)?;
            let old = keys.clone();
            let answer = work(&mut keys, now, args);
            if keys != old {
                write(folder, &keys)?;
            }
            io::Result::Ok(answer)
        });
        match changed {
            Some(Ok(answer)) => return answer,
            // The kind of error only: nothing kept is ever logged.
            Some(Err(e)) => eprintln!("Blue Eel can't use its folder: {}", e.kind()),
            None => {}
        }
        work(&mut Keys::new(), now, args)
    }
}

/// Makes the folder, and waits for the app's other windows to finish with
/// it. The turn ends when the file is dropped.
fn take_turn(folder: &Path) -> io::Result<File> {
    let mut make = fs::DirBuilder::new();
    make.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.create(folder)?;
    let turn = ours().truncate(false).open(folder.join(TURN_FILE))?;
    match turn.lock() {
        // A tablet has one window, and Android no such lock.
        Err(e) if e.kind() != io::ErrorKind::Unsupported => Err(e),
        _ => Ok(turn),
    }
}

/// How this app opens a file to write: only this person may read it.
fn ours() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

/// What is kept in `folder`. A file that isn't ours to understand (a
/// damaged disk; we never leave one half-written) counts as empty, so
/// practice starts afresh instead of stopping. One that can't be read just
/// now is an error, so it is never written over.
fn read(folder: &Path) -> io::Result<Keys> {
    match fs::read(folder.join(FILE)) {
        Ok(text) => Ok(serde_json::from_slice(&text).unwrap_or_default()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Keys::new()),
        Err(e) => Err(e),
    }
}

/// Puts a whole new file with `keys` in the old one's place.
fn write(folder: &Path, keys: &Keys) -> io::Result<()> {
    // First, and on the folder: each save is a new file, which a mark on the
    // old one wouldn't cover. Without the mark nothing is kept.
    #[cfg(target_os = "ios")]
    super::ipad::never_back_up(folder)?;
    let new = folder.join(NEW_FILE);
    let mut file = ours().truncate(true).open(&new)?;
    file.write_all(&serde_json::to_vec(keys)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&new, folder.join(FILE))?;
    // The new name is in the folder, so the folder is finished too.
    #[cfg(unix)]
    File::open(folder)?.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests;
