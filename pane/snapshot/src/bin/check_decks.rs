//! `check_decks DIR [HEADERS]`: fail when a review deck built into `DIR` has
//! a script that pane's `_headers` doesn't allow (see `pane_snapshot::decks`).
//! `HEADERS` defaults to this checkout's `pane/web/public/_headers`.

use std::path::Path;
use std::process::ExitCode;

use pane_snapshot::decks;

const HEADERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/public/_headers");

fn run() -> Result<usize, String> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: check_decks DIR [HEADERS]")?;
    let file = args.next().unwrap_or_else(|| HEADERS.to_owned());
    let headers = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
    decks::check(Path::new(&dir), &headers)
}

fn main() -> ExitCode {
    match run() {
        Ok(decks) => {
            println!("check_decks: {decks} decks run only Marp's own scripts");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("check_decks: {e}");
            ExitCode::FAILURE
        }
    }
}
