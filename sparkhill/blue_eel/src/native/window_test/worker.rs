//! Blue Eel's own servers on this device: its API Worker and the account
//! service it asks to delete an account, each under `wrangler dev` (as in
//! `e2e/manage-worker.ts`), with the pretend tenant in Auth0's place. The
//! tablet's test uses them too (`../../../tests/android_tablet/servers.rs`).

use auth_sdk_token_check::test_identities::TestTenant;
use serde_json::json;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// How long a Worker may take to build and start.
const STARTS: Duration = Duration::from_secs(600);

/// A Worker under `wrangler dev`, stopped when dropped.
pub struct Worker {
    pub address: String,
    log: PathBuf,
    child: Child,
}

/// The API Worker, as it is deployed but for the tenant. `LEARNER_ORIGINS`
/// names only the website, and the app needs no more. `more` is what else
/// to set.
pub fn api(home: &Path, tenant: &TestTenant, more: &[(&str, &str)]) -> Worker {
    let vars = [&[("AUTH0_ISSUER", tenant.issuer())], more].concat();
    Worker::start(home, "api", "../blue_eel_manage_worker", &vars)
}

/// The account service, for the one sign-in the website and the app share.
/// Blocking the account at Auth0 fails here (`.invalid` is nowhere),
/// which the service tries again later.
pub fn account_service(home: &Path, tenant: &TestTenant, audience: &str, client: &str) -> Worker {
    let products = json!([{
        "name": "blue_eel", "binding": "BLUE_EEL", "audience": audience, "clients": [client],
    }])
    .to_string();
    let vars = [
        ("AUTH0_ISSUER", tenant.issuer()),
        ("PRODUCTS", &products),
        ("AUTH0_ACCOUNT_DOMAIN", "auth0.invalid"),
        ("AUTH0_ACCOUNT_CLIENT_ID", "pretend"),
        ("AUTH0_ACCOUNT_CLIENT_SECRET", "pretend"),
    ];
    Worker::start(home, "account", "../../auth_sdk/account_worker", &vars)
}

impl Worker {
    /// Builds and starts the Worker in `folder`, with `vars` over its own.
    fn start(home: &Path, name: &str, folder: &str, vars: &[(&str, &str)]) -> Self {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
        let home = home.join(name);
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
        let child = Command::new("wrangler")
            .args(["dev", "--ip", "127.0.0.1", "--port", &port])
            .args(["--inspector-port", "0", "--persist-to"])
            .arg(&state)
            .arg("--assets")
            .arg(&assets)
            .args(
                vars.iter()
                    .flat_map(|(name, value)| ["--var".to_owned(), format!("{name}:{value}")]),
            )
            // Where the two find each other.
            .env("WRANGLER_REGISTRY_PATH", home.with_file_name("registry"))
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

    /// Whether it answers at all: the account service has no page to ask for.
    fn answers(&self) -> bool {
        Command::new("curl")
            .args(["--silent", "--noproxy", "127.0.0.1", "--output"])
            .args(["/dev/null", &format!("{}/api/health", self.address)])
            .status()
            .is_ok_and(|asked| asked.success())
    }

    pub fn log(&self) -> String {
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
