//! `av4-parity`: makes a plan, rehearses it, and compares two results
//! folders.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use av4_parity::plan::{self, Size};
use av4_parity::rehearsal::{Fault, Rehearsal};
use av4_parity::{compare, disk, run};

const USAGE: &str = "\
av4-parity plan <seed> <plan.jsonl> [--full]
    Make the plan for a seed. Without --full it is a short smoke plan.
av4-parity shrink <plan.jsonl> <step> <shorter plan.jsonl>
    Cut a plan down to what the difference reported at a step depends on.
av4-parity rehearse <plan.jsonl> <results folder>
    Play a plan with no program, to see what a results folder holds.
av4-parity map <AV4.exe> <map folder>
    Windows only. Start the program and write down every window as it is.
av4-parity run <AV4.exe> <database file> <plan.jsonl> <results folder>
    Windows only. Play a plan on the program. The database file must be
    a new, empty one made for the run, and the one the program opens.
av4-parity compare <first results> <second results> [report.md] [pictures.html]
    List what differs between two runs of the same plan.
    Ends with status 1 when anything differs.";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match command(&words) {
        Ok(same) => {
            if same {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

/// Runs one command. `Ok(false)` means it ran and found differences.
fn command(words: &[&str]) -> Result<bool, String> {
    let fail = |error: &dyn std::fmt::Display| error.to_string();
    match words {
        ["plan", seed, file, rest @ ..] => {
            let seed: u64 = seed
                .parse()
                .map_err(|_| format!("{seed} is not a seed number"))?;
            let size = if rest.contains(&"--full") {
                Size::FULL
            } else {
                Size::SMOKE
            };
            let steps = plan::generate(seed, size);
            let text = plan::to_text(&steps).map_err(|error| fail(&error))?;
            disk::write(Path::new(file), text.as_bytes()).map_err(|error| fail(&error))?;
            let unpressed = plan::coverage(&steps)
                .values()
                .filter(|&&count| count == 0)
                .count();
            println!(
                "{} steps, plan {}, {unpressed} pressable targets never pressed",
                steps.len(),
                run::fingerprint(&text)
            );
            Ok(true)
        }
        ["shrink", file, step, shorter] => {
            let at: u32 = step
                .parse()
                .map_err(|_| format!("{step} is not a step number"))?;
            let text = disk::read_text(Path::new(file)).map_err(|error| fail(&error))?;
            let steps = plan::from_text(&text).map_err(|error| fail(&error))?;
            let short = plan::shrink(&steps, at);
            let text = plan::to_text(&short).map_err(|error| fail(&error))?;
            disk::write(Path::new(shorter), text.as_bytes()).map_err(|error| fail(&error))?;
            println!(
                "{} steps cut to {}, plan {}",
                steps.len(),
                short.len(),
                run::fingerprint(&text)
            );
            Ok(true)
        }
        ["rehearse", file, folder] => {
            let text = disk::read_text(Path::new(file)).map_err(|error| fail(&error))?;
            let steps = plan::from_text(&text).map_err(|error| fail(&error))?;
            let folder = PathBuf::from(folder);
            let database = folder.join("rehearsal.av4db");
            disk::remove(&database).map_err(|error| fail(&error))?;
            disk::write(
                &folder.join("README.txt"),
                b"A rehearsal: no program was run.\n",
            )
            .map_err(|error| fail(&error))?;
            let mut driver = Rehearsal::new("0.0.0", &database, Fault::None);
            let done = run::play(&steps, &mut driver, &folder).map_err(|error| fail(&error))?;
            println!(
                "{} of {} steps played, {} could not be done",
                done.played, done.steps, done.could_not
            );
            Ok(true)
        }
        ["compare", first, second, rest @ ..] => {
            let (first, second) = (Path::new(first), Path::new(second));
            let comparison = compare::compare(first, second).map_err(|error| fail(&error))?;
            let report = comparison.report();
            match rest.first() {
                Some(file) => {
                    disk::write(Path::new(file), report.as_bytes()).map_err(|error| fail(&error))?
                }
                None => print!("{report}"),
            }
            if let Some(file) = rest.get(1) {
                let page = compare::pictures_page(first, second).map_err(|error| fail(&error))?;
                disk::write(Path::new(file), page.as_bytes()).map_err(|error| fail(&error))?;
            }
            Ok(comparison.same())
        }
        ["map", program, folder] => on_windows::map(Path::new(program), Path::new(folder)),
        ["run", program, database, file, folder] => {
            let text = disk::read_text(Path::new(file)).map_err(|error| fail(&error))?;
            let steps = plan::from_text(&text).map_err(|error| fail(&error))?;
            on_windows::run(
                Path::new(program),
                Path::new(database),
                &steps,
                Path::new(folder),
            )
        }
        _ => Err(USAGE.to_owned()),
    }
}

#[cfg(windows)]
mod on_windows {
    use std::path::Path;

    use av4_parity::classic::Classic;
    use av4_parity::plan::Step;
    use av4_parity::run;

    pub fn map(program: &Path, folder: &Path) -> Result<bool, String> {
        let mut driver =
            Classic::start(program, Path::new("")).map_err(|error| error.to_string())?;
        driver.map(folder).map_err(|error| error.to_string())?;
        println!("every window is written down in {}", folder.display());
        Ok(true)
    }

    pub fn run(
        program: &Path,
        database: &Path,
        steps: &[Step],
        folder: &Path,
    ) -> Result<bool, String> {
        let mut driver = Classic::start(program, database).map_err(|error| error.to_string())?;
        let done = run::play(steps, &mut driver, folder).map_err(|error| error.to_string())?;
        println!(
            "{} of {} steps played, {} could not be done",
            done.played, done.steps, done.could_not
        );
        if let Some(why) = &done.stopped {
            println!("stopped {why}");
        }
        Ok(done.stopped.is_none())
    }
}

#[cfg(not(windows))]
mod on_windows {
    use std::path::Path;

    use av4_parity::plan::Step;

    const ONLY_WINDOWS: &str = "this command drives the real program, which runs only on Windows";

    pub fn map(_: &Path, _: &Path) -> Result<bool, String> {
        Err(ONLY_WINDOWS.to_owned())
    }

    pub fn run(_: &Path, _: &Path, _: &[Step], _: &Path) -> Result<bool, String> {
        Err(ONLY_WINDOWS.to_owned())
    }
}
