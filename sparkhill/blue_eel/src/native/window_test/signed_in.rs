//! A grown-up in the real window (sparkhill decision 0009 item 3): signs in
//! with the system's browser, adds a learner, starts a session, ends it,
//! saves a copy of everything and deletes their account. A stand-in tenant
//! (`auth_sdk`'s `TestTenant`) plays Auth0; the API Worker and the account
//! service are the real ones ([`worker`]).
//!
//! [`worker`]: super::worker

use super::servers::{WORKER, servers_are};
use super::*;
use auth_sdk_token_check::test_identities::TestTenant;
use std::path::PathBuf;

/// The pretend tenant's address, which `native/sign_in.rs` reads.
pub const TENANT: &str = "BLUE_EEL_TEST_TENANT";
/// The folder the test keeps everything in.
pub const HOME: &str = "BLUE_EEL_TEST_HOME";
/// In it: where the browser ended up, a line each time.
pub const BROWSED: &str = "browsed.txt";
/// In it: the system's folder for downloads.
pub const SAVED: &str = "saved";

/// The page's own button, not the menu's link of the same name.
const SIGN_IN: &str = "main button.eel-button-4";

#[test]
#[ignore = "the_window_reaches_the_servers_and_says_when_it_cannot starts it on its own display"]
fn in_the_window() {
    super::super::protect_connections();
    super::super::servers::serve_the_shared_pages();
    launch(GrownUp);
}

/// Blue Eel, with a guardian using it.
#[component]
fn GrownUp() -> Element {
    use_page(|page| async move { sign_in_and_out(&page).await });
    rsx! { crate::App {} }
}

fn home() -> Result<PathBuf, String> {
    std::env::var(HOME)
        .map(PathBuf::from)
        .map_err(|e| e.to_string())
}

/// Every place the browser ended up so far.
fn browsed() -> Result<Vec<String>, String> {
    let browsed = std::fs::read_to_string(home()?.join(BROWSED)).unwrap_or_default();
    Ok(browsed.lines().map(str::to_owned).collect())
}

async fn sign_in_and_out(page: &Page) -> Result<(), String> {
    servers_are(&std::env::var(WORKER).map_err(|e| e.to_string())?)?;
    let tenant = TestTenant::open(&home()?.join("tenant")).map_err(|e| e.to_string())?;
    page.wait_for("Try a letter").await?;
    page.run::<()>(
        "window.refused = []; \
         document.addEventListener('securitypolicyviolation', \
         (e) => window.refused.push(e.violatedDirective + ' ' + e.blockedURI));",
    )
    .await?;

    // They leave the sign-in page without signing in, then try again.
    page.go("/sign-in").await?;
    page.answers().await?;
    page.follow(SIGN_IN).await?;
    page.wait_for("You left before signing in").await?;
    tenant.signs_in("family").map_err(|e| e.to_string())?;
    page.follow(".access-stopped .access-approve").await?;
    page.answers().await?;

    // The account is new here, so the age question comes first.
    page.write("[name=birth-year]", "1984").await?;
    page.press("Continue").await?;

    // Set up your family.
    page.press("I'm a parent or guardian").await?;
    page.press("Agree and continue").await?;
    page.write("[name=nickname]", "Robin").await?;
    page.follow(".set-up-family fieldset input[type=radio]")
        .await?;
    page.press("Add learner").await?;
    page.press("Start Robin's session").await?;
    page.choose("15 minutes").await?;
    page.press("Start").await?;
    page.wait_for("15 minutes left").await?;

    // The learner practices, and can't open a web page; the grown-up comes
    // back and ends it.
    page.practice_one().await?;
    page.press("Grown-up").await?;
    page.says_no().await?;
    page.until("return document.activeElement.innerText === 'Grown-up';")
        .await?;
    page.press("Grown-up").await?;
    page.answers().await?;
    page.wait_for("Guardian features are on").await?;
    page.press("End session now").await?;
    page.wait_for("Sign in").await?;
    if page.text().await.contains("Robin") {
        return Err("the learner's name stayed after the session".to_owned());
    }

    // Signed out: each page asks to sign in, and comes back to itself.
    page.go("/data").await?;
    page.answers().await?;
    page.wait_for("Sign in to see yours.").await?;
    page.follow(".sign-in-here + button").await?;
    page.wait_for("Robin").await?;
    for (path, words) in [
        ("/learners", "Robin"),
        ("/sharing", "Sharing"),
        ("/session", "15 minutes"),
        ("/welcome", "I teach"),
        ("/account", "Delete my account"),
    ] {
        page.go(path).await?;
        page.wait_for(words).await?;
    }

    page.press("Save a copy of everything").await?;
    page.wait_for("Saved blue-eel").await?;
    let zip = page.saved().await?;
    if !zip.starts_with(b"PK") {
        return Err(format!("the copy is {} bytes, not a zip", zip.len()));
    }

    page.press("Delete my account").await?;
    page.wait_for("Delete your account?").await?;
    page.press("Delete my account").await?;
    page.wait_for("This account is deleted").await?;

    let refused: Vec<String> = page.run("return window.refused;").await?;
    if !refused.is_empty() {
        return Err(format!("the page's policy refused {refused:?}"));
    }
    // The website's own store is never used, so no token can be in it.
    let kept = home()?.join("data/blueeel/kept.json");
    let kept = std::fs::read_to_string(kept).map_err(|e| e.to_string())?;
    let in_the_web_view: String = page
        .run("return JSON.stringify([{ ...localStorage }, { ...sessionStorage }]);")
        .await?;
    // Every token starts so.
    if kept.contains("eyJ") || in_the_web_view.contains("eyJ") {
        return Err("a token was kept".to_owned());
    }
    // Four times the browser was signed out of the tenant and left on the
    // page that says to go back to the app.
    let browsed = browsed()?;
    let left =
        |url: &String| url.starts_with("http://127.0.0.1:5368") && url.ends_with("/signed-in");
    if browsed.len() != 4 || !browsed.iter().all(left) {
        return Err(format!("the browser ended up at {browsed:?}"));
    }
    Ok(())
}

impl Page {
    /// What is in the file the window saved, once it is there.
    async fn saved(&self) -> Result<Vec<u8>, String> {
        let folder = home()?.join(SAVED);
        let started = Instant::now();
        loop {
            let files = std::fs::read_dir(&folder).map_err(|e| e.to_string())?;
            let whole = files
                .filter_map(|file| Some(file.ok()?.path()))
                .find(|file| file.extension().is_some_and(|kind| kind == "zip"));
            if let Some(file) = whole {
                let saved = std::fs::read(file).map_err(|e| e.to_string())?;
                if !saved.is_empty() {
                    return Ok(saved);
                }
            }
            if started.elapsed() > PATIENCE {
                return Err("nothing was saved".to_owned());
            }
            self.pause().await?;
        }
    }
}
