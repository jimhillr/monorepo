//! Runs the trial of Cloudflare Worker versions (README.md) and deletes
//! what it made, whatever happened. Runs in the deploy step on `main`, the
//! only place the deploy token is.

mod tools;

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    process::ExitCode,
    thread::sleep,
    time::{Duration, Instant},
};

use versions_trial::{
    plan::{
        Version, config, is_landing, is_throwaway, key_header, notice, output_field,
        override_header, setting,
    },
    tally::{CronRun, Tally, answered, crons, page_version},
};

use tools::{Answer, read, run, variable, write};

type Res<T> = Result<T, String>;

/// The cron version `b` is uploaded with. `a`'s is every minute, so a run
/// on this schedule would mean an upload changed the triggers.
const CRON_A: &str = "* * * * *";
const CRON_B: &str = "*/2 * * * *";
/// Requests counted at 0% and 100%, and at the 10/90 split.
const FEW: u32 = 30;
const MANY: u32 = 200;
/// Pages loaded with their script, with and without a version key.
const PAGES: u32 = 50;
/// Cron runs wanted during the 50/50 split, and the longest wait for them.
const CRON_RUNS: u32 = 12;
const CRON_WAIT: Duration = Duration::from_secs(25 * 60);
/// Cloudflare says the last 100 versions can be deployed.
const KEPT_VERSIONS: usize = 100;

/// The job is stopped at 90 minutes, which would leave the Worker and the
/// database behind, so the trial gives up long before.
const TIME: Duration = Duration::from_secs(50 * 60);
/// The longest one command may take.
const LIMIT: Duration = Duration::from_secs(3 * 60);
/// Clean-up's own limits: three tries of at most six commands, a minute
/// each, still end inside the job's 90 minutes.
const CLEAN_LIMIT: Duration = Duration::from_secs(60);
const CLEAN_UPS: u32 = 3;
const CLEAN_WAIT: Duration = Duration::from_secs(10);

struct Trial {
    start: Instant,
    toml: String,
    worker: String,
    database: String,
    database_id: String,
    vars: Vec<String>,
    host: String,
    /// Output file counter, so each wrangler call has its own.
    calls: u32,
    /// Every version uploaded, oldest first.
    versions: Vec<String>,
    /// Whether Cloudflare refused a version at 0% in a deployment.
    zero_refused: bool,
    /// What this run has started to create, so what it may delete.
    made_worker: bool,
    made_database: bool,
}

fn say(title: &str, body: &str) {
    println!("{}", notice(title, body));
}

impl Trial {
    fn new() -> Res<Self> {
        let toml = read("wrangler.toml")?;
        let name = |key| {
            setting(&toml, key)
                .filter(|n| is_throwaway(n))
                .map(str::to_string)
                .ok_or_else(|| format!("wrangler.toml's {key} is not an s1 resource ID"))
        };
        let (worker, database) = (name("name")?, name("database_name")?);
        let commit = run(LIMIT, "git", &["rev-parse", "HEAD"], None)?;
        let now = run(LIMIT, "date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"], None)?;
        let ci = |k| variable(k).unwrap_or_default();
        let run_url = format!(
            "{}/{}/actions/runs/{}",
            ci("GITHUB_SERVER_URL"),
            ci("GITHUB_REPOSITORY"),
            ci("GITHUB_RUN_ID")
        );
        Ok(Self {
            start: Instant::now(),
            vars: vec![
                "DEPLOY_PROJECT:deploy/spikes/versions_trial".into(),
                format!("DEPLOY_COMMIT:{}", commit.trim()),
                format!("DEPLOY_TIME:{}", now.trim()),
                format!("DEPLOY_RUN:{run_url}"),
            ],
            toml,
            worker,
            database,
            database_id: String::new(),
            host: variable("TRIAL_URL").ok_or("TRIAL_URL is not set")?,
            calls: 0,
            versions: Vec::new(),
            zero_refused: false,
            made_worker: false,
            made_database: false,
        })
    }

    /// What is left of the trial's time.
    fn left(&self) -> Duration {
        TIME.saturating_sub(self.start.elapsed())
    }

    /// Runs a program within what is left of the trial's time.
    fn run(&self, program: &str, args: &[&str], output: Option<&str>) -> Res<String> {
        let left = self.left();
        if left.is_zero() {
            return Err(format!(
                "the trial's {} minutes are up",
                TIME.as_secs() / 60
            ));
        }
        run(LIMIT.min(left), program, args, output)
    }

    /// One request, or status 000 once the trial's time is up.
    fn get(&self, url: &str, headers: &[String]) -> Answer {
        if self.left().is_zero() {
            return Answer {
                status: "000".into(),
                body: String::new(),
            };
        }
        tools::get(url, headers)
    }

    /// Runs wrangler with a config of `version`'s and returns its output
    /// file (one JSON object a line).
    fn wrangler(&mut self, version: Version, version_urls: bool, args: &[&str]) -> Res<String> {
        let cron = match version {
            Version::A => CRON_A,
            Version::B => CRON_B,
        };
        self.calls += 1;
        let file = format!(".wrangler.trial-{}.toml", version.label());
        let output = format!(".trial-output-{}.ndjson", self.calls);
        let text = config(&self.toml, version, &self.database_id, cron, version_urls);
        write(&file, &text)?;
        println!("wrangler {}", args.join(" "));
        self.run("wrangler", &[args, &["-c", &file]].concat(), Some(&output))?;
        Ok(read(&output).unwrap_or_default())
    }

    /// Uploads a version and returns its ID and Version URL.
    fn upload(&mut self, version: Version) -> Res<(String, Option<String>)> {
        let label = format!("TRIAL_VERSION:{}", version.label());
        let vars = self.vars.clone();
        let mut args = vec!["versions", "upload", "--var", &label];
        for v in &vars {
            args.extend(["--var", v]);
        }
        let out = self.wrangler(version, true, &args)?;
        let id = output_field(&out, "version-upload", "version_id")
            .ok_or("upload gave no version ID")?;
        self.versions.push(id.clone());
        Ok((id, output_field(&out, "version-upload", "preview_url")))
    }

    /// Sets the traffic split. If a 0% share is refused, says so and sets
    /// the split without it.
    fn split(&mut self, shares: &[(&str, u32)]) -> Res<()> {
        let Err(e) = self.deploy_split(shares) else {
            return Ok(());
        };
        let serving: Vec<(&str, u32)> = shares.iter().copied().filter(|(_, p)| *p > 0).collect();
        if serving.len() == shares.len() {
            return Err(e);
        }
        self.deploy_split(&serving)?;
        println!("trial: a 0% share was refused: {}", tail(&e));
        self.zero_refused = true;
        Ok(())
    }

    fn deploy_split(&mut self, shares: &[(&str, u32)]) -> Res<()> {
        let specs: Vec<String> = shares.iter().map(|(id, p)| format!("{id}@{p}%")).collect();
        let mut args = vec!["versions", "deploy"];
        args.extend(specs.iter().map(String::as_str));
        args.push("-y");
        self.wrangler(Version::A, true, &args).map(|_| ())
    }

    fn at(&self, path: &str) -> String {
        format!("{}{path}", self.host)
    }

    fn who(&self, headers: &[String]) -> Option<String> {
        answered(&self.get(&self.at("/version.json"), headers).body)
    }

    fn count(&self, requests: u32, headers: &[String]) -> Tally {
        let mut t = Tally::default();
        for _ in 0..requests {
            t.add(self.who(headers).as_deref());
        }
        t
    }

    /// Seconds until `streak` requests in a row are answered by `want`, or
    /// None after two minutes.
    fn settle(&self, want: &str, streak: u32, headers: &[String]) -> Option<f32> {
        let start = Instant::now();
        let mut first = None;
        let mut row = 0;
        while start.elapsed() < Duration::from_secs(120) && !self.left().is_zero() {
            if self.who(headers).as_deref() == Some(want) {
                first.get_or_insert(start.elapsed().as_secs_f32());
                row += 1;
                if row == streak {
                    return first;
                }
            } else {
                first = None;
                row = 0;
            }
        }
        None
    }

    fn cron_runs(&self) -> Vec<CronRun> {
        serde_json::from_str(&self.get(&self.at("/crons"), &[]).body).unwrap_or_default()
    }

    /// Loads pages the way a browser does, the page and then its script,
    /// and counts the scripts that came back broken.
    fn pages(&self, keyed: bool) -> (Tally, u32) {
        let (mut pages, mut broken) = (Tally::default(), 0);
        for i in 0..PAGES {
            let headers: Vec<String> = if keyed {
                vec![key_header(&format!("visitor-{i}"))]
            } else {
                Vec::new()
            };
            let page = page_version(&self.get(&self.at("/"), &headers).body);
            pages.add(page);
            if let Some(v) = page
                && self.get(&self.at(&format!("/app-{v}.js")), &headers).status != "200"
            {
                broken += 1;
            }
        }
        (pages, broken)
    }

    fn worker_exists(&self) -> Res<bool> {
        let versions = ["versions", "list", "--name", &self.worker, "--json"];
        match run(CLEAN_LIMIT, "wrangler", &versions, None) {
            Ok(_) => Ok(true),
            Err(e) if e.contains("10007") || e.contains("does not exist") => Ok(false),
            Err(e) => Err(format!("can't tell whether {} exists: {e}", self.worker)),
        }
    }

    fn database_exists(&self) -> Res<bool> {
        let list = run(CLEAN_LIMIT, "wrangler", &["d1", "list", "--json"], None)?;
        Ok(list.contains(&self.database))
    }

    /// Stops unless neither the Worker nor the database exists yet: then
    /// whatever has these names later was made by this run, and a second
    /// run started meanwhile touches nothing.
    fn check_unused(&self) -> Res<()> {
        if self.worker_exists()? {
            return Err(format!("{} already exists", self.worker));
        }
        if self.database_exists()? {
            return Err(format!("{} already exists", self.database));
        }
        Ok(())
    }

    /// Creates the database, only within the free D1 budget.
    fn make_database(&mut self) -> Res<()> {
        let top = self.run("git", &["rev-parse", "--show-toplevel"], None)?;
        let guard = format!("{}/standards/scripts/free-tiers.sh", top.trim());
        self.run("bash", &[&guard, "worker"], None)?;
        self.made_database = true;
        let id = self.run("bash", &[&guard, "d1-database", &self.database], None)?;
        self.database_id = id.trim().to_string();
        if self.database_id.is_empty() {
            return Err("free-tiers.sh gave no database ID".into());
        }
        Ok(())
    }

    /// Version `a`, live at 100%, on its own workers.dev host.
    fn start(&mut self) -> Res<String> {
        self.check_unused()?;
        self.make_database()?;
        self.wrangler(
            Version::A,
            true,
            &["d1", "migrations", "apply", "DB", "--remote"],
        )?;
        self.made_worker = true;
        let before = match self.upload(Version::A) {
            Ok((id, _)) => format!("worked: made version {id}"),
            Err(e) => format!("refused: {}", tail(&e)),
        };
        say("Upload before the Worker exists", &before);
        self.versions.clear();
        let vars = self.vars.clone();
        let mut args = vec!["deploy", "--var", "TRIAL_VERSION:a"];
        for v in &vars {
            args.extend(["--var", v]);
        }
        let out = self.wrangler(Version::A, true, &args)?;
        let id = output_field(&out, "deploy", "version_id").ok_or("deploy gave no version ID")?;
        self.versions.push(id.clone());
        for _ in 0..3 {
            if self.settle("a", 10, &[]).is_some() {
                return Ok(id);
            }
        }
        Err(format!("{} never answered as version a", self.host))
    }

    /// Migration, upload, Version URL and override, with `a` on all traffic.
    fn at_zero(&mut self, a: &str) -> Res<(String, Option<String>)> {
        self.wrangler(
            Version::B,
            true,
            &["d1", "migrations", "apply", "DB", "--remote"],
        )?;
        let old = self.get(&self.at("/items"), &[]);
        let (b, url) = self.upload(Version::B)?;
        let after_upload = self.count(FEW, &[]);
        let by_url = url.as_deref().map(|u| {
            // A new Version URL can take a moment to resolve.
            for _ in 0..30 {
                let r = self.get(&format!("{u}/items"), &[]);
                if r.status == "200" {
                    return r;
                }
                sleep(Duration::from_secs(2));
            }
            self.get(&format!("{u}/items"), &[])
        });
        let header = [override_header(&self.worker, &b)];
        let undeployed = self.count(10, &header);
        say(
            "Migrate, then upload",
            &format!(
                "a after the add migration, before b's upload: {} {}\nplain requests after the upload: {after_upload}\nb by its Version URL: {}\noverride for b while b is in no deployment: {undeployed}",
                old.status,
                old.body,
                by_url.map_or("no Version URL given".into(), |r| format!(
                    "{} {}",
                    r.status, r.body
                )),
            ),
        );
        self.split(&[(a, 100), (&b, 0)])?;
        let reached = self.settle("b", 10, &header);
        let site = |path: &str, h: &[String]| self.get(&self.at(path), h).status;
        say(
            "b at 0%",
            &format!(
                "0% share refused: {}\noverride reaches b after {} s\nplain requests: {}\nrequests with the override: {}\nb's script plain: {}, with the override: {}",
                self.zero_refused,
                secs(reached),
                self.count(FEW, &[]),
                self.count(FEW, &header),
                site("/app-b.js", &[]),
                site("/app-b.js", &header),
            ),
        );
        Ok((b, url))
    }

    /// The 10/90 split, and pages with and without a version key.
    fn ten_percent(&mut self, a: &str, b: &str) -> Res<()> {
        self.split(&[(a, 90), (b, 10)])?;
        let start = Instant::now();
        let mut first = None;
        while first.is_none()
            && start.elapsed() < Duration::from_secs(120)
            && !self.left().is_zero()
        {
            if self.who(&[]).as_deref() == Some("b") {
                first = Some(start.elapsed().as_secs_f32());
            }
        }
        say(
            "b at 10%",
            &format!(
                "first plain request on b after {} s\n{MANY} plain requests: {}",
                secs(first),
                self.count(MANY, &[])
            ),
        );
        Ok(())
    }

    /// The 50/50 split: crons, and pages with and without a version key.
    /// Uploads run meanwhile until `a` is older than the last 100 versions.
    fn half(&mut self, a: &str, b: &str) -> Res<()> {
        self.split(&[(a, 50), (b, 50)])?;
        sleep(Duration::from_secs(30));
        let from = self.cron_runs().last().map_or(0, |r| r.id);
        let start = Instant::now();
        let (plain, plain_broken) = self.pages(false);
        let (keyed, keyed_broken) = self.pages(true);
        let one = self.count(FEW, &[key_header("one-visitor")]);
        say(
            "Pages at 50/50",
            &format!(
                "{PAGES} pages, no key: {plain}; scripts that failed: {plain_broken}\n{PAGES} pages, a key each: {keyed}; scripts that failed: {keyed_broken}\n{FEW} requests with one key: {one}"
            ),
        );
        while self.versions.len() <= KEPT_VERSIONS {
            self.upload(Version::B)?;
        }
        let (mut tally, mut seen) = crons(&self.cron_runs(), from);
        while tally.a + tally.b < CRON_RUNS && start.elapsed() < CRON_WAIT && !self.left().is_zero()
        {
            sleep(Duration::from_secs(20));
            (tally, seen) = crons(&self.cron_runs(), from);
        }
        say(
            "Crons at 50/50",
            &format!(
                "runs by version in {} s: {tally}\nschedules seen: {seen:?} (a was deployed with {CRON_A}, b uploaded with {CRON_B})",
                start.elapsed().as_secs()
            ),
        );
        Ok(())
    }

    /// Moving all traffic to `b` and back, then deploying versions at the
    /// edge of the last 100.
    fn switch_and_limit(&mut self, a: &str, b: &str) -> Res<()> {
        self.split(&[(a, 0), (b, 100)])?;
        let forward = self.settle("b", 20, &[]);
        self.split(&[(a, 100), (b, 0)])?;
        let back = self.settle("a", 20, &[]);
        say(
            "Switch and shift back",
            &format!(
                "all on b after {} s, all back on a after {} s",
                secs(forward),
                secs(back)
            ),
        );
        let newest = self.versions.last().cloned().ok_or("no versions")?;
        let hundredth = self
            .versions
            .iter()
            .nth_back(KEPT_VERSIONS - 1)
            .cloned()
            .ok_or("fewer than 100 versions were uploaded")?;
        let mut lines = vec![format!(
            "{} versions uploaded; a is number {} from the newest and was live",
            self.versions.len(),
            self.versions.len()
        )];
        for (what, id) in [
            ("newest", newest),
            ("100th newest", hundredth),
            ("a, the 101st", a.to_string()),
        ] {
            let result = match self.split(&[(&id, 100)]) {
                Ok(()) => "deployed".to_string(),
                Err(e) => format!("refused: {}", tail(&e)),
            };
            lines.push(format!("{what}: {result}"));
        }
        say("The last 100 versions", &lines.join("\n"));
        Ok(())
    }

    /// Turning Version URLs off, and whether the override still works.
    fn urls_off(&mut self, a: &str, b: &str, url: Option<&str>) -> Res<()> {
        let newest = self.versions.last().cloned().ok_or("no versions")?;
        self.split(&[(&newest, 100), (b, 0)])
            .or_else(|_| self.split(&[(a, 100), (b, 0)]))?;
        let before = url.map(|u| self.get(&format!("{u}/version.json"), &[]).status);
        self.wrangler(Version::A, false, &["triggers", "deploy"])?;
        let mut after = before.clone();
        for _ in 0..30 {
            after = url.map(|u| self.get(&format!("{u}/version.json"), &[]).status);
            if after.as_deref() != Some("200") {
                break;
            }
            sleep(Duration::from_secs(2));
        }
        say(
            "Version URLs off",
            &format!(
                "b's Version URL before: {before:?}, after `preview_urls = false` and `wrangler triggers deploy`: {after:?}\nthe Worker's own host: {}\noverride for b on it: {}",
                self.get(&self.at("/version.json"), &[]).status,
                self.count(10, &[override_header(&self.worker, b)]),
            ),
        );
        Ok(())
    }

    fn claims(&mut self) -> Res<()> {
        let a = self.start()?;
        let (b, url) = self.at_zero(&a)?;
        // The rest don't depend on each other: one that fails is reported
        // and the next still runs.
        let done = [
            self.ten_percent(&a, &b),
            self.half(&a, &b),
            self.switch_and_limit(&a, &b),
            self.urls_off(&a, &b, url.as_deref()),
        ];
        let errors: Vec<String> = done.into_iter().filter_map(Result::err).collect();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }

    /// Deletes what this run made and nothing else, then looks that it is
    /// gone. Both names passed `is_throwaway` in `new`, and `check_unused`
    /// saw neither existed. Not held to the trial's time, only to its own.
    fn clean_up(&self) -> Res<()> {
        let mut last = String::new();
        for i in 0..CLEAN_UPS {
            if i > 0 {
                sleep(CLEAN_WAIT);
            }
            // One that fails doesn't stop the other.
            let done = [self.delete_worker(), self.delete_database()];
            let errors: Vec<String> = done.into_iter().filter_map(Result::err).collect();
            if errors.is_empty() {
                return Ok(());
            }
            last = errors.join("\n");
        }
        Err(last)
    }

    fn delete_worker(&self) -> Res<()> {
        if !self.made_worker || !self.worker_exists()? {
            return Ok(());
        }
        run(
            CLEAN_LIMIT,
            "wrangler",
            &["delete", &self.worker, "--force"],
            None,
        )?;
        if self.worker_exists()? {
            return Err(format!("{} is still there", self.worker));
        }
        Ok(())
    }

    /// Finds the database by name, which works even if its ID never came
    /// back, because wrangler.toml holds no `database_id`.
    fn delete_database(&self) -> Res<()> {
        if !self.made_database || !self.database_exists()? {
            return Ok(());
        }
        run(
            CLEAN_LIMIT,
            "wrangler",
            &["d1", "delete", &self.database, "-y"],
            None,
        )?;
        if self.database_exists()? {
            return Err(format!("{} is still there", self.database));
        }
        Ok(())
    }
}

fn secs(s: Option<f32>) -> String {
    s.map_or("over 120".into(), |s| format!("{s:.1}"))
}

/// The part of a failed command's output that says why.
fn tail(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.contains("wrangler/logs"))
        .collect();
    let from = lines.len().saturating_sub(6);
    lines[from..].join(" / ")
}

fn main() -> ExitCode {
    let event = variable("GITHUB_EVENT_NAME");
    if !is_landing(event.as_deref()) {
        println!("trial: runs only when a change lands on main, not on {event:?}; nothing done");
        return ExitCode::SUCCESS;
    }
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
        eprintln!("trial: stopped early: {e}");
    }
    let clean = trial.clean_up();
    match &clean {
        Ok(()) => println!("trial: everything this run made is deleted"),
        Err(e) => eprintln!("::error::trial: not cleaned up: {e}"),
    }
    if claims.is_ok() && clean.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
