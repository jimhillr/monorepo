//! Blue Eel on an Android tablet (sparkhill decision 0009 item 7, E2E-007):
//! installs the app `mise run android` built on a tablet-sized emulator and
//! uses it as a learner does, with real touches and Android's own Back
//! button. `mise run android:tablet` makes the emulator and starts this.
//!
//! It checks what the app does by itself. What Blue Eel's pages do is tested
//! on the website and in the native app's window (`src/native/window_test.rs`),
//! which are the same code.

mod built;
mod devtools;
#[path = "../tablet/page.rs"]
mod page;
#[path = "../tablet/servers.rs"]
mod servers;
mod signed_in;
mod tablet;
#[allow(dead_code, reason = "only the window's test asks the account service")]
#[path = "../../src/native/window_test/worker.rs"]
mod worker;

use page::Page;
use servers::Servers;
use std::error::Error;
use std::time::Duration;
use tablet::Tablet;

type Worked<T = ()> = Result<T, Box<dyn Error>>;

/// Also in `Dioxus.toml` and `android/MainActivity.kt`.
const APP: &str = "com.jimhillr.ajm4nd0cm";

#[test]
#[ignore = "needs the built app; `mise run android:tablet` starts it"]
fn the_built_app_asks_for_nothing_else_and_is_never_backed_up() -> Worked {
    built::manifest()?;
    built::sixteen_kb_pages()
}

#[test]
#[ignore = "needs an emulator; `mise run android:tablet` starts it"]
fn a_learner_uses_it_on_a_tablet() -> Worked {
    let tablet = Tablet::with_blue_eel()?;
    worked(&tablet, "at-the-end", use_it(&tablet))
}

#[test]
#[ignore = "needs an emulator; `mise run android:tablet` starts it"]
fn a_grown_up_signs_in_with_the_tablets_browser() -> Worked {
    let servers = Servers::start()?;
    let tablet = Tablet::with_blue_eel()?;
    tablet.uses(&servers)?;
    let used = signed_in::use_it(&tablet, &servers);
    if used.is_err() {
        eprintln!("The Worker:\n{}", servers.log());
    }
    worked(&tablet, "signed-in-at-the-end", used)
}

/// Whatever went wrong, what was on screen and what Android said of it.
fn worked(tablet: &Tablet, picture: &str, used: Worked) -> Worked {
    tablet.picture(picture)?;
    let crashes = tablet.crashes()?;
    if let Err(e) = &used {
        eprintln!("{e}\n{}\nCrashes:\n{crashes}", tablet.what_happened());
        return used;
    }
    if crashes.is_empty() {
        Ok(())
    } else {
        Err(format!("it crashed:\n{crashes}").into())
    }
}

fn use_it(tablet: &Tablet) -> Worked {
    // A learner needs no connection (SPRK-035).
    tablet.connected(false)?;
    let mut page = tablet.open()?;
    page.wait_for("Try a letter")?;
    tablet.picture("opened")?;
    practice(tablet, &mut page)?;
    turning_and_splitting_keep_the_page(tablet, &mut page)?;
    back_goes_back_then_leaves(tablet, &mut page)?;
    progress_is_kept_after_a_restart(tablet, page)?;
    tablet.connected(true)?;
    a_grown_up_reaches_the_servers_and_the_browser(tablet)
}

/// Traces a letter by touch until Blue Eel says it is right. The first letter
/// plays at once, with no Start to press (sparkhill decision 0008 item 1).
fn practice(tablet: &Tablet, page: &mut Page) -> Worked {
    page.press(tablet, "Try a letter")?;
    page.press(tablet, "I'm Ready to Try")?;
    page.trace(tablet)?;
    tablet.picture("traced")?;
    page.press(tablet, "Done")?;
    page.wait_for("Great job!")
}

/// Android closes and opens an app at each of these unless it says it can
/// carry on, and what was on the page would be lost. Half the screen stands
/// in for split screen: `adb` can't start a real one on every Android, and
/// the app sees the same change of size.
fn turning_and_splitting_keep_the_page(tablet: &Tablet, page: &mut Page) -> Worked {
    page.run::<()>("window.theSamePage = true; return null;")?;
    let upright = "return innerHeight > innerWidth;";
    let started_upright: bool = page.run(upright)?;
    tablet.turn(true)?;
    page.until(&format!(
        "return {started_upright} !== (() => {{ {upright} }})();"
    ))?;
    tablet.picture("turned")?;
    tablet.turn(false)?;
    page.until(&format!(
        "return {started_upright} === (() => {{ {upright} }})();"
    ))?;
    let whole: f64 = page.run("return innerWidth;")?;
    tablet.half_the_screen(true)?;
    page.until(&format!("return innerWidth < {whole} * 0.75;"))?;
    // Not `innerWidth`, which grows with a page that people can zoom.
    let too_wide: bool = page.run(
        "const page = document.documentElement; return page.scrollWidth > page.clientWidth + 1;",
    )?;
    tablet.picture("half-the-screen")?;
    if too_wide {
        return Err("half the screen cuts the page off".into());
    }
    tablet.half_the_screen(false)?;
    page.until(&format!("return innerWidth === {whole};"))?;
    if page.run("return window.theSamePage === true;")? {
        Ok(())
    } else {
        Err("Android closed the page and opened a new one".into())
    }
}

/// As in a browser: Back opens the page before, and on the first page it
/// shows the home screen, with Blue Eel still open behind it.
fn back_goes_back_then_leaves(tablet: &Tablet, page: &mut Page) -> Worked {
    page.go("/help")?;
    page.wait_for("How to practice a letter")?;
    let before = tablet.process()?;
    tablet.back()?;
    page.until("return !document.body.innerText.includes('How to practice a letter');")?;
    if !tablet.on_screen()? {
        return Err("Back left the app from its second page".into());
    }
    let mut presses = 0;
    while tablet.on_screen()? {
        presses += 1;
        if presses > 12 {
            return Err("Back never left the app".into());
        }
        tablet.back()?;
        std::thread::sleep(Duration::from_secs(1));
    }
    if tablet.process()? != before {
        return Err("Back closed the app instead of leaving it open".into());
    }
    Ok(())
}

fn progress_is_kept_after_a_restart(tablet: &Tablet, page: Page) -> Worked {
    drop(page);
    tablet.force_stop()?;
    let mut page = tablet.open()?;
    page.wait_for("Carry on with letters")?;
    tablet.picture("opened-again")?;
    if page.run::<usize>("return localStorage.length;")? > 0 {
        return Err("something is kept in the web view".into());
    }
    // Where Android never makes a copy from (SPRK-006).
    let kept = tablet.files_named("kept.json")?;
    if kept != ["./no_backup/blueeel/kept.json"] {
        return Err(format!("progress is kept in {kept:?}").into());
    }
    if tablet.may_be_backed_up()? {
        return Err("Android would back the app up".into());
    }
    Ok(())
}

/// With a connection: a request to Blue Eel's real API, which needs the
/// tablet's own list of website certificates, and a link out.
fn a_grown_up_reaches_the_servers_and_the_browser(tablet: &Tablet) -> Worked {
    let mut page = tablet.open()?;
    page.wait_for("Carry on with letters")?;
    page.link("/join")?;
    // Back closes the question, as Escape does on a computer.
    page.asked()?;
    tablet.picture("grown-up-check")?;
    tablet.back()?;
    page.check_closed()?;
    page.wait_for("Carry on with letters")?;
    page.link("/join")?;
    page.answers()?;
    // No invitation has this code.
    page.write("[name=invitation-code]", "K7M2-QX9P-WR")?;
    page.press(tablet, "Open the invitation")?;
    page.wait_for("That code isn't right or has expired.")?;
    tablet.picture("reached-the-server")?;
    page.link("https://blue-eel.jimhillr.com/privacy")?;
    tablet.wait_until("the browser opened", || Ok(!tablet.on_screen()?))?;
    tablet.picture("in-the-browser")
}
