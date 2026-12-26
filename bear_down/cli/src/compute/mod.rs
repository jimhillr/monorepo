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
//! for `POST /injuries`, its injury reports (`injuries.rs`). `POST
//! /standings` answers the standings page and the season's finals
//! (`standings.rs`).
//!
//! Usage: `bear_down compute serve [--listen <addr:port>] [--games <path or
//! URL>] [--simulations <n>] [--injuries <path or URL>]`.

mod answer;
mod http;
mod injuries;
mod standings;

use anyhow::{Context, bail};

/// Where the Container listens unless told otherwise: every interface,
/// because its Durable Object reaches it from outside the instance.
pub const LISTEN: &str = "0.0.0.0:8080";

const USAGE: &str = "usage: bear_down compute serve [--listen <addr:port>] [--games <path or URL>] [--simulations <n>] [--injuries <path or URL>]";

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
    };
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--listen" => parsed.listen = value()?,
            "--games" => parsed.games = value()?,
            "--injuries" => parsed.injuries = Some(value()?),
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
    use super::*;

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
                "i.csv"
            ]),
            Ok(Args {
                listen: "127.0.0.1:0".to_string(),
                games: "g.csv".to_string(),
                simulations: Some(500),
                injuries: Some("i.csv".to_string()),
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
