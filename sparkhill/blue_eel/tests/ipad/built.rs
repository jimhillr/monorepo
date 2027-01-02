//! What is in the apps `mise run ipad` and `mise run release:ipad` built,
//! read back out of them.

use super::{APP, Worked};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Apple's functions an app may use only with a reason in its privacy
/// manifest, and the group each is in
/// (https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api).
const NEED_A_REASON: [(&str, &[&str]); 4] = [
    (
        "FileTimestamp",
        &[
            "_stat",
            "_fstat",
            "_fstatat",
            "_lstat",
            "_getattrlist",
            "_getattrlistat",
            "_getattrlistbulk",
            "_fgetattrlist",
        ],
    ),
    ("SystemBootTime", &["_mach_absolute_time"]),
    (
        "DiskSpace",
        &["_statfs", "_statvfs", "_fstatfs", "_fstatvfs"],
    ),
    ("UserDefaults", &["_OBJC_CLASS_$_NSUserDefaults"]),
];

/// Where dx puts the app of a `debug` or a `release` build.
pub fn app(build: &str) -> PathBuf {
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/dx/blue_eel");
    built.join(build).join("ios/BlueEel.app")
}

/// The simulator's app, and the store's too when that is built.
pub fn apps() -> Worked<Vec<PathBuf>> {
    let apps: Vec<PathBuf> = ["debug", "release"]
        .map(app)
        .into_iter()
        .filter(|app| app.exists())
        .collect();
    if apps.is_empty() {
        return Err("no app is built".into());
    }
    Ok(apps)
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

/// One of the app's settings files.
fn read(app: &Path, file: &str) -> Worked<Value> {
    let json = said(
        Command::new("plutil")
            .args(["-convert", "json", "-o", "-"])
            .arg(app.join(file)),
    )?;
    Ok(serde_json::from_str(&json)?)
}

/// iPads only, every way up, sharing the screen, no permission asked for,
/// and made with tools the App Store still takes.
pub fn settings(app: &Path) -> Worked {
    let info = read(app, "Info.plist")?;
    let wrong = |what: &str| Err(format!("{}: {what}:\n{info:#}", app.display()).into());
    if info["CFBundleIdentifier"] != APP || info["UIDeviceFamily"] != json!([2]) {
        return wrong("not Blue Eel for iPads only");
    }
    let ways_up = info["UISupportedInterfaceOrientations"].as_array();
    if ways_up.map(Vec::len) != Some(4)
        || info.get("UILaunchScreen").is_none()
        || info.get("UIRequiresFullScreen").is_some()
    {
        return wrong("it can't share the screen");
    }
    let settings = info.as_object().ok_or("no settings")?;
    if settings.keys().any(|key| key.ends_with("UsageDescription")) {
        return wrong("it asks for a permission");
    }
    if info.get("CFBundleURLTypes").is_some() {
        return wrong("any app or page could open it");
    }
    if !app.join("Assets.car").exists() {
        return wrong("it has no icon");
    }
    let made = said(
        Command::new("xcrun")
            .args(["vtool", "-show-build"])
            .arg(app.join("blue_eel")),
    )?;
    let sdk = made
        .lines()
        .find_map(|line| line.trim().strip_prefix("sdk "))
        .and_then(|sdk| sdk.split('.').next()?.trim().parse::<u32>().ok());
    if sdk.is_none_or(|sdk| sdk < 26) {
        return wrong(&format!(
            "Apple asks for iPadOS 26's tools or newer:\n{made}"
        ));
    }
    Ok(())
}

/// The privacy manifest says that nobody is tracked, and gives a reason for
/// each of Apple's functions that needs one.
pub fn privacy(app: &Path) -> Worked {
    let says = read(app, "PrivacyInfo.xcprivacy")?;
    let collected = says["NSPrivacyCollectedDataTypes"]
        .as_array()
        .ok_or("the manifest doesn't say what is collected")?;
    if says["NSPrivacyTracking"] != json!(false)
        || collected
            .iter()
            .any(|kind| kind["NSPrivacyCollectedDataTypeTracking"] != json!(false))
    {
        return Err(format!("the manifest says someone is tracked:\n{says:#}").into());
    }
    let reasons = says["NSPrivacyAccessedAPITypes"].to_string();
    let uses = said(Command::new("nm").arg("-u").arg(app.join("blue_eel")))?;
    for (group, functions) in NEED_A_REASON {
        let used: Vec<&str> = uses
            .lines()
            .map(str::trim)
            .filter(|name| functions.contains(name))
            .collect();
        if !used.is_empty() && !reasons.contains(&format!("APICategory{group}\"")) {
            return Err(format!("no reason given for {group}: {used:?}").into());
        }
    }
    Ok(())
}

/// The test's way into the page (`src/native/driven.rs`) is in the
/// simulator's app and never in the store's.
pub fn a_release_has_no_way_in() -> Worked {
    const WAY_IN: &[u8] = b"BLUE_EEL_DRIVEN_PORT";
    for (build, expected) in [("debug", true), ("release", false)] {
        let program = app(build).join("blue_eel");
        if program.exists() {
            let program = std::fs::read(program)?;
            let found = program.windows(WAY_IN.len()).any(|part| part == WAY_IN);
            if found != expected {
                return Err(format!("the way in, in the {build} build: {found}").into());
            }
        }
    }
    Ok(())
}
