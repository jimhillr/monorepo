//! What is in the app `mise run android` built, read back out of it.

use super::{APP, Worked};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where dx puts its Android project for a `debug` or a `release` build.
fn project(build: &str) -> PathBuf {
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/dx/blue_eel");
    built.join(build).join("android/app/app")
}

pub fn apk() -> PathBuf {
    project("debug").join("build/outputs/apk/debug/app-debug.apk")
}

pub fn android_home() -> Worked<PathBuf> {
    let home =
        std::env::var_os("ANDROID_HOME").ok_or("ANDROID_HOME, the Android SDK, isn't set")?;
    Ok(home.into())
}

pub fn said(command: &mut Command) -> Worked<String> {
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(said)
    } else {
        let error = String::from_utf8_lossy(&out.stderr);
        Err(format!("{command:?}: {}\n{said}{error}", out.status).into())
    }
}

/// The newest `aapt2`, which reads a built app.
fn aapt2() -> Worked<PathBuf> {
    let versions = std::fs::read_dir(android_home()?.join("build-tools"))?;
    let mut found: Vec<PathBuf> = versions
        .flatten()
        .map(|version| version.path().join("aapt2"))
        .filter(|tool| tool.exists())
        .collect();
    found.sort();
    found.pop().ok_or_else(|| "no aapt2 in the SDK".into())
}

/// The permissions, the version of Android and the backup rules, after
/// Android's tools have mixed in what the libraries ask for.
pub fn manifest() -> Worked {
    let read = |what: &[&str]| said(Command::new(aapt2()?).arg("dump").args(what).arg(apk()));
    let summary = read(&["badging"])?;
    let asks: Vec<&str> = summary
        .lines()
        .filter_map(|line| line.strip_prefix("uses-permission: name='"))
        .filter_map(|line| line.split('\'').next())
        // The app's own, which its library makes so that no other app can
        // send it a message. It gives the app nothing.
        .filter(|name| *name != format!("{APP}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"))
        .collect();
    if asks != ["android.permission.INTERNET"] {
        return Err(format!("the app asks for {asks:?}").into());
    }
    if !summary.contains("targetSdkVersion:'36'") {
        return Err(format!("Google Play asks for Android 16 (36):\n{summary}").into());
    }
    let manifest = read(&["xmltree", "--file", "AndroidManifest.xml"])?;
    let attribute = |name: &str| {
        manifest
            .lines()
            .find(|line| line.contains(&format!(":{name}(")))
            .and_then(|line| line.split_once('='))
            .map(|(_, value)| value.trim().to_owned())
    };
    if attribute("allowBackup").as_deref() != Some("false") {
        return Err(format!("backups aren't off:\n{manifest}").into());
    }
    if !attribute("dataExtractionRules").is_some_and(|rules| rules.starts_with('@')) {
        return Err(format!("no rules against copies to other devices:\n{manifest}").into());
    }
    // The browser's way back from a sign-in, and no other address.
    let opens = |kind: &str| manifest.matches(&format!(":{kind}(")).count();
    if attribute("scheme").is_none_or(|scheme| !scheme.contains(APP))
        || (opens("scheme"), opens("host")) != (1, 2)
    {
        return Err(format!("other addresses open the app:\n{manifest}").into());
    }
    let rules = read(&["xmltree", "--file", "res/xml/keep_on_this_device.xml"])?;
    for place in ["cloud-backup", "device-transfer"] {
        if !rules.contains(place) {
            return Err(format!("no rule for {place}:\n{rules}").into());
        }
    }
    let excluded = rules.matches("E: exclude").count();
    if excluded != 10 || rules.contains("E: include") {
        return Err(format!("the rules leave something in:\n{rules}").into());
    }
    Ok(())
}

/// Google Play takes no app whose own code can't run where memory comes in
/// 16 KB pages. The app for the store too, when that is built.
pub fn sixteen_kb_pages() -> Worked {
    let mut checked = 0;
    let kinds = ["debug", "release"]
        .into_iter()
        .filter_map(|build| std::fs::read_dir(project(build).join("src/main/jniLibs")).ok())
        .flat_map(Iterator::flatten);
    for kind in kinds {
        for library in std::fs::read_dir(kind.path())?.flatten() {
            let library = library.path();
            let headers = said(Command::new("readelf").arg("-lW").arg(&library))?;
            for load in headers
                .lines()
                .filter(|l| l.trim_start().starts_with("LOAD"))
            {
                let align = load
                    .split_whitespace()
                    .last()
                    .and_then(|align| align.strip_prefix("0x"))
                    .and_then(|align| u64::from_str_radix(align, 16).ok());
                if align.is_none_or(|align| align < 0x4000) {
                    return Err(format!("{}: {load}", library.display()).into());
                }
                checked += 1;
            }
        }
    }
    if checked == 0 {
        return Err("found no code in the app".into());
    }
    Ok(())
}
