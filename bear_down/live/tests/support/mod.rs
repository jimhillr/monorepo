//! Bear Down's live Worker under `wrangler dev`, in a temporary folder.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A temporary folder, removed with everything in it.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(name: &str) -> Result<Self> {
        // The tests run in one process, so each folder needs its own number.
        static MADE: Mutex<u32> = Mutex::new(0);
        let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
        *made += 1;
        let dir = std::env::temp_dir().join(format!("{name}-{}-{made}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    /// A new folder in it.
    pub fn join(&self, name: &str) -> Result<PathBuf> {
        let dir = self.0.join(name);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The running Worker, stopped when dropped.
pub struct Worker {
    pub url: String,
    dir: PathBuf,
    child: Child,
}

/// Builds the Worker, once for every test here, and copies it to `dir`.
fn build(dir: &Path) -> Result<()> {
    static BUILT: Mutex<bool> = Mutex::new(false);
    let mut built = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    if !*built {
        let done = Command::new("worker-build").arg("--release").status()?;
        if !done.success() {
            return Err("worker-build failed".into());
        }
        *built = true;
    }
    for what in ["build", "migrations"] {
        let copied = Command::new("cp").arg("-r").arg(what).arg(dir).status()?;
        if !copied.success() {
            return Err(format!("couldn't copy {what}").into());
        }
    }
    Ok(())
}

/// The deployed configuration without its `[build]`, already done, and
/// without the odds Container, which needs Docker.
fn config() -> Result<String> {
    let mut kept = String::new();
    let mut dropped = false;
    for line in std::fs::read_to_string("wrangler.toml")?.lines() {
        if line.starts_with('[') {
            dropped = line == "[build]" || line == "[[containers]]";
        }
        if !dropped {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    Ok(kept)
}

impl Worker {
    /// Serves the Worker from `dir`, trusting the tenant at `issuer`, with
    /// `owner` as the owner's email and the SQL statements `rows` run first.
    pub fn start(dir: &Path, issuer: &str, owner: &str, rows: &str) -> Result<Self> {
        build(dir)?;
        std::fs::write(dir.join("wrangler.toml"), config()?)?;
        wrangler(dir, &["d1", "migrations", "apply", "DB", "--local"])?;
        if !rows.is_empty() {
            wrangler(dir, &["d1", "execute", "DB", "--local", "--command", rows])?;
        }
        let port = std::net::TcpListener::bind(("127.0.0.1", 0))?
            .local_addr()?
            .port();
        let url = format!("http://127.0.0.1:{port}");
        let log = std::fs::File::create(dir.join("wrangler.log"))?;
        let mut command = Command::new("wrangler");
        command.args(["dev", "--local", "--ip", "127.0.0.1"]).args([
            "--port",
            &port.to_string(),
            "--inspector-port",
            "0",
        ]);
        for (name, value) in [
            ("SOURCE", "none"),
            ("ODDS_SEAT", "off"),
            ("ALLOWED_ORIGIN", &url),
            // Lets a site on this machine be the site (src/verifier.rs);
            // nothing answers there, and no test sends a Turnstile token.
            ("JIMHILLR_PERF", "1"),
            ("SITEVERIFY_STUB", "http://127.0.0.1:1"),
            ("AUTH0_ISSUER", issuer),
            ("AUTHZ_BOOTSTRAP_ADMIN", owner),
        ] {
            command.args(["--var", &format!("{name}:{value}")]);
        }
        let child = command
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        let worker = Self {
            url,
            dir: dir.to_owned(),
            child,
        };
        let deadline = Instant::now() + Duration::from_secs(90);
        while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            if Instant::now() > deadline {
                return Err(format!("wrangler dev didn't start:\n{}", worker.log()).into());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(worker)
    }

    /// Runs one statement on the local database and returns what it printed.
    pub fn sql(&self, statement: &str) -> Result<String> {
        wrangler(
            &self.dir,
            &[
                "d1",
                "execute",
                "DB",
                "--local",
                "--json",
                "--command",
                statement,
            ],
        )
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.dir.join("wrangler.log")).unwrap_or_default()
    }
}

fn wrangler(dir: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("wrangler")
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()?;
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(said);
    }
    let failed = String::from_utf8_lossy(&out.stderr);
    Err(format!("wrangler {}: {said}{failed}", args.join(" ")).into())
}

impl Drop for Worker {
    fn drop(&mut self) {
        // SIGTERM first, so wrangler stops the workerd processes it started.
        let _ = Command::new("kill")
            .arg(self.child.id().to_string())
            .status();
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
