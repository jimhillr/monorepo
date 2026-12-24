//! `split_check <wasm>`: fails when two texts in the linker's file overlap,
//! which the wasm splitter would blank (`src/split.rs`). Release runs it
//! after `dx bundle`, so such a build never reaches the site.

use std::process::ExitCode;
use std::{env, fs};

use blue_eel_cloudflare::split;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [path] = args.as_slice() else {
        eprintln!("usage: split_check <wasm>");
        return ExitCode::FAILURE;
    };
    match check(path) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(n) => {
            eprintln!(
                "split_check: {n} texts in {path} are stored inside another, so splitting would blank them (../blue_eel/build.rs keeps them apart)"
            );
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("split_check: {path}: {e}");
            ExitCode::FAILURE
        }
    }
}

fn check(path: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let overlaps = split::overlaps(split::texts(&fs::read(path)?)?);
    for (text, inside) in overlaps.iter().take(5) {
        eprintln!("split_check: {} is inside {}", text.name, inside.name);
    }
    Ok(overlaps.len())
}
