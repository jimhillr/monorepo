//! Real `git lfs push` and `git lfs fetch` against the store.
//!
//! - `memory_store_round_trip`: the batch API in front of [`MemoryStore`];
//!   runs wherever `git lfs` is installed.
//! - `garage_round_trip` (ignored by default; `mise run test:garage`): the
//!   S3 backend against Garage in a container, the self-hosted seat's
//!   store (forge decision 0021 point 9). Needs Docker.

use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use forge_lfs::{Lfs, Limits, Links, MemoryStore, Oid, Reply, ReplyBody, Route, Store};
use pollster::block_on;

/// A boxed reader, the body type the test server streams.
type Reader = Box<dyn Read + Send>;

/// How the test server turns request bytes into a store's upload body and a
/// store's download into a reader.
trait Bodies: Store {
    fn body(bytes: Vec<u8>) -> Self::Body;
    fn reader(download: Self::Download) -> Reader;
}

impl Bodies for MemoryStore {
    fn body(bytes: Vec<u8>) -> Vec<u8> {
        bytes
    }
    fn reader(download: Vec<u8>) -> Reader {
        Box::new(Cursor::new(download))
    }
}

#[cfg(feature = "ureq")]
impl Bodies for forge_lfs::s3::S3Store<forge_lfs::s3::ureq_transport::UreqTransport> {
    fn body(bytes: Vec<u8>) -> Reader {
        Box::new(Cursor::new(bytes))
    }
    fn reader(download: Reader) -> Reader {
        download
    }
}

/// Serves `lfs` at `http://127.0.0.1:<port>/jimhillr` on a thread; the
/// thread ends with the test process.
fn serve<S>(lfs: Lfs<S>) -> String
where
    S: Bodies + Send + 'static,
{
    let server = tiny_http::Server::http("127.0.0.1:0").expect("bind a local port");
    let port = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .expect("an IP address");
    let base = format!("http://127.0.0.1:{port}/jimhillr");
    let links = Links::new(&base);
    thread::spawn(move || {
        for mut request in server.incoming_requests() {
            let method = request.method().as_str().to_owned();
            let url = request.url().to_owned();
            let path = url.strip_prefix("/jimhillr").unwrap_or("/");
            let length = request.body_length().map(|n| n as u64);
            let mut bytes = Vec::new();
            let _ = request.as_reader().read_to_end(&mut bytes);
            let reply: Reply<S::Download> = match forge_lfs::route(&method, path) {
                Route::Batch => block_on(lfs.batch(&links, &bytes)),
                Route::Verify => block_on(lfs.verify(&bytes)),
                Route::Upload(oid) => block_on(lfs.upload(&oid, length, S::body(bytes))),
                Route::Download(oid) => block_on(lfs.download(&oid)),
                Route::Locks => lfs.locks(),
                Route::MethodNotAllowed => Reply::empty(405),
                Route::NotFound => Reply::empty(404),
            };
            let status = tiny_http::StatusCode(reply.status);
            let header =
                |v: &str| tiny_http::Header::from_bytes("Content-Type", v).expect("a valid header");
            let _ = match reply.body {
                ReplyBody::Empty => request.respond(tiny_http::Response::empty(status)),
                ReplyBody::Json(json) => request.respond(
                    tiny_http::Response::from_data(json)
                        .with_status_code(status)
                        .with_header(header(forge_lfs::LFS_JSON)),
                ),
                ReplyBody::Object { size, body } => request.respond(tiny_http::Response::new(
                    status,
                    vec![header("application/octet-stream")],
                    S::reader(body),
                    usize::try_from(size).ok(),
                    None,
                )),
            };
        }
    });
    base
}

/// A fresh directory under the system temp dir.
fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "forge-lfs-{name}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("make a scratch dir");
    dir
}

/// Runs git in `dir` with a private HOME and no proxy for the local server.
/// `chores creds push` sets `GIT_LFS_SKIP_PUSH`, and its pre-push hook runs
/// this test: without the removal, the push here would upload nothing.
fn git(home: &Path, dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_LFS_SKIP_PUSH")
        .env("NO_PROXY", "127.0.0.1,localhost")
        .env("no_proxy", "127.0.0.1,localhost")
        .envs(env.iter().copied())
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?} failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

/// Deterministic bytes that don't compress, so nothing is special-cased.
fn noise(len: usize, seed: u64) -> Vec<u8> {
    let mut x = seed | 1;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 32) as u8
        })
        .collect()
}

fn git_lfs_installed() -> bool {
    Command::new("git")
        .args(["lfs", "version"])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Pushes a commit with a 3 MB LFS file through `base`, then clones without
/// LFS bytes and fetches them back with `git lfs fetch`.
fn round_trip(base: &str, seed: u64) -> Oid {
    let root = scratch("git");
    let home = root.join("home");
    std::fs::create_dir_all(&home).expect("make HOME");
    let remote = root.join("remote.git");
    let work = root.join("work");
    let clone = root.join("clone");
    std::fs::create_dir_all(&work).expect("make the work tree");

    git(
        &home,
        &root,
        &["init", "--bare", "-q", "-b", "main", "remote.git"],
        &[],
    );
    git(&home, &work, &["init", "-q", "-b", "main"], &[]);
    git(&home, &work, &["config", "user.name", "Claude"], &[]);
    git(
        &home,
        &work,
        &["config", "user.email", "noreply@anthropic.com"],
        &[],
    );
    git(&home, &work, &["lfs", "install", "--local"], &[]);
    std::fs::write(
        work.join(".lfsconfig"),
        format!("[lfs]\n\turl = {base}\n\tlocksverify = false\n"),
    )
    .expect("write .lfsconfig");
    git(&home, &work, &["lfs", "track", "*.bin"], &[]);
    let bytes = noise(3 * 1024 * 1024, seed);
    let oid = Oid::of(&bytes);
    std::fs::write(work.join("book.bin"), &bytes).expect("write the big file");
    git(&home, &work, &["add", "."], &[]);
    git(&home, &work, &["commit", "-q", "-m", "Add a big file"], &[]);
    let pointer = git(&home, &work, &["show", "HEAD:book.bin"], &[]);
    assert!(
        String::from_utf8_lossy(&pointer.stdout).contains(oid.as_str()),
        "git stored a pointer, not the bytes"
    );
    let remote_url = remote.to_string_lossy().into_owned();
    git(&home, &work, &["remote", "add", "origin", &remote_url], &[]);
    git(&home, &work, &["push", "-q", "origin", "main"], &[]);

    git(
        &home,
        &root,
        &["clone", "-q", &remote_url, "clone"],
        &[("GIT_LFS_SKIP_SMUDGE", "1")],
    );
    git(&home, &clone, &["lfs", "install", "--local"], &[]);
    let before = std::fs::read(clone.join("book.bin")).expect("read the pointer");
    assert!(before.len() < 200, "the clone starts with only the pointer");
    git(&home, &clone, &["lfs", "fetch", "origin", "main"], &[]);
    git(&home, &clone, &["lfs", "checkout"], &[]);
    let after = std::fs::read(clone.join("book.bin")).expect("read the fetched file");
    assert!(
        after == bytes,
        "git lfs fetch brought back the same bytes ({} bytes)",
        after.len()
    );
    let _ = std::fs::remove_dir_all(&root);
    oid
}

#[test]
fn memory_store_round_trip() {
    if !git_lfs_installed() {
        eprintln!("skipped: git lfs is not installed");
        return;
    }
    let limits = Limits::committed().expect("lfs.toml parses");
    let base = serve(Lfs::new(MemoryStore::new(), limits));
    round_trip(&base, 1);
}

#[cfg(feature = "ureq")]
mod garage {
    use super::*;
    use forge_lfs::PutError;
    use forge_lfs::s3::ureq_transport::UreqTransport;
    use forge_lfs::s3::{Credentials, S3Config, S3Store};

    /// Garage v2.1.0, pinned by digest (IMG-002).
    const GARAGE_IMAGE: &str = "dxflrs/garage:v2.1.0@sha256:4c9b34c113e61358466e83fd6e7d66e6d18657ede14b776eb78a93ee8da7cf6a";

    /// A Garage container, removed when dropped.
    struct Garage {
        name: String,
    }

    impl Drop for Garage {
        fn drop(&mut self) {
            let _ = Command::new("docker")
                .args(["rm", "-f", &self.name])
                .output();
        }
    }

    impl Garage {
        fn exec(&self, args: &[&str]) -> Result<String, String> {
            let output = Command::new("docker")
                .args(["exec", &self.name, "/garage"])
                .args(args)
                .output()
                .map_err(|e| e.to_string())?;
            if output.status.success() {
                Ok(String::from_utf8_lossy(&output.stdout).into_owned())
            } else {
                Err(String::from_utf8_lossy(&output.stderr).into_owned())
            }
        }

        /// Starts Garage with one node, a bucket and a key that can use it.
        fn start(dir: &Path) -> (Self, S3Config) {
            let config = dir.join("garage.toml");
            std::fs::write(
                &config,
                "metadata_dir = \"/tmp/meta\"\ndata_dir = \"/tmp/data\"\ndb_engine = \"sqlite\"\n\
             replication_factor = 1\nrpc_bind_addr = \"0.0.0.0:3901\"\n\
             rpc_public_addr = \"127.0.0.1:3901\"\n\
             rpc_secret = \"4f2a9c3e1b7d6a5f0e8c2b4d6f1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e0b2d4f6a\"\n\
             [s3_api]\ns3_region = \"garage\"\napi_bind_addr = \"0.0.0.0:3900\"\n",
            )
            .expect("write garage.toml");
            let name = format!("forge-lfs-garage-{}", std::process::id());
            let mount = format!("{}:/etc/garage.toml:ro", config.display());
            let run = Command::new("docker")
                .args([
                    "run",
                    "-d",
                    "--name",
                    &name,
                    "-p",
                    "127.0.0.1::3900",
                    "-v",
                    &mount,
                ])
                .arg(GARAGE_IMAGE)
                .output()
                .expect("run docker");
            assert!(
                run.status.success(),
                "docker run failed: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            let garage = Self { name };

            let deadline = Instant::now() + Duration::from_secs(60);
            let node = loop {
                match garage.exec(&["node", "id", "-q"]) {
                    Ok(id) if !id.trim().is_empty() => {
                        break id.trim().split('@').next().unwrap_or_default().to_owned();
                    }
                    _ if Instant::now() < deadline => thread::sleep(Duration::from_millis(500)),
                    other => panic!("Garage did not start: {other:?}"),
                }
            };
            let step = |args: &[&str]| {
                garage
                    .exec(args)
                    .unwrap_or_else(|e| panic!("garage {args:?}: {e}"))
            };
            step(&["layout", "assign", "-z", "dc1", "-c", "1G", &node]);
            step(&["layout", "apply", "--version", "1"]);
            step(&["bucket", "create", "jhr-os-l-lfs"]);
            let key = step(&["key", "create", "forge-lfs-test"]);
            step(&[
                "bucket",
                "allow",
                "--read",
                "--write",
                "jhr-os-l-lfs",
                "--key",
                "forge-lfs-test",
            ]);
            let field = |label: &str| {
                key.lines()
                    .find_map(|l| l.strip_prefix(label))
                    .map(|v| v.trim().to_owned())
                    .unwrap_or_else(|| panic!("no {label} in:\n{key}"))
            };
            let port = Command::new("docker")
                .args(["port", &garage.name, "3900"])
                .output()
                .expect("docker port");
            let port = String::from_utf8_lossy(&port.stdout).trim().to_owned();
            let config = S3Config {
                endpoint: format!("http://{port}"),
                bucket: "jhr-os-l-lfs".to_owned(),
                region: "garage".to_owned(),
                credentials: Credentials {
                    access_key_id: field("Key ID:"),
                    secret_access_key: field("Secret key:"),
                },
            };
            (garage, config)
        }
    }

    #[test]
    #[ignore = "needs Docker; run with `mise run test:garage`"]
    fn garage_round_trip() {
        assert!(git_lfs_installed(), "git lfs must be installed");
        let dir = scratch("garage");
        let (_garage, config) = Garage::start(&dir);
        let store = S3Store::new(config, UreqTransport::new()).expect("a valid S3 config");

        // Garage itself refuses bytes that don't hash to the object ID.
        let claimed = Oid::of(b"hello");
        let bad: Reader = Box::new(Cursor::new(b"jello".to_vec()));
        assert_eq!(
            block_on(store.put(&claimed, 5, bad)),
            Err(PutError::HashMismatch)
        );
        assert_eq!(block_on(store.stat(&claimed)), Ok(None));
        assert_eq!(block_on(store.used_bytes()), Ok(0));

        let limits = Limits::committed().expect("lfs.toml parses");
        let base = serve(Lfs::new(store, limits));
        round_trip(&base, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
