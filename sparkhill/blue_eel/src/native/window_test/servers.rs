//! Uses what needs a connection in the real window: first with none, then
//! against Blue Eel's real API Worker on this device (`wrangler dev`, as in
//! `e2e/manage-worker.ts`). Never the real servers: [`servers`] sends a
//! test's requests to the address in `BLUE_EEL_TEST_SERVERS` or nowhere.
//!
//! [`servers`]: super::super::servers

use super::super::servers::{SITE, serve_the_shared_pages};
use super::*;
use std::net::TcpListener;
use std::path::Path;
use std::process::Child;

/// The file that says where the servers are.
const SERVERS: &str = "BLUE_EEL_TEST_SERVERS";
/// The API Worker's address, for that file.
const WORKER: &str = "BLUE_EEL_TEST_WORKER";
/// An address nothing answers: no connection.
const NOWHERE: &str = "http://127.0.0.1:9";
const MAIL: &str = "mailto:someone@example.com";
const QUESTION: &str = "How do I print the letters?";
/// How long the Worker may take to build and start.
const STARTS: Duration = Duration::from_secs(600);

#[test]
fn the_window_reaches_the_servers_and_says_when_it_cannot() {
    let missing: Vec<&str> = ["xvfb-run", "xdotool", "wrangler", "worker-build"]
        .into_iter()
        .filter(|tool| Command::new(tool).arg("--help").output().is_err())
        .collect();
    if !missing.is_empty() {
        assert!(std::env::var_os("CI").is_none(), "CI needs {missing:?}");
        eprintln!("native: the servers not asked here (no {missing:?}); PR CI asks them");
        return;
    }
    let home = std::env::temp_dir().join(format!("blue-eel-servers-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("a home folder");
    let worker = Worker::start(&home);
    let opened = home.join("opened.txt");
    let browser = home.join("browser");
    let script = format!("#!/bin/sh\necho \"$1\" >> '{}'\n", opened.display());
    std::fs::write(&browser, script).expect("a browser");
    let chmod = Command::new("chmod").arg("+x").arg(&browser).status();
    assert!(chmod.is_ok_and(|done| done.success()), "chmod");
    let alone = one_window();
    let run = Command::new("xvfb-run")
        .args(["-a", "-s", "-screen 0 1024x768x24"])
        .arg(std::env::current_exe().expect("this test program"))
        .args(["--exact", "native::window_test::servers::in_the_window"])
        .args(["--ignored", "--nocapture"])
        .env("HOME", &home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("BROWSER", &browser)
        .env(SERVERS, home.join("servers.txt"))
        .env(WORKER, &worker.address)
        .output()
        .expect("xvfb-run");
    drop(alone);
    let opened = std::fs::read_to_string(&opened).unwrap_or_default();
    let log = worker.log();
    drop(worker);
    let _ = std::fs::remove_dir_all(&home);
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && said.contains(WORKED),
        "{said}\n{}\nThe Worker:\n{log}",
        String::from_utf8_lossy(&run.stderr)
    );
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

/// The API Worker under `wrangler dev`, stopped when dropped.
struct Worker {
    address: String,
    log: std::path::PathBuf,
    child: Child,
}

impl Worker {
    fn start(home: &Path) -> Self {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../blue_eel_manage_worker");
        let assets = home.join("assets");
        std::fs::create_dir_all(&assets).expect("an assets folder");
        std::fs::write(assets.join("index.html"), "<!doctype html>").expect("a page");
        let state = home.join("state");
        let tables = Command::new("wrangler")
            .args(["d1", "migrations", "apply", "DB", "--local", "--persist-to"])
            .arg(&state)
            .current_dir(&folder)
            .stdin(Stdio::null())
            .output()
            .expect("wrangler");
        let said = String::from_utf8_lossy(&tables.stderr);
        assert!(tables.status.success(), "the Worker's tables: {said}");
        let port = TcpListener::bind(("127.0.0.1", 0))
            .and_then(|free| free.local_addr())
            .expect("a free port")
            .port()
            .to_string();
        let log = home.join("wrangler.log");
        let file = std::fs::File::create(&log).expect("a log");
        // Its wrangler.toml as deployed: `LEARNER_ORIGINS` names only the
        // website, and the app needs no more.
        let child = Command::new("wrangler")
            .args(["dev", "--ip", "127.0.0.1", "--port", &port, "--persist-to"])
            .arg(&state)
            .arg("--assets")
            .arg(&assets)
            .current_dir(&folder)
            .stdin(Stdio::null())
            .stderr(file.try_clone().expect("the log"))
            .stdout(file)
            .spawn()
            .expect("wrangler");
        let worker = Self {
            address: format!("http://127.0.0.1:{port}"),
            log,
            child,
        };
        let started = Instant::now();
        while !worker.answers() {
            assert!(started.elapsed() < STARTS, "no Worker:\n{}", worker.log());
            std::thread::sleep(Duration::from_millis(500));
        }
        worker
    }

    fn answers(&self) -> bool {
        Command::new("curl")
            .args(["--fail", "--silent", "--noproxy", "127.0.0.1", "--output"])
            .args(["/dev/null", &format!("{}/api/health", self.address)])
            .status()
            .is_ok_and(|asked| asked.success())
    }

    fn log(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap_or_default()
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // Asked first, so wrangler stops what it started.
        let _ = Command::new("kill")
            .arg(self.child.id().to_string())
            .status();
        for _ in 0..50 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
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
    page.join().await?;
    page.wait_for("Blue Eel couldn't reach its server.").await?;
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
    page.go("/ask").await?;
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
    for (address, new_tab) in [
        ("/word?practice=b,d", true),
        ("https://example.com/", false),
        (MAIL, false),
    ] {
        page.link(address, new_tab).await?;
        // Each starts the browser on its own, so one at a time.
        for _ in 0..10 {
            page.pause().await?;
        }
    }

    // One send every 30 seconds, a question included.
    page.go("/send-feedback").await?;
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
fn servers_are(address: &str) -> Result<(), String> {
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
    async fn go(&self, path: &str) -> Result<(), String> {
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
    async fn follow(&self, selector: &str) -> Result<(), String> {
        self.until(&format!(
            "const link = document.querySelector({selector:?}); link?.click(); return !!link;"
        ))
        .await
    }

    /// Picks the choice labelled `name`.
    async fn choose(&self, name: &str) -> Result<(), String> {
        self.until(&format!(
            "const choice = [...document.querySelectorAll('main label')]\
             .find((l) => l.innerText.trim() === {name:?}); choice?.click(); return !!choice;"
        ))
        .await
    }

    /// Types `text` into the field `selector` finds.
    async fn write(&self, selector: &str, text: &str) -> Result<(), String> {
        self.until(&format!(
            "const field = document.querySelector({selector:?}); if (!field) return false; \
             field.value = {text:?}; \
             field.dispatchEvent(new Event('input', {{ bubbles: true }})); return true;"
        ))
        .await
    }

    async fn until(&self, js: &str) -> Result<(), String> {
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
