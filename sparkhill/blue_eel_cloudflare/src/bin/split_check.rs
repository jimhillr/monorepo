//! `split_check <wasm>`: fails when two texts in the linker's file overlap,
//! which the wasm splitter would blank (`src/split.rs`), or when it would put
//! a part back into the main file (`src/pulled_in.rs`). Release runs it after
//! `dx bundle`, so such a build never reaches the site.

use std::process::ExitCode;
use std::{env, fs};

use blue_eel_cloudflare::{pulled_in, split};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [path] = args.as_slice() else {
        eprintln!("usage: split_check <wasm>");
        return ExitCode::FAILURE;
    };
    match check(path) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("split_check: {path}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Whether `path` can be split, saying what is wrong when it can't.
fn check(path: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let wasm = fs::read(path)?;
    let overlaps = split::overlaps(split::texts(&wasm)?);
    for (text, inside) in overlaps.iter().take(5) {
        eprintln!("split_check: {} is inside {}", text.name, inside.name);
    }
    if !overlaps.is_empty() {
        eprintln!(
            "split_check: {} texts in {path} are stored inside another, so splitting would blank them (../blue_eel/build.rs keeps them apart)",
            overlaps.len()
        );
    }
    let parts = pulled_in::pulled_in(&wasm)?;
    for part in &parts {
        eprintln!(
            "split_check: splitting {path} would put {part} back into a first visit (add imports to ../blue_eel/src/low_numbers.rs)"
        );
    }
    Ok(overlaps.is_empty() && parts.is_empty())
}
