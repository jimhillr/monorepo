//! Uses what needs a connection in the real window: first with none, then
//! against Blue Eel's real API Worker on this device ([`worker`]). Then a
//! grown-up signs in, in a window of its own ([`signed_in`]). Never the real
//! servers: [`servers`] sends a test's requests to the address in
//! `BLUE_EEL_TEST_SERVERS` or nowhere.
//!
//! [`worker`]: super::worker
//! [`signed_in`]: super::signed_in
//! [`servers`]: super::super::servers

use super::super::servers::{SITE, serve_the_shared_pages};
use super::worker::{account_service, api};
use super::*;
use crate::learner_session::{AUDIENCE, CLIENT_ID};
use auth_sdk_token_check::test_identities::TestTenant;

/// The file that says where the servers are.
pub const SERVERS: &str = "BLUE_EEL_TEST_SERVERS";
/// The API Worker's address, for that file.
pub const WORKER: &str = "BLUE_EEL_TEST_WORKER";
/// An address nothing answers: no connection.
const NOWHERE: &str = "http://127.0.0.1:9";
const MAIL: &str = "mailto:someone@example.com";
const QUESTION: &str = "How do I print the letters?";

#[test]
fn the_window_reaches_the_servers_and_says_when_it_cannot() {
    let missing: Vec<&str> = ["xvfb-run", "xdotool", "wrangler", "worker-build", "openssl"]
        .into_iter()
        .filter(|tool| Command::new(tool).arg("--help").output().is_err())
        .collect();
    if !missing.is_empty() {
        assert!(std::env::var_os("CI").is_none(), "CI needs {missing:?}");
        eprintln!("native: the servers not asked here (no {missing:?}); PR CI asks them");
        return;
    }
    let home = std::env::temp_dir().join(format!("blue-eel-servers-{}", std::process::id()));
    let config = home.join("config");
    std::fs::create_dir_all(&config).expect("a home folder");
    std::fs::create_dir_all(home.join(signed_in::SAVED)).expect("a downloads folder");
    let folders = format!("XDG_DOWNLOAD_DIR=\"$HOME/{}\"\n", signed_in::SAVED);
    std::fs::write(config.join("user-dirs.dirs"), folders).expect("the folders' names");
    let tenant = TestTenant::start(&home.join("tenant"), 0).expect("the pretend tenant");
    let (account, api) = (
        account_service(&home, &tenant, AUDIENCE, CLIENT_ID),
        api(&home, &tenant, &[]),
    );
    let opened = home.join("opened.txt");
    let browser = home.join("browser");
    // A browser that goes where a sign-in sends it, and says where it ends
    // up. As a real one does, it opens in the background.
    let browsed = home.join(signed_in::BROWSED);
    let script = format!(
        "#!/bin/sh\n\
         case \"$1\" in\n\
         http://127.0.0.1:*) curl --silent --location --noproxy 127.0.0.1 --output /dev/null \\\n\
         --write-out '%{{url_effective}}\\n' \"$1\" >> '{}' & ;;\n\
         *) echo \"$1\" >> '{}' ;;\n\
         esac\n",
        browsed.display(),
        opened.display()
    );
    std::fs::write(&browser, script).expect("a browser");
    let chmod = Command::new("chmod").arg("+x").arg(&browser).status();
    assert!(chmod.is_ok_and(|done| done.success()), "chmod");
    let open = |test: &str| {
        let _alone = one_window();
        let run = Command::new("xvfb-run")
            .args(["-a", "-s", "-screen 0 1024x768x24"])
            .arg(std::env::current_exe().expect("this test program"))
            .args(["--exact", &format!("native::window_test::{test}")])
            .args(["--ignored", "--nocapture"])
            .env("HOME", &home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_CACHE_HOME", home.join("cache"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("BROWSER", &browser)
            .env(SERVERS, home.join("servers.txt"))
            .env(WORKER, &api.address)
            .env(signed_in::TENANT, tenant.issuer())
            .env(signed_in::HOME, &home)
            .output()
            .expect("xvfb-run");
        let said = String::from_utf8_lossy(&run.stdout).into_owned();
        if run.status.success() && said.contains(WORKED) {
            return Ok(());
        }
        let error = String::from_utf8_lossy(&run.stderr);
        Err(format!("{said}\n{error}"))
    };
    let worked = open("servers::in_the_window").and_then(|()| open("signed_in::in_the_window"));
    let opened = std::fs::read_to_string(&opened).unwrap_or_default();
    let log = format!(
        "The Worker:\n{}\nThe account service:\n{}",
        api.log(),
        account.log()
    );
    drop((api, account));
    let _ = std::fs::remove_dir_all(&home);
    worked.unwrap_or_else(|e| panic!("{e}\n{log}"));
    assert_eq!(
        opened.lines().collect::<Vec<_>>(),
        [
            &format!("{SITE}/word?practice=b,d"),
            "https://example.com/",
            MAIL
        ],
        "what the system's browser was asked to open"
    );
}

#[test]
#[ignore = "the_window_reaches_the_servers_and_says_when_it_cannot starts it on its own display"]
fn in_the_window() {
    serve_the_shared_pages();
    launch(Asking);
}

/// Blue Eel, with someone using what needs a connection in it.
#[component]
fn Asking() -> Element {
    use_page(|page| async move { ask(&page).await });
    rsx! { crate::App {} }
}

async fn ask(page: &Page) -> Result<(), String> {
    servers_are(NOWHERE)?;
    page.wait_for("Try a letter").await?;
    page.go("/join").await?;
    page.says_no().await?;
    page.wait_for("Try a letter").await?;
    page.go("/join").await?;
    page.misses().await?;
    page.answers().await?;
    // Focus goes on to the page that was waiting.
    page.until("return document.activeElement?.id === 'content';")
        .await?;
    page.join().await?;
    page.wait_for("Blue Eel couldn't reach its server.").await?;
    // Asked once: the next grown-ups' pages just open.
    page.go("/send-feedback").await?;
    page.choose("The help pages").await?;
    page.press("Send").await?;
    page.wait_for("It wasn't sent (no connection).").await?;
    page.go("/ask").await?;
    page.wait_for("Questions you ask from this browser show here.")
        .await?;
    page.question().await?;
    page.wait_for("(no connection)").await?;
    // Practice carries on.
    page.go("/letter").await?;
    page.practice_one().await?;

    servers_are(&std::env::var(WORKER).map_err(|e| e.to_string())?)?;
    // Practice was open since, so it asks again.
    page.go("/ask").await?;
    page.answers().await?;
    page.question().await?;
    page.wait_for("Your private link:").await?;
    page.follow(".support-link a").await?;
    page.wait_for("Your question to Blue Eel").await?;
    page.wait_for(QUESTION).await?;
    // The device keeps the link.
    page.go("/ask").await?;
    page.wait_for("Using Blue Eel, asked").await?;
    page.follow(".support-saved a").await?;
    page.wait_for(QUESTION).await?;

    page.go("/join").await?;
    page.join().await?;
    page.wait_for("That code isn't right or has expired.")
        .await?;

    let origin = document().eval(crate::device::call("address.origin", ()));
    let origin = origin.join::<String>().await;
    if !matches!(&origin, Ok(origin) if origin == SITE) {
        return Err(format!("the links to send start with {origin:?}"));
    }
    // From a page a learner is on, every link out asks.
    page.go("/letter").await?;
    page.link("https://example.com/no", false).await?;
    page.says_no().await?;
    for (address, new_tab) in [
        ("/word?practice=b,d", true),
        ("https://example.com/", false),
        (MAIL, false),
    ] {
        page.link(address, new_tab).await?;
        page.answers().await?;
        // Each starts the browser on its own, so one at a time.
        for _ in 0..10 {
            page.pause().await?;
        }
    }

    // One send every 30 seconds, a question included.
    page.go("/send-feedback").await?;
    page.answers().await?;
    page.choose("The help pages").await?;
    let started = Instant::now();
    while !page.text().await.contains("Thank you") {
        if started.elapsed() > PATIENCE {
            return Err("the feedback was never sent".to_owned());
        }
        page.press("Send").await?;
        for _ in 0..20 {
            page.pause().await?;
        }
    }
    Ok(())
}

/// Sends every request to `address` from now on.
pub fn servers_are(address: &str) -> Result<(), String> {
    let file = std::env::var(SERVERS).map_err(|e| e.to_string())?;
    std::fs::write(file, address).map_err(|e| e.to_string())
}

impl Page {
    /// Follows a link to `address`, written as Blue Eel's pages write them.
    async fn link(&self, address: &str, new_tab: bool) -> Result<(), String> {
        let target = if new_tab { "_blank" } else { "" };
        self.run(&format!(
            "const link = document.createElement('a'); link.href = {address:?}; \
             link.target = {target:?}; document.body.append(link); link.click(); \
             link.remove(); return null;"
        ))
        .await
    }

    /// Opens Blue Eel's page at `path` with a plain link, and waits for it.
    pub async fn go(&self, path: &str) -> Result<(), String> {
        let before = self.heading().await?;
        self.link(path, false).await?;
        let started = Instant::now();
        while self.heading().await? == before {
            if started.elapsed() > PATIENCE {
                return Err(format!("{path} never opened"));
            }
            self.pause().await?;
        }
        Ok(())
    }

    async fn heading(&self) -> Result<String, String> {
        self.run("return document.querySelector('main h1')?.innerText ?? '';")
            .await
    }

    /// Presses the link `selector` finds, once it is there.
    pub async fn follow(&self, selector: &str) -> Result<(), String> {
        self.until(&format!(
            "const link = document.querySelector({selector:?}); link?.click(); return !!link;"
        ))
        .await
    }

    /// Picks the choice labelled `name`.
    pub async fn choose(&self, name: &str) -> Result<(), String> {
        self.until(&format!(
            "const choice = [...document.querySelectorAll('main label')]\
             .find((l) => l.innerText.trim() === {name:?}); choice?.click(); return !!choice;"
        ))
        .await
    }

    /// Types `text` into the field `selector` finds.
    pub async fn write(&self, selector: &str, text: &str) -> Result<(), String> {
        self.until(&format!(
            "const field = document.querySelector({selector:?}); if (!field) return false; \
             field.value = {text:?}; \
             field.dispatchEvent(new Event('input', {{ bubbles: true }})); return true;"
        ))
        .await
    }

    pub async fn until(&self, js: &str) -> Result<(), String> {
        let started = Instant::now();
        while !self.run::<bool>(js).await? {
            if started.elapsed() > PATIENCE {
                return Err(format!("never could: {js}"));
            }
            self.pause().await?;
        }
        Ok(())
    }

    /// Types a code no invitation has and opens it.
    async fn join(&self) -> Result<(), String> {
        self.write("[name=invitation-code]", "K7M2-QX9P-WR").await?;
        self.press("Open the invitation").await
    }

    /// Asks for help with using Blue Eel.
    async fn question(&self) -> Result<(), String> {
        self.choose("Using Blue Eel").await?;
        self.write("#support-question", QUESTION).await?;
        self.press("Send").await
    }
}
