//! A grown-up signs in with the tablet's browser, then saves a copy of
//! their data and sends in a signed consent form, through Android's own
//! screens for files.

use super::page::Page;
use super::servers::{Servers, TEACHER};
use super::tablet::Tablet;
use super::{APP, Worked};

/// The page's own button, not the menu's link of the same name.
const SIGN_IN: &str = "main button.eel-button-4";
const DOWNLOADS: &str = "/sdcard/Download";

pub fn use_it(tablet: &Tablet, servers: &Servers) -> Worked {
    let mut page = tablet.open()?;
    page.wait_for("Try a letter")?;
    page.link("/sign-in")?;
    page.answers()?;
    // The tenant lets nobody in yet.
    page.follow(SIGN_IN)?;
    page.wait_for("You left before signing in")?;
    came_back(tablet)?;
    tablet.picture("left-before-signing-in")?;
    servers
        .tenant
        .signs_in(TEACHER)
        .map_err(|e| e.to_string())?;
    page.follow(".access-stopped .access-approve")?;
    page.answers()?;
    page.wait_for("Robin")?;
    came_back(tablet)?;
    tablet.picture("signed-in")?;

    // Any app or page can open the address: it changes nothing.
    page.run::<()>("window.theSamePage = true; return null;")?;
    for forged in [
        "callback?code=c&state=s",
        "callback?error=access_denied",
        "signed-in",
    ] {
        tablet.opened_with(forged)?;
    }
    std::thread::sleep(std::time::Duration::from_secs(3));
    page.wait_for("Robin")?;
    if !page.run::<bool>("return window.theSamePage === true;")? {
        return Err("a forged answer opened the page again".into());
    }

    sends_in_the_form(tablet, &mut page)?;
    saves_a_copy(tablet, &mut page)?;

    // Every token starts so.
    let in_the_page: String =
        page.run("return JSON.stringify([{ ...localStorage }, { ...sessionStorage }]);")?;
    let kept = tablet.shell(&format!("run-as {APP} grep -rl eyJ no_backup || true"))?;
    if !kept.trim().is_empty() || in_the_page.contains("eyJ") {
        return Err("a token was kept".into());
    }
    drop(page);

    // Android closed the app while they were in the browser.
    tablet.force_stop()?;
    tablet.opened_with("callback?code=c&state=s")?;
    let mut page = tablet.page()?;
    page.wait_for("started somewhere else")?;
    came_back(tablet)?;
    tablet.picture("too-late")
}

/// Waits for the browser to bring them back, by itself.
fn came_back(tablet: &Tablet) -> Worked {
    let back = tablet.back_from_the_browser();
    if back.is_err() || tablet.said("the browser stayed after signing out")? {
        tablet.picture("stuck-in-the-browser")?;
        let moves = tablet.moves();
        return Err(format!("the browser stayed after signing out:\n{moves}").into());
    }
    Ok(())
}

/// They send in the form: chosen, read and kept by the real API.
fn sends_in_the_form(tablet: &Tablet, page: &mut Page) -> Worked {
    tablet.shell(&format!("echo '%PDF-1.7 signed' >{DOWNLOADS}/signed.pdf"))?;
    tablet.shell(&format!(
        "content call --uri content://media --method scan_file --arg {DOWNLOADS}/signed.pdf"
    ))?;
    page.press(tablet, "Upload the signed form")?;
    tablet.choose_from_downloads("signed.pdf")?;
    page.wait_for("Robin is shared with you")?;
    tablet.picture("form-sent-in")
}

/// They change their mind about a copy of their data, then save it.
fn saves_a_copy(tablet: &Tablet, page: &mut Page) -> Worked {
    page.link("/account")?;
    page.press(tablet, "Save a copy of everything")?;
    tablet.wait_for_words("save")?;
    tablet.picture("where-to-save")?;
    tablet.back_until_blue_eel()?;
    page.wait_for("couldn't be saved")?;
    page.press(tablet, "Save a copy of everything")?;
    tablet.touch_until_blue_eel("save")?;
    page.wait_for("Saved blue-eel")?;
    tablet.picture("saved")?;
    let saved = tablet.shell(&format!("ls {DOWNLOADS} | grep '^blue-eel.*zip$'"))?;
    let saved = saved.trim();
    let starts = tablet.shell(&format!("head -c 2 '{DOWNLOADS}/{saved}'"))?;
    if starts != "PK" {
        return Err(format!("{saved:?} starts with {starts:?}, not as a zip").into());
    }
    Ok(())
}
