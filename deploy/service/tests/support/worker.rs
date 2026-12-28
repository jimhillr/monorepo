//! The service, built and served by `wrangler dev`.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::{Result, http};

pub struct Worker {
    pub port: u16,
    dir: PathBuf,
    child: Child,
}

/// The repo's configuration without its build step, plus the test's vars.
fn config(vars: &[(&str, String)]) -> Result<String> {
    let mut config = String::new();
    let mut in_build = false;
    for line in std::fs::read_to_string("wrangler.toml")?.lines() {
        if line.starts_with('[') {
            in_build = line == "[build]";
        }
        if in_build {
            continue;
        }
        config.push_str(line);
        config.push('\n');
        if line == "[vars]" {
            for (name, value) in vars {
                // Quoted the way TOML quotes it, too.
                writeln!(config, "{name} = {value:?}")?;
            }
        }
    }
    Ok(config)
}

impl Worker {
    pub fn start(vars: &[(&str, String)]) -> Result<Self> {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("conformance");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let _ = std::fs::remove_dir_all("build");
        if !Command::new("worker-build")
            .arg("--release")
            .status()?
            .success()
        {
            return Err("worker-build failed".into());
        }
        let copied = Command::new("cp")
            .arg("-r")
            .arg("build")
            .arg(&dir)
            .status()?;
        if !copied.success() {
            return Err("couldn't copy the build".into());
        }
        std::fs::write(dir.join("wrangler.toml"), config(vars)?)?;
        let port = http::free_port()?;
        let log = std::fs::File::create(dir.join("wrangler.log"))?;
        let child = Command::new("wrangler")
            .args(["dev", "--local", "--ip", "127.0.0.1", "--port"])
            .args([&port.to_string(), "--inspector-port", "0"])
            .current_dir(&dir)
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        let worker = Self { port, dir, child };
        let deadline = Instant::now() + Duration::from_secs(60);
        while http::send(port, "GET", "/readyz", &[], "").map_or(0, |(status, _)| status) != 200 {
            if Instant::now() > deadline {
                return Err(format!("wrangler dev didn't start:\n{}", worker.log()).into());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(worker)
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.dir.join("wrangler.log")).unwrap_or_default()
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("{}", self.log());
        }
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
