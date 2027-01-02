//! A grown-up signs in on the iPad's own sheet, then saves a copy of their
//! data and sends in a signed consent form, through the iPad's own screens
//! for files.

use super::Worked;
use super::pad::{Connected, Pad};
use super::page::Page;
use super::screen;
use super::servers::{Servers, TEACHER};
use super::waits::Waits;

/// The page's own button, not the menu's link of the same name.
const SIGN_IN: &str = "main button.eel-button-4";

type Part = fn(&Pad, &Servers) -> Worked;

/// Each part starts anew, so one run says all that is wrong.
pub fn use_it(pad: &Pad, servers: &Servers) -> Worked {
    let parts: [(&str, Part); 4] = [
        ("closes-the-sheet", closes_the_sheet),
        ("signs-in", signs_in_after_all),
        ("saves-a-copy", saves_a_copy),
        ("sends-in-the-form", sends_in_the_form),
    ];
    let mut wrong = Vec::new();
    for (name, part) in parts {
        let worked = part(pad, servers);
        pad.picture(name)?;
        if let Err(e) = worked {
            wrong.push(format!("{name}: {e}\n{}", screen::everything()));
        }
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("\n").into())
    }
}

fn signs_in(pad: &Pad, servers: &Servers) -> Worked<Page> {
    let mut page = pad.open(Connected::To(servers.tenant.issuer(), servers))?;
    page.wait_for("Try a letter")?;
    page.link("/sign-in")?;
    page.answers()?;
    page.follow(SIGN_IN)?;
    Ok(page)
}

/// They are refused, then let in, and the app keeps no token.
fn signs_in_after_all(pad: &Pad, servers: &Servers) -> Worked {
    // The tenant lets nobody in yet.
    let mut page = signs_in(pad, servers)?;
    page.wait_for("You left before signing in")?;
    pad.picture("left-before-signing-in")?;
    servers
        .tenant
        .signs_in(TEACHER)
        .map_err(|e| e.to_string())?;
    page.follow(".access-stopped .access-approve")?;
    page.answers()?;
    page.wait_for("Robin")?;
    // Every token starts so.
    let in_the_page: String =
        page.run("return JSON.stringify([{ ...localStorage }, { ...sessionStorage }]);")?;
    let kept = pad.files_with("eyJ")?;
    if !kept.is_empty() || in_the_page.contains("eyJ") {
        return Err(format!("a token was kept: {kept:?}").into());
    }
    if pad.browser_is_open()? {
        return Err("signing in opened the browser".into());
    }
    Ok(())
}

/// They close the sheet without signing in, and are where they were.
fn closes_the_sheet(pad: &Pad, servers: &Servers) -> Worked {
    let waits = Waits::start()?;
    let mut page = pad.open(Connected::To(&waits.issuer, servers))?;
    page.wait_for("Try a letter")?;
    page.link("/sign-in")?;
    page.answers()?;
    page.follow(SIGN_IN)?;
    pad.wait_until("the sign-in page was asked for", || Ok(waits.shown()))?;
    pad.picture("the-sheet")?;
    let out = ["Cancel", "Close"];
    pad.wait_until("the sheet had a way out", || {
        Ok(screen::find(&out)?.is_some())
    })?;
    pad.press_until(&out, || Ok(screen::find(&out)?.is_none()))?;
    if page.run("return !!document.querySelector('.access-stopped');")? {
        return Err("closing the sheet was told as something wrong".into());
    }
    Ok(())
}

/// They change their mind about a copy of their data, then save it.
fn saves_a_copy(pad: &Pad, servers: &Servers) -> Worked {
    let mut page = signs_in(pad, servers)?;
    page.wait_for("Robin")?;
    page.link("/account")?;
    page.press(pad, "Save a copy of everything")?;
    pad.press_until(&["Cancel", "Close"], || page.shows("couldn't be saved"))?;
    page.press(pad, "Save a copy of everything")?;
    pad.picture("where-to-save")?;
    pad.press_until(&["Save", "On My iPad", "Browse"], || {
        page.shows("Saved blue-eel")
    })?;
    pad.picture("saved")?;
    let mut zip = None;
    pad.wait_until("the copy was On My iPad", || {
        zip = pad.saved_files()?.into_iter().find(|file| {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            name.starts_with("blue-eel") && name.ends_with("zip")
        });
        Ok(zip.is_some())
    })?;
    let zip = zip.ok_or("no copy")?;
    if !std::fs::read(&zip)?.starts_with(b"PK") {
        return Err(format!("{} isn't a zip", zip.display()).into());
    }
    Ok(())
}

/// They send in the form from "On My iPad": chosen, read and kept by the
/// real API.
fn sends_in_the_form(pad: &Pad, servers: &Servers) -> Worked {
    let mut page = signs_in(pad, servers)?;
    page.wait_for("Robin")?;
    let form = pad.on_my_ipad()?.join("signed.pdf");
    std::fs::write(form, "%PDF-1.7 signed\n")?;
    page.link("/students")?;
    page.press(pad, "Upload the signed form")?;
    pad.press_until(&["Open", "signed", "On My iPad", "Browse"], || {
        page.shows("Robin is shared with you")
    })?;
    pad.picture("form-sent-in")
}
