//! Runs the restore trial (README.md) and deletes the databases it made,
//! whatever happened. Runs in the deploy step on `main`, the only place the
//! deploy token is.

mod tools;

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    process::ExitCode,
    thread::sleep,
    time::{Duration, Instant},
};

use restore_trial::{
    answers::{field, megabytes, notice, rows, tail},
    data::{DAMAGE, SCHEMA, SIZES, Size, check, grow},
    names::{database_name, is_throwaway, listed},
};

type Res<T> = Result<T, String>;

/// The account's budget of databases (`d1_databases` in
/// standards/radar/limits.toml).
const DATABASES: usize = 10;
/// The job is stopped at 90 minutes, which would leave the databases
/// behind, so the trial gives up long before.
const TIME: Duration = Duration::from_secs(60 * 60);
/// The longest one export, load or restore may take.
const LONG: Duration = Duration::from_secs(20 * 60);
const SHORT: Duration = Duration::from_secs(2 * 60);
/// A restore is to a time, to the minute, so the time restored to has this
/// much quiet before and after it.
const QUIET_BEFORE: Duration = Duration::from_secs(30);
const QUIET_AFTER: Duration = Duration::from_secs(65);
const EXPORT: &str = ".trial-export.sql";

/// A database this run made. Nothing else is ever deleted.
struct Made {
    name: String,
    id: String,
}

struct Trial {
    live: String,
    copy: String,
    made: Vec<Made>,
    start: Instant,
    /// When `live` was made.
    born: Option<Instant>,
}

/// What a size's drill leaves for the questions about history.
struct Drill {
    good_bookmark: String,
    good_at: String,
    damaged_bookmark: String,
    damaged_at: String,
    good: String,
    damaged: String,
}

fn say(title: &str, lines: &[String]) {
    println!("{}", notice(title, &lines.join("\n")));
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "NO" }
}

/// A time with no writes around it.
fn quiet_time() -> Res<String> {
    sleep(QUIET_BEFORE);
    let t = tools::run(SHORT, "date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"])?;
    sleep(QUIET_AFTER);
    Ok(t.trim().to_string())
}

/// Every database in the account, name and ID.
fn databases() -> Res<Vec<(String, String)>> {
    let json = tools::run(SHORT, "wrangler", &["d1", "list", "--json"])?;
    listed(&json).ok_or_else(|| "can't read the list of databases".into())
}

impl Trial {
    fn new() -> Res<Self> {
        let toml = tools::read("wrangler.toml")?;
        let name = |binding| {
            database_name(&toml, binding)
                .filter(|n| is_throwaway(n))
                .map(str::to_string)
                .ok_or_else(|| format!("{binding} in wrangler.toml is not an s1 database"))
        };
        Ok(Self {
            live: name("LIVE")?,
            copy: name("COPY")?,
            made: Vec::new(),
            start: Instant::now(),
            born: None,
        })
    }

    /// Runs `wrangler d1`, within what is left of the trial's hour.
    fn d1(&self, limit: Duration, args: &[&str]) -> Res<String> {
        let left = TIME.saturating_sub(self.start.elapsed());
        if left.is_zero() {
            return Err("the trial's hour is up".into());
        }
        tools::run(limit.min(left), "wrangler", &[&["d1"], args].concat())
    }

    /// Like `d1`, for a call that is safe to send again.
    fn retry(&self, args: &[&str]) -> Res<String> {
        self.retry_timed(SHORT, args).map(|(out, _)| out)
    }

    /// Also gives the seconds the try that worked took.
    fn retry_timed(&self, limit: Duration, args: &[&str]) -> Res<(String, f32)> {
        let mut last = String::new();
        for wait in [0, 5, 20] {
            sleep(Duration::from_secs(wait));
            let from = Instant::now();
            match self.d1(limit, args) {
                Ok(out) => return Ok((out, from.elapsed().as_secs_f32())),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn sql(&self, db: &str, sql: &str) -> Res<String> {
        self.d1(
            SHORT,
            &["execute", db, "--remote", "--json", "--command", sql],
        )
    }

    /// What a database holds: the same text means the same data.
    fn holds(&self, db: &str, size: Size) -> Res<String> {
        let sql = check(size.rows);
        let json = self.retry(&["execute", db, "--remote", "--json", "--command", &sql])?;
        rows(&json).ok_or_else(|| format!("the check of {db} gave no rows"))
    }

    fn bookmark(&self) -> Res<String> {
        let json = self.retry(&["time-travel", "info", &self.live, "--json"])?;
        field(&json, "bookmark").ok_or_else(|| "no bookmark given".into())
    }

    /// Can Cloudflare find the restore point of a time? It is asked before
    /// each restore to a time, which starts with the same question: the
    /// first run stopped here, on an internal error (code 7500). A no is an
    /// answer, not a reason to stop.
    fn finds(&self, at: &str, lines: &mut Vec<String>) -> bool {
        let args = [
            "time-travel",
            "info",
            &self.live,
            "--timestamp",
            at,
            "--json",
        ];
        let asked = self.retry(&args);
        let age = self.born.map_or(0, |b| b.elapsed().as_secs() / 60);
        lines.push(match &asked {
            Ok(_) => format!("restore point of a time: found, on a database {age} minutes old"),
            Err(e) => format!(
                "restore point of a time: NOT found, on a database {age} minutes old, asked 3 times: {}",
                tail(e)
            ),
        });
        asked.is_ok()
    }

    /// Restores to a time, or to the bookmark of the same data when the time
    /// can't be found. Returns the bookmark that undoes it.
    fn restore_time(&self, at: &str, same: &str, lines: &mut Vec<String>) -> Res<String> {
        let (to, value) = if self.finds(at, lines) {
            ("--timestamp", at)
        } else {
            ("--bookmark", same)
        };
        let (undo, took) = self.restore(to, value)?;
        lines.push(format!("restore with {to}: {took:.0} s"));
        Ok(undo)
    }

    /// Restores `live` and returns the bookmark that undoes it and the
    /// seconds it took. `to` is `--bookmark` or `--timestamp`. Restoring
    /// to the same point twice gives the same data, so it may be sent again.
    fn restore(&self, to: &str, value: &str) -> Res<(String, f32)> {
        let args = ["time-travel", "restore", &self.live, to, value, "--json"];
        let (json, took) = self.retry_timed(LONG, &args)?;
        let undo = field(&json, "previous_bookmark").ok_or("the restore gave no bookmark")?;
        Ok((undo, took))
    }

    /// Makes both databases. Stops unless neither name exists and both fit
    /// the budget. `wrangler d1 create` refuses a name that is taken, so
    /// only a create that worked goes on the list of what may be deleted.
    fn make(&mut self) -> Res<()> {
        let before = databases()?;
        for name in [&self.live, &self.copy] {
            if before.iter().any(|(n, _)| n == name) {
                return Err(format!("{name} already exists"));
            }
        }
        if before.len() + 2 > DATABASES {
            return Err(format!(
                "{} databases already; no room for two",
                before.len()
            ));
        }
        for name in [self.live.clone(), self.copy.clone()] {
            self.d1(SHORT, &["create", &name])?;
            let id = databases()?
                .into_iter()
                .find_map(|(n, id)| (n == name).then_some(id))
                .ok_or_else(|| format!("made {name} but it isn't listed"))?;
            self.made.push(Made { name, id });
            self.born.get_or_insert_with(Instant::now);
        }
        self.sql(&self.live, SCHEMA).map(|_| ())
    }

    /// The runbook's Copy: exports `live`, loads it into `copy`,
    /// and says whether they hold the same.
    fn copy(&self, size: Size, damaged: &str, lines: &mut Vec<String>) -> Res<()> {
        let from = Instant::now();
        let export = ["export", &self.live, "--remote", "-y", "--output", EXPORT];
        self.d1(LONG, &export)?;
        lines.push(format!(
            "export: {:.0} s, a {} MB file",
            from.elapsed().as_secs_f32(),
            tools::megabytes(EXPORT)?
        ));
        // Empty after an earlier size.
        self.sql(
            &self.copy,
            "DROP TABLE IF EXISTS people; DROP TABLE IF EXISTS visits;",
        )?;
        let from = Instant::now();
        let load = ["execute", &self.copy, "--remote", "-y", "--file", EXPORT];
        self.d1(LONG, &load)?;
        lines.push(format!(
            "load into a new database: {:.0} s; same rows, lengths and sums: {}",
            from.elapsed().as_secs_f32(),
            yes(self.holds(&self.copy, size)? == damaged)
        ));
        Ok(())
    }

    /// One size: grow, damage, copy, restore to the good time, undo the
    /// restore, then restore to the good bookmark.
    fn drill(&self, from: u32, size: Size, lines: &mut Vec<String>) -> Res<Drill> {
        for statement in grow(from, size) {
            self.retry(&[
                "execute",
                &self.live,
                "--remote",
                "--json",
                "--command",
                &statement,
            ])?;
        }
        let good = self.holds(&self.live, size)?;
        let good_bookmark = self.bookmark()?;
        let good_at = quiet_time()?;
        self.sql(&self.live, DAMAGE)?;
        let damaged = self.holds(&self.live, size)?;
        if damaged == good {
            return Err("the damage changed nothing the check can see".into());
        }
        let damaged_bookmark = self.bookmark()?;
        let damaged_at = quiet_time()?;
        let info = self.retry(&["info", &self.live, "--json"])?;
        lines.push(format!(
            "database: {} MB, {} rows",
            megabytes(&info).map_or("?".into(), |mb| mb.to_string()),
            size.rows
        ));
        // The restore is tried even when the copy fails.
        let copied = self.copy(size, &damaged, lines);
        let undo = self.restore_time(&good_at, &good_bookmark, lines)?;
        lines.push(format!(
            "good data back: {}",
            yes(self.holds(&self.live, size)? == good)
        ));
        let (_, took) = self.restore("--bookmark", &undo)?;
        lines.push(format!(
            "restore to the bookmark it returned: {took:.0} s; undone: {}",
            yes(self.holds(&self.live, size)? == damaged)
        ));
        self.restore("--bookmark", &good_bookmark)?;
        let back = self.holds(&self.live, size)? == good;
        lines.push(format!(
            "restore to a bookmark taken before two restores: good data back: {}",
            yes(back)
        ));
        if !back {
            return Err("the good data is not back, so later sizes would mean nothing".into());
        }
        copied?;
        Ok(Drill {
            good_bookmark,
            good_at,
            damaged_bookmark,
            damaged_at,
            good,
            damaged,
        })
    }

    /// Is the time between the damage and the restores still there after
    /// them? Leaves `live` on its good data.
    fn history(&self, size: Size, drill: &Drill) -> Res<()> {
        let mut lines = Vec::new();
        self.restore_time(&drill.damaged_at, &drill.damaged_bookmark, &mut lines)?;
        let damaged = self.holds(&self.live, size)? == drill.damaged;
        self.restore("--bookmark", &drill.good_bookmark)?;
        let good = self.holds(&self.live, size)? == drill.good;
        lines.push(format!(
            "from before three restores, damaged data back: {}",
            yes(damaged)
        ));
        lines.push(format!("and the good bookmark again: {}", yes(good)));
        say("History from before a restore", &lines);
        if good {
            Ok(())
        } else {
            Err("the good data did not come back".into())
        }
    }

    fn claims(&mut self) -> Res<()> {
        self.make()?;
        let mut from = 0;
        let mut first_time = None;
        for (i, size) in SIZES.into_iter().enumerate() {
            let mut lines = Vec::new();
            let drill = self.drill(from, size, &mut lines);
            say(&format!("Restore at {}", size.label), &lines);
            let drill = drill?;
            if i == 0 {
                self.history(size, &drill)?;
                first_time = Some(drill.good_at);
            }
            from = size.rows;
        }
        // The same time as the first drill's, on an older database.
        if let Some(at) = first_time {
            let mut lines = Vec::new();
            self.finds(&at, &mut lines);
            say("The first time, asked again at the end", &lines);
        }
        Ok(())
    }

    /// Deletes the databases this run made, each only while its name still
    /// has the ID it was made with, then looks again.
    fn clean_up(&self) -> Res<()> {
        let mut errors = Vec::new();
        for Made { name, id } in &self.made {
            let delete = || -> Res<()> {
                if databases()?.contains(&(name.clone(), id.clone())) {
                    tools::run(SHORT, "wrangler", &["d1", "delete", name, "-y"])?;
                }
                Ok(())
            };
            if delete().is_err() {
                sleep(Duration::from_secs(10));
                errors.extend(delete().err());
            }
        }
        let left: Vec<String> = databases()?
            .into_iter()
            .map(|(name, _)| name)
            .filter(|n| *n == self.live || *n == self.copy)
            .collect();
        if left.is_empty() {
            return Ok(());
        }
        errors.push(format!("still there: {}", left.join(", ")));
        Err(errors.join("\n"))
    }
}

fn main() -> ExitCode {
    let mut trial = match Trial::new() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("trial: {e}");
            return ExitCode::FAILURE;
        }
    };
    // Clean up even if a claim panics.
    let claims = catch_unwind(AssertUnwindSafe(|| trial.claims()))
        .unwrap_or_else(|_| Err("the trial panicked".into()));
    if let Err(e) = &claims {
        println!("::error::trial: stopped early: {}", tail(e));
    }
    let clean = trial.clean_up();
    match &clean {
        Ok(()) => println!("trial: nothing this run made is left"),
        Err(e) => println!("::error::trial: not cleaned up: {}", tail(e)),
    }
    if claims.is_ok() && clean.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
