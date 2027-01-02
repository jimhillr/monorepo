//! `chores screenshots`: before and after screenshots for a PR that
//! changes what users see (Jim, 2026-12-09: "include screenshots anytime we
//! are changing user interfaces in the PR descriptions"). `capture` takes
//! them with headless Chrome, `publish` stores them with the PR and prints
//! the `## Screenshots` section for `chores pr-body --screenshots`. Rules
//! under "Screenshots" in `standards/docs/pull-requests.md`.

pub mod capture;
pub mod publish;
pub mod ui;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use capture::{Shot, State};

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Debug, clap::Subcommand)]
pub enum Action {
    /// Screenshot one page at phone and desktop sizes: the `--after` URL
    /// (the branch, served locally) and, with `--before`, the same page
    /// without the change (the live site or a `main` build).
    Capture {
        /// A short lowercase name for the page, such as `home`.
        #[arg(long)]
        page: String,
        /// The page with the change.
        #[arg(long)]
        after: String,
        /// The page without the change.
        #[arg(long)]
        before: Option<String>,
        /// Where the PNG files go.
        #[arg(long, default_value_os_t = default_dir())]
        dir: PathBuf,
        /// `phone`, `desktop` or both, comma-separated.
        #[arg(long, default_value = "phone,desktop")]
        viewports: String,
        /// Device pixels per CSS pixel.
        #[arg(long, default_value_t = 2)]
        scale: u32,
        /// Milliseconds of virtual time for scripts to render first.
        #[arg(long, default_value_t = 5000)]
        wait_ms: u32,
        /// The Chrome binary (default `$CHROME`, then Chrome on `PATH`).
        #[arg(long)]
        chrome: Option<PathBuf>,
    },
    /// Store the captured screenshots with the PR (a commit that adds them
    /// and one that takes them back out, so they never reach main) and
    /// print the Screenshots section. Push the branch afterwards.
    Publish {
        #[arg(long, default_value_os_t = default_dir())]
        dir: PathBuf,
        /// The remote the PR is on, for the image links.
        #[arg(long, default_value = "origin")]
        remote: String,
        /// Also write the section to this file.
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn default_dir() -> PathBuf {
    std::env::temp_dir().join("jimhillr-screenshots")
}

fn capture(args: &Action) -> Result<()> {
    let Action::Capture {
        page,
        after,
        before,
        dir,
        viewports,
        scale,
        wait_ms,
        chrome,
    } = args
    else {
        return Ok(());
    };
    capture::check_page(page)?;
    let viewports = capture::viewports(viewports)?;
    let chrome = capture::find_chrome(chrome.as_deref())?;
    let shot = Shot {
        chrome: &chrome,
        dir,
        page,
        scale: *scale,
        wait_ms: *wait_ms,
    };
    let mut files = capture::capture(&shot, after, State::After, &viewports)?;
    if let Some(url) = before {
        files.extend(capture::capture(&shot, url, State::Before, &viewports)?);
    }
    for f in files {
        println!("{}", f.display());
    }
    Ok(())
}

fn publish(root: &Path, dir: &Path, remote: &str, out: Option<&Path>) -> Result<()> {
    let url = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["remote", "get-url", remote])
        .output()
        .context("running git remote")?;
    let url = String::from_utf8_lossy(&url.stdout);
    let forge = if publish::is_relay(&url, &crate::creds::secrets_url()) {
        publish::behind_relay(
            crate::relay::forge_of(&crate::creds::current_branch(root)?).as_deref(),
        )
    } else {
        publish::forge(&url)
    };
    let forge =
        forge.with_context(|| format!("can't tell the forge from remote {remote:?} ({url:?})"))?;
    let shots = publish::shots_in(dir)?;
    let commit = publish::commit_shots(root, dir, &shots)?;
    let section = publish::render(&shots, |file| {
        forge.image_url(&commit, &format!("{}/{file}", publish::SHOTS_DIR))
    });
    if let Some(out) = out {
        std::fs::write(out, &section).with_context(|| format!("writing {}", out.display()))?;
    }
    print!("{section}");
    eprintln!(
        "Screenshots stored at {commit}; push the branch, then pass the table to \
         `chores pr-body --screenshots`."
    );
    Ok(())
}

pub fn run(root: &Path, args: &Args) -> Result<()> {
    match &args.action {
        a @ Action::Capture { .. } => capture(a),
        Action::Publish { dir, remote, out } => publish(root, dir, remote, out.as_deref()),
    }
}
