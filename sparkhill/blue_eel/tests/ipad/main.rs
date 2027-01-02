//! Blue Eel on an iPad (sparkhill decision 0009 item 7, E2E-007): installs
//! the app `mise run ipad` built on an iPad simulator and uses it as a
//! learner does, with touches. `mise run ipad:simulator` makes the simulator
//! and starts this, on a Mac with Xcode; elsewhere there is nothing here.
//!
//! It checks what the app does by itself. What Blue Eel's pages do is tested
//! on the website and in the native app's window (`src/native/window_test.rs`),
//! which are the same code.
#![cfg(target_os = "macos")]

mod built;
mod door;
mod pad;
#[path = "../tablet/page.rs"]
mod page;
mod screen;
#[path = "../tablet/servers.rs"]
mod servers;
mod signed_in;
mod waits;
#[allow(dead_code, reason = "only the window's test asks the account service")]
#[path = "../../src/native/window_test/worker.rs"]
mod worker;

use pad::{Connected, Pad};
use page::Page;
use servers::Servers;
use std::error::Error;

type Worked<T = ()> = Result<T, Box<dyn Error>>;

/// Also in `Dioxus.toml` and `ios/Info.plist`.
const APP: &str = "com.jimhillr.ajm4nd0cm";

#[test]
#[ignore = "needs the built app; `mise run ipad:simulator` starts it"]
fn the_built_app_is_for_ipads_and_says_what_it_uses() -> Worked {
    for app in built::apps()? {
        built::settings(&app)?;
        built::privacy(&app)?;
    }
    built::a_release_has_no_way_in()
}

#[test]
#[ignore = "needs a simulator; `mise run ipad:simulator` starts it"]
fn a_learner_uses_it_on_an_ipad() -> Worked {
    let pad = Pad::with_blue_eel()?;
    worked(&pad, "at-the-end", use_it(&pad))
}

#[test]
#[ignore = "needs a simulator; `mise run ipad:simulator` starts it"]
fn a_grown_up_signs_in_on_an_ipad() -> Worked {
    let servers = Servers::start()?;
    let pad = Pad::with_blue_eel()?;
    let used = signed_in::use_it(&pad, &servers);
    if used.is_err() {
        eprintln!("The Worker:\n{}", servers.log());
    }
    worked(&pad, "signed-in-at-the-end", used)
}

/// Whatever went wrong, what was on screen and what the Mac said of it.
fn worked(pad: &Pad, picture: &str, used: Worked) -> Worked {
    pad.picture(picture)?;
    let crashes = pad.crashes()?;
    if let Err(e) = &used {
        eprintln!("{e}\n{}\nCrashes:\n{crashes}", pad.what_happened());
        return used;
    }
    if crashes.is_empty() {
        Ok(())
    } else {
        Err(format!("it crashed:\n{crashes}").into())
    }
}

fn use_it(pad: &Pad) -> Worked {
    // A learner needs no connection (SPRK-035).
    let mut page = pad.open(Connected::ToNothing)?;
    page.wait_for("Try a letter")?;
    pad.picture("opened")?;
    practice(pad, &mut page)?;
    turning_keeps_the_page(pad, &mut page)?;
    progress_is_kept_after_a_restart(pad, page)?;
    a_grown_up_reaches_the_servers_and_the_browser(pad)
}

/// Traces a letter by touch until Blue Eel says it is right. The first letter
/// plays at once, with no Start to press (sparkhill decision 0008 item 1).
fn practice(pad: &Pad, page: &mut Page) -> Worked {
    page.press(pad, "Try a letter")?;
    page.press(pad, "I'm Ready to Try")?;
    page.trace(pad)?;
    pad.picture("traced")?;
    page.press(pad, "Done")?;
    page.wait_for("Great job!")
}

/// Sharing the screen isn't tried: nothing but a person's drag starts it in
/// a simulator. `built.rs` checks that the app says it can.
fn turning_keeps_the_page(pad: &Pad, page: &mut Page) -> Worked {
    // Not `innerWidth`, which grows with a page that people can zoom.
    const FITS: &str =
        "const page = document.documentElement; return page.scrollWidth <= page.clientWidth + 1;";
    page.run::<()>("window.theSamePage = true; return null;")?;
    let upright = "return innerHeight > innerWidth;";
    let started_upright: bool = page.run(upright)?;
    pad.turn("Rotate Left")?;
    page.until(&format!(
        "return {started_upright} !== (() => {{ {upright} }})();"
    ))?;
    page.until(FITS)?;
    pad.picture("turned")?;
    pad.turn("Rotate Right")?;
    page.until(&format!(
        "return {started_upright} === (() => {{ {upright} }})();"
    ))?;
    page.until(FITS)?;
    if page.run("return window.theSamePage === true;")? {
        Ok(())
    } else {
        Err("turning the iPad opened a new page".into())
    }
}

fn progress_is_kept_after_a_restart(pad: &Pad, page: Page) -> Worked {
    drop(page);
    pad.close()?;
    let mut page = pad.open(Connected::ToNothing)?;
    page.wait_for("Carry on with letters")?;
    pad.picture("opened-again")?;
    // A page of its own opens too, still with no connection.
    page.go("/help")?;
    page.wait_for("How to practice a letter")?;
    if page.run::<usize>("return localStorage.length;")? > 0 {
        return Err("something is kept in the web view".into());
    }
    // In a folder iPadOS never makes a copy of (SPRK-006), after the saves.
    let kept = pad.files_named("kept.json")?;
    let [kept] = kept.as_slice() else {
        return Err(format!("progress is kept in {kept:?}").into());
    };
    if !kept.ends_with("Library/Application Support/blueeel/kept.json") {
        return Err(format!("progress is kept in {}", kept.display()).into());
    }
    let folder = kept.parent().ok_or("no folder")?;
    let marks = pad::marks_on(folder)?;
    if !marks.to_lowercase().contains("backup") {
        return Err(format!("iCloud would back the folder up; its marks: {marks:?}").into());
    }
    Ok(())
}

/// With a connection: a request to Blue Eel's real API, which needs the
/// iPad's own list of website certificates, and a link out.
fn a_grown_up_reaches_the_servers_and_the_browser(pad: &Pad) -> Worked {
    let mut page = pad.open(Connected::ToTheRealServers)?;
    page.wait_for("Carry on with letters")?;
    page.link("/join")?;
    page.asked()?;
    pad.picture("grown-up-check")?;
    page.answers()?;
    // No invitation has this code.
    page.write("[name=invitation-code]", "K7M2-QX9P-WR")?;
    page.press(pad, "Open the invitation")?;
    page.wait_for("That code isn't right or has expired.")?;
    pad.picture("reached-the-server")?;
    if pad.browser_is_open()? {
        return Err("the browser was open before anyone followed a link".into());
    }
    page.link("https://blue-eel.jimhillr.com/privacy")?;
    pad.wait_until("the browser opened", || pad.browser_is_open())?;
    pad.picture("in-the-browser")
}
