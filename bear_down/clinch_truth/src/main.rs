//! `clinch-truth <check> [year...]`: see [`bear_down_clinch_truth::run`].

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let print = &mut |line: String| println!("{line}");
    match bear_down_clinch_truth::run::run(&args, print) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("clinch-truth: {error}");
            ExitCode::from(2)
        }
    }
}
