//! `wrangler dev`, once per Worker.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::Result;

/// One Worker, served from `dir/<name>`.
pub struct Worker {
    pub url: String,
    dir: PathBuf,
    child: Child,
}

/// Builds the crate here into `dir`, with `features`.
fn build(dir: &Path, features: &[&str]) -> Result<()> {
    let _ = std::fs::remove_dir_all("build");
    let mut command = Command::new("worker-build");
    command.arg("--release");
    if !features.is_empty() {
        command.args(["--features", &features.join(",")]);
    }
    if !command.status()?.success() {
        return Err("worker-build failed".into());
    }
    let copied = Command::new("cp")
        .arg("-r")
        .arg("build")
        .arg(dir)
        .status()?;
    if !copied.success() {
        return Err("couldn't copy the build".into());
    }
    Ok(())
}

impl Worker {
    /// Builds the Worker, writes `config` beside it, applies `migrations`
    /// to a local D1 and serves it. `registry` is the folder where Workers
    /// under `wrangler dev` find each other.
    pub fn start(
        dir: PathBuf,
        registry: &Path,
        features: &[&str],
        config: &str,
        migrations: &Path,
    ) -> Result<Self> {
        std::fs::create_dir_all(&dir)?;
        build(&dir, features)?;
        std::fs::write(dir.join("wrangler.toml"), config)?;
        let copied = Command::new("cp")
            .arg("-r")
            .arg(migrations)
            .arg(dir.join("migrations"))
            .status()?;
        if !copied.success() {
            return Err("couldn't copy the migrations".into());
        }
        let port = std::net::TcpListener::bind(("127.0.0.1", 0))?
            .local_addr()?
            .port();
        wrangler(&dir, &["d1", "migrations", "apply", "DB", "--local"])?;
        let log = std::fs::File::create(dir.join("wrangler.log"))?;
        let child = Command::new("wrangler")
            .args(["dev", "--test-scheduled", "--ip", "127.0.0.1"])
            .args(["--port", &port.to_string(), "--inspector-port", "0"])
            .env("WRANGLER_REGISTRY_PATH", registry)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        let worker = Self {
            url: format!("http://127.0.0.1:{port}"),
            dir,
            child,
        };
        let deadline = Instant::now() + Duration::from_secs(60);
        while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            if Instant::now() > deadline {
                return Err(format!("wrangler dev didn't start:\n{}", worker.log()).into());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(worker)
    }

    /// Runs one statement on its local D1.
    pub fn sql(&self, statement: &str) -> Result<()> {
        wrangler(
            &self.dir,
            &["d1", "execute", "DB", "--local", "--command", statement],
        )
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.dir.join("wrangler.log")).unwrap_or_default()
    }
}

fn wrangler(dir: &Path, args: &[&str]) -> Result<()> {
    let out = Command::new("wrangler")
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()?;
    if out.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    Err(format!("wrangler {}: {said}", args.join(" ")).into())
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
