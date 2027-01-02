//! `bear_down compute serve`: the odds Container's one program (decision
//! 0019 point 7, seat b; plan `docs/plans/2026-12-odds-compute-on-final.md`).
//!
//! It listens on one port and answers `POST /compute` for the live
//! Worker's `Oddsmaker` Durable Object, which is the only thing that can
//! reach it. A request names the inputs key D1 holds as current and the
//! games the live feed saw go final:
//!
//! ```json
//! {"current": "<32 hex digits or null>", "pending": ["2026_15_GB_CHI"]}
//! ```
//!
//! It downloads `games.csv` from nflverse, works out the inputs key
//! (`crate::inputs`), and answers:
//!
//! ```json
//! {"key": "...", "scored": ["2026_15_GB_CHI"], "waiting": [], "guides": null}
//! ```
//!
//! `scored` lists the pending games `games.csv` now has a score for, and
//! `waiting` the ones it doesn't (yet). `guides` is `null` when the key is
//! the current one (nothing new to compute, decision 0019 point 1), and
//! otherwise all 32 teams' guides, each in the shape of `teams/<team>.json`,
//! from one simulation: the same guides the release step builds for the
//! same code, so `Oddsmaker` writes them to D1 as
//! [`bear_down_core::odds::Computation`] rows.
//!
//! It also serves `/livez`, `/readyz`, `/startupz`, `/healthz`, `/infoz`
//! and `/version.json`, like every deployed thing. It holds no secret and
//! no fan data, and its only outbound calls are nflverse's `games.csv` and,
//! for `POST /injuries`, its injury reports (`injuries.rs`), and for `POST
//! /stats`, its stats. `POST /standings` answers the standings page and the
//! season's finals (`standings.rs`), and `POST /stats` and `POST /matchups`
//! every page of theirs (`pages.rs`).
//!
//! Usage: `bear_down compute serve [--listen <addr:port>] [--games <path or
//! URL>] [--simulations <n>] [--injuries <path or URL>] [--team-stats <path
//! or URL>] [--player-stats <path or URL>]`.

mod answer;
mod http;
mod injuries;
mod pages;
mod standings;

use anyhow::{Context, bail};

/// Where the Container listens unless told otherwise: every interface,
/// because its Durable Object reaches it from outside the instance.
pub const LISTEN: &str = "0.0.0.0:8080";

const USAGE: &str = "usage: bear_down compute serve [--listen <addr:port>] [--games <path or URL>] [--simulations <n>] [--injuries <path or URL>] [--team-stats <path or URL>] [--player-stats <path or URL>]";

/// The `compute` subcommand's options.
#[derive(Debug, Clone, PartialEq)]
pub struct Args {
    /// The address and port to listen on.
    pub listen: String,
    /// A local path or an http(s) URL for `games.csv`, read on every request.
    pub games: String,
    /// How many seasons to simulate; `None` is the weekly default, which is
    /// what the release step uses, so the keys agree.
    pub simulations: Option<u32>,
    /// A local path or an http(s) URL for nflverse's injuries file, read on
    /// every `POST /injuries`; the season's release file when `None`.
    pub injuries: Option<String>,
    /// The same for its team and player stats, read on every `POST /stats`.
    pub team_stats: Option<String>,
    pub player_stats: Option<String>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut args = args.into_iter();
    match args.next().as_deref() {
        Some("serve") => {}
        Some(other) => bail!("unknown compute command {other:?}\n{USAGE}"),
        None => bail!(USAGE),
    }
    let mut parsed = Args {
        listen: LISTEN.to_string(),
        games: crate::GAMES_URL.to_string(),
        simulations: None,
        injuries: None,
        team_stats: None,
        player_stats: None,
    };
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--listen" => parsed.listen = value()?,
            "--games" => parsed.games = value()?,
            "--injuries" => parsed.injuries = Some(value()?),
            "--team-stats" => parsed.team_stats = Some(value()?),
            "--player-stats" => parsed.player_stats = Some(value()?),
            "--simulations" => {
                let text = value()?;
                let count: u32 = text
                    .parse()
                    .with_context(|| format!("--simulations {text:?} is not a whole number"))?;
                if count == 0 {
                    bail!("--simulations must be at least 1");
                }
                parsed.simulations = Some(count);
            }
            other => bail!("unknown argument {other:?}\n{USAGE}"),
        }
    }
    Ok(parsed)
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    let listener = std::net::TcpListener::bind(&args.listen)
        .with_context(|| format!("couldn't listen on {}", args.listen))?;
    eprintln!("bear_down: compute listening on {}", listener.local_addr()?);
    http::serve(listener, args)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    use super::*;

    /// The folders of every crate `manifest` names by path, and of every
    /// crate those name, leaving out the ones `Cargo.lock` doesn't hold: an
    /// optional crate nobody turns on, which Cargo never reads.
    fn crates_named_by_path(manifest: &Path, found: &mut BTreeSet<PathBuf>) -> anyhow::Result<()> {
        let folder = manifest.parent().context("a manifest is in a folder")?;
        let text = std::fs::read_to_string(manifest)?;
        let name = text.lines().find(|line| line.starts_with("name = "));
        let used = name.is_none_or(|name| {
            let lock = include_str!("../../../Cargo.lock");
            lock.lines().any(|line| line == name)
        });
        if !used || !found.insert(folder.to_path_buf()) {
            return Ok(());
        }
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let path = line
                .split_once("path = \"")
                .and_then(|(_, rest)| rest.split_once('"'));
            let Some((path, _)) = path else { continue };
            // A `[[bin]]` or `[lib]` names a file by path, not a crate.
            if let Ok(named) = folder.join(path).join("Cargo.toml").canonicalize() {
                crates_named_by_path(&named, found)?;
            }
        }
        Ok(())
    }

    /// Cargo reads the manifest of every crate in the workspace, whichever
    /// one it builds, so the container's build fails when one is left out
    /// (it did on 2026-12-28, for the admin page's sign-in crate).
    #[test]
    fn the_containers_build_gets_every_folder_the_workspace_reads() -> anyhow::Result<()> {
        let bear_down = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .canonicalize()?;
        let root = bear_down.parent().context("the repository's root")?;
        let mut found = BTreeSet::new();
        crates_named_by_path(&bear_down.join("Cargo.toml"), &mut found)?;
        let workspace = std::fs::read_to_string(bear_down.join("Cargo.toml"))?;
        let members = workspace
            .lines()
            .find_map(|line| line.strip_prefix("members = "))
            .context("the workspace's members on one line")?;
        for member in members.split('"').skip(1).step_by(2) {
            crates_named_by_path(&bear_down.join(member).join("Cargo.toml"), &mut found)?;
        }
        let needed: BTreeSet<&str> = found
            .iter()
            .filter_map(|folder| folder.strip_prefix(root).ok()?.iter().next()?.to_str())
            .collect();
        assert!(needed.contains("design_system"), "{needed:?}");
        let sent: BTreeSet<&str> = include_str!("../../Dockerfile.dockerignore")
            .lines()
            .filter_map(|line| line.strip_prefix('!'))
            .collect();
        let missing: Vec<_> = needed.difference(&sent).collect();
        assert!(
            missing.is_empty(),
            "add to Dockerfile.dockerignore: {missing:?}"
        );
        Ok(())
    }

    fn args(list: &[&str]) -> Result<Args, String> {
        parse_args(list.iter().map(|arg| arg.to_string())).map_err(|error| format!("{error:#}"))
    }

    #[test]
    fn serve_defaults_to_nflverse_on_port_8080() {
        assert_eq!(
            args(&["serve"]),
            Ok(Args {
                listen: LISTEN.to_string(),
                games: crate::GAMES_URL.to_string(),
                simulations: None,
                injuries: None,
                team_stats: None,
                player_stats: None,
            })
        );
    }

    #[test]
    fn options_override_the_defaults() {
        assert_eq!(
            args(&[
                "serve",
                "--listen",
                "127.0.0.1:0",
                "--games",
                "g.csv",
                "--simulations",
                "500",
                "--injuries",
                "i.csv",
                "--team-stats",
                "t.csv",
                "--player-stats",
                "p.csv"
            ]),
            Ok(Args {
                listen: "127.0.0.1:0".to_string(),
                games: "g.csv".to_string(),
                simulations: Some(500),
                injuries: Some("i.csv".to_string()),
                team_stats: Some("t.csv".to_string()),
                player_stats: Some("p.csv".to_string()),
            })
        );
    }

    #[test]
    fn bad_arguments_are_errors() {
        assert!(args(&[]).is_err());
        assert!(args(&["run"]).is_err());
        assert!(args(&["serve", "--listen"]).is_err());
        assert!(args(&["serve", "--simulations", "0"]).is_err());
        assert!(args(&["serve", "--simulations", "lots"]).is_err());
        assert!(args(&["serve", "--verbose"]).is_err());
    }
}
