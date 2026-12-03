//! `jimhillr_model concepts [--write | --check]`: prints, writes or checks
//! `jimhillr/docs/concepts.md`. Run from anywhere in the repo.

use std::path::PathBuf;
use std::process::ExitCode;

fn repo_root() -> PathBuf {
    // The crate is jimhillr/model, two folders below the root.
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let page = jimhillr_model::concepts_page();
    let path = repo_root().join(jimhillr_model::CONCEPTS_PATH);
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["concepts"] => {
            print!("{page}");
            ExitCode::SUCCESS
        }
        ["concepts", "--write"] => match std::fs::write(&path, page) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("can't write {}: {e}", path.display());
                ExitCode::FAILURE
            }
        },
        ["concepts", "--check"] => {
            if std::fs::read_to_string(&path).is_ok_and(|now| now == page) {
                ExitCode::SUCCESS
            } else {
                eprintln!(
                    "{} is stale: run `cargo run -p jimhillr_model -- concepts --write`",
                    jimhillr_model::CONCEPTS_PATH
                );
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!("usage: jimhillr_model concepts [--write | --check]");
            ExitCode::from(2)
        }
    }
}
