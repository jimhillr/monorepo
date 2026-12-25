//! Runs the restore trial (README.md) and deletes the database it made,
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
    answers::{field, notice, tail, times},
    data::{SCHEMA, TICK, TICKS, clock, probes, verdict},
    names::{database_name, is_throwaway, listed},
};

type Res<T> = Result<T, String>;

/// The account's budget of databases (`d1_databases` in
/// standards/radar/limits.toml).
const DATABASES: usize = 10;
/// The job is stopped at 90 minutes, which would leave the database
/// behind, so the trial gives up long before.
const TIME: Duration = Duration::from_secs(60 * 60);
/// The longest one restore may take.
const LONG: Duration = Duration::from_secs(10 * 60);
const SHORT: Duration = Duration::from_secs(2 * 60);
/// The pause between two rows. The call that writes one takes a second or
/// two more, so the rows drift through the minute.
const PAUSE: Duration = Duration::from_secs(8);
/// How long rows are written before the first restores, and again after
/// them, and how many times are asked for each time.
const ROUNDS: [(&str, Duration, usize); 2] = [
    ("Before any restore", Duration::from_secs(15 * 60), 12),
    ("After those restores", Duration::from_secs(6 * 60), 6),
];

/// A database this run made. Nothing else is ever deleted.
struct Made {
    name: String,
    id: String,
}

struct Trial {
    live: String,
    made: Vec<Made>,
    start: Instant,
}

fn say(title: &str, lines: &[String]) {
    println!("{}", notice(title, &lines.join("\n")));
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
            made: Vec::new(),
            start: Instant::now(),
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
    fn retry(&self, limit: Duration, args: &[&str]) -> Res<String> {
        let mut last = String::new();
        for wait in [0, 5, 20] {
            sleep(Duration::from_secs(wait));
            match self.d1(limit, args) {
                Ok(out) => return Ok(out),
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

    /// The times of every row, oldest first; none when the table is gone.
    fn ticks(&self) -> Res<Vec<u64>> {
        let args = [
            "execute",
            &self.live,
            "--remote",
            "--json",
            "--command",
            TICKS,
        ];
        match self.retry(SHORT, &args) {
            Ok(json) => times(&json).ok_or_else(|| "can't read the rows".into()),
            Err(e) if e.contains("no such table") => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }

    fn bookmark(&self) -> Res<String> {
        let json = self.retry(SHORT, &["time-travel", "info", &self.live, "--json"])?;
        field(&json, "bookmark").ok_or_else(|| "no bookmark given".into())
    }

    /// The bookmark Cloudflare gives for a time.
    fn lookup(&self, at: u64) -> Res<String> {
        let at = at.to_string();
        let args = [
            "time-travel",
            "info",
            &self.live,
            "--timestamp",
            &at,
            "--json",
        ];
        let json = self.retry(SHORT, &args)?;
        field(&json, "bookmark").ok_or_else(|| "no bookmark given".into())
    }

    /// Restores `live`. `to` is `--bookmark` or `--timestamp`. Restoring to
    /// the same point twice gives the same data, so it may be sent again.
    fn restore(&self, to: &str, value: &str) -> Res<()> {
        let args = ["time-travel", "restore", &self.live, to, value, "--json"];
        self.retry(LONG, &args).map(|_| ())
    }

    /// Makes the database. Stops unless its name is free and it fits the
    /// budget. `wrangler d1 create` refuses a name that is taken, so
    /// only a create that worked goes on the list of what may be deleted.
    fn make(&mut self) -> Res<()> {
        let before = databases()?;
        if before.iter().any(|(n, _)| *n == self.live) {
            return Err(format!("{} already exists", self.live));
        }
        if before.len() + 1 > DATABASES {
            return Err(format!("{} databases already; no room", before.len()));
        }
        let name = self.live.clone();
        self.d1(SHORT, &["create", &name])?;
        let id = databases()?
            .into_iter()
            .find_map(|(n, id)| (n == name).then_some(id))
            .ok_or_else(|| format!("made {name} but it isn't listed"))?;
        self.made.push(Made { name, id });
        self.sql(&self.live, SCHEMA).map(|_| ())
    }

    /// Writes a row every few seconds for `time`.
    fn write(&self, time: Duration) -> Res<()> {
        let from = Instant::now();
        while from.elapsed() < time {
            // A row sent twice after a lost answer does no harm.
            self.retry(
                SHORT,
                &[
                    "execute",
                    &self.live,
                    "--remote",
                    "--json",
                    "--command",
                    TICK,
                ],
            )?;
            sleep(PAUSE);
        }
        Ok(())
    }

    /// Writes rows, then restores to `count` times spread over them and
    /// reads which moment came back. Leaves `live` as it was before the
    /// restores, by bookmark.
    fn round(&self, time: Duration, count: usize, lines: &mut Vec<String>) -> Res<()> {
        let old = self.ticks()?.len();
        self.write(time)?;
        let ticks = self.ticks()?;
        let latest = self.bookmark()?;
        let asked = probes(&ticks, old, count);
        let before: Vec<Option<String>> = asked.iter().map(|at| self.lookup(*at).ok()).collect();
        for at in &asked {
            lines.push(match self.restore("--timestamp", &at.to_string()) {
                Ok(()) => verdict(&ticks, *at, self.ticks()?.last().copied()),
                Err(e) => format!("asked {}: refused: {}", clock(*at), tail(&e)),
            });
        }
        let after: Vec<Option<String>> = asked.iter().map(|at| self.lookup(*at).ok()).collect();
        let same = before
            .iter()
            .zip(&after)
            .filter(|(b, a)| b.is_some() && b == a)
            .count();
        lines.push(format!(
            "same bookmark for a time before and after the restores: {same} of {}",
            asked.len()
        ));
        self.restore("--bookmark", &latest)?;
        let back = self.ticks()? == ticks;
        lines.push(format!(
            "every row back with the bookmark taken before the restores: {}",
            if back { "yes" } else { "NO" }
        ));
        if back {
            Ok(())
        } else {
            Err("the rows did not come back by bookmark".into())
        }
    }

    fn claims(&mut self) -> Res<()> {
        self.make()?;
        let made = self.sql(&self.live, "SELECT unixepoch() AS at;")?;
        let made = times(&made).and_then(|t| t.first().copied());
        for (title, time, count) in ROUNDS {
            let mut lines = vec![format!(
                "database made just before {}",
                made.map_or("?".into(), clock)
            )];
            let round = self.round(time, count, &mut lines);
            say(title, &lines);
            round?;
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
            .filter(|n| *n == self.live)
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
