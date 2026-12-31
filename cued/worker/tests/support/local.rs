//! The Worker under `wrangler dev`, with a local D1.

use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use auth_sdk_token_check::test_identities::TestTenant;

use super::{Result, serve};

pub struct Local {
    pub url: String,
    /// Signs for any made-up account.
    #[allow(dead_code)] // `examples/local.rs` leaves that to `test-tenant`.
    pub tenant: TestTenant,
    dir: PathBuf,
    child: Child,
}

impl Local {
    /// Builds the Worker and serves it from `dir`, which starts empty, with
    /// the files in `web` beside it. Port 0 picks a free one.
    pub fn start(dir: PathBuf, web: &Path, port: u16) -> Result<Self> {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tenant"))?;
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        run(Command::new("worker-build")
            .arg("--release")
            .current_dir(here))?;

        let tenant = TestTenant::start(&dir.join("tenant"), 0)?;
        let sources = TcpListener::bind(("127.0.0.1", 0))?;
        let stand_in = format!("http://{}", sources.local_addr()?);
        std::thread::spawn(move || serve::serve(&sources));

        let config = std::fs::read_to_string(here.join("wrangler.toml"))?;
        let config = config_for_here(&config, here, web, tenant.issuer(), &stand_in)?;
        std::fs::write(dir.join("wrangler.toml"), config)?;
        let mut migrate = wrangler(&dir);
        run(migrate.args(["d1", "migrations", "apply", "DB", "--local"]))?;

        let port = match port {
            0 => TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port(),
            port => port,
        };
        let log = std::fs::File::create(dir.join("wrangler.log"))?;
        let child = wrangler(&dir)
            .args(["dev", "--ip", "127.0.0.1"])
            .args(["--port", &port.to_string(), "--inspector-port", "0"])
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        let local = Self {
            url: format!("http://127.0.0.1:{port}"),
            tenant,
            dir,
            child,
        };
        let deadline = Instant::now() + Duration::from_secs(60);
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            if Instant::now() > deadline {
                return Err(format!("wrangler dev didn't start:\n{}", local.log()).into());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(local)
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.dir.join("wrangler.log")).unwrap_or_default()
    }
}

/// `wrangler.toml` with its paths made absolute, no `[build]` (it is built
/// already), and the stand-ins in place of the real tenant and sources.
fn config_for_here(
    config: &str,
    here: &Path,
    web: &Path,
    issuer: &str,
    stand_in: &str,
) -> Result<String> {
    let mut config = config.to_owned();
    let mut change = |from: &str, to: String| -> Result<()> {
        if !config.contains(from) {
            return Err(format!("wrangler.toml no longer has {from:?}").into());
        }
        config = config.replacen(from, &to, 1);
        Ok(())
    };
    let here = here.display();
    change("main = \"", format!("main = \"{here}/"))?;
    change(
        "[build]\ncommand = \"worker-build --release\"\n",
        String::new(),
    )?;
    change("\"../web/dist/public\"", format!("\"{}\"", web.display()))?;
    change("migrations_dir = \"", format!("migrations_dir = \"{here}/"))?;
    let vars = format!("AUTH0_ISSUER = \"{issuer}\"\nSOURCES_STAND_IN = \"{stand_in}\"");
    change("AUTH0_ISSUER = \"https://account.jimhillr.com/\"", vars)?;
    Ok(config)
}

fn wrangler(dir: &Path) -> Command {
    let mut command = Command::new("wrangler");
    command
        .current_dir(dir)
        .env("WRANGLER_REGISTRY_PATH", dir.join("registry"))
        .stdin(Stdio::null());
    command
}

fn run(command: &mut Command) -> Result<()> {
    let out = command.output()?;
    if out.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    Err(format!("{command:?}: {said}").into())
}

/// Serves until `wrangler dev` stops.
#[allow(dead_code)] // The end-to-end test stops it instead.
pub fn wait_for(mut local: Local) -> Result<()> {
    local.child.wait()?;
    Err(format!("wrangler dev stopped:\n{}", local.log()).into())
}

impl Drop for Local {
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
