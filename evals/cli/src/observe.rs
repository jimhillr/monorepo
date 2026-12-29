//! `evals observe`: the daily production check. It makes the requests of
//! every project's `http` evals against what is live now, so a project that
//! rarely or never deploys still has fresh evidence
//! (evals/docs/decisions/0001-what-counts-as-production.md). The job runner
//! runs it (operate/job_runner), never a forge schedule.
//!
//! An `http` eval that lists only `cd` is checked too, against the address
//! its deploy publishes to. Its result is stored as `observe`, because
//! nothing was deployed: a `cd` result says there was a deploy, which ends
//! Jim's "not met" rating. The verdict reads it beside the eval's `cd` runs
//! ([`Eval::run_stage`]).
//!
//! It also repeats the Rust live tests a deploy runs (`live_tests.rs`), and
//! checks the rule each `rule` eval names (`rules.rs`), on the files and
//! commits it is given.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Utc};
use evals_model::{Eval, EvalResult, EvalsFile, Kind, Stage, parse_evals};

use crate::check::{EVALS, read_optional, top_level_dirs};
use crate::http::{Fetch, Response, Retry};
use crate::live_tests::{self, Programs};
use crate::load::OhaCli;
use crate::rules;
use crate::run::{HttpRunner, Reports, RunContext, collect, result};

/// How long results are kept in the file. The verdicts look at the last 7
/// runs of an eval (`flaky_window` in evals/verdicts.toml), one a day here.
pub const KEEP_DAYS: i64 = 8;

/// How many evals are asked at the same time.
const AT_ONCE: usize = 8;

/// A site that gave no answer this many times is not asked again, so one
/// that is down can't use up the time the others need.
const GIVE_UP_AFTER: u32 = 3;

/// One eval to ask, on its own in a file so [`collect`] runs only it.
struct Ask {
    file: EvalsFile,
    ctx: RunContext,
}

/// Every live `http` eval's result, then the live tests' and every `rule`
/// eval's, and a note for each eval with no address. `log` is where the
/// commits a rule reads are, and `programs` the built live tests.
pub fn run(
    root: &Path,
    log: Option<&Path>,
    programs: Option<Programs>,
    commit: &str,
    at: DateTime<Utc>,
    fetch: &(dyn Fetch + Sync),
    retry: Retry,
) -> Result<(Vec<EvalResult>, Vec<String>)> {
    let Plan {
        asks,
        rules,
        tested,
        mut notes,
    } = plan(root, commit, at)?;
    let fetch = Patient {
        fetch,
        silent: Mutex::default(),
    };
    let next = AtomicUsize::new(0);
    let worker = || {
        let runner = HttpRunner {
            fetch: &fetch,
            retry,
            oha: &OhaCli,
        };
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(ask) = asks.get(i) else {
                return done;
            };
            done.push((
                i,
                collect(&ask.file, &Reports::default(), &ask.ctx, &runner),
            ));
        }
    };
    let mut done = Vec::new();
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..AT_ONCE).map(|_| scope.spawn(worker)).collect();
        for thread in threads {
            match thread.join() {
                Ok(part) => done.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
    });
    done.sort_by_key(|(i, _)| *i);
    let mut results = Vec::new();
    for (_, (found, said)) in done {
        results.extend(found);
        notes.extend(said);
    }
    // All at the same time: a hung site takes its tests' whole time limit.
    let live = std::thread::scope(|scope| {
        let threads: Vec<_> = tested
            .iter()
            .map(|(evals, ctx)| scope.spawn(|| live_tests::run(root, evals, ctx, programs)))
            .collect();
        threads
            .into_iter()
            .map(|t| t.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
            .collect::<Vec<_>>()
    });
    for live in live {
        let (found, said) = live?;
        results.extend(found);
        notes.extend(said);
    }
    results.extend(rules.iter().filter_map(|(eval, ctx)| {
        let Kind::Rule { rule } = eval.kind else {
            return None;
        };
        let (status, note) = rules::run(rule, root, log);
        Some(result(eval, ctx, eval.kind.name(), status, note))
    }));
    Ok((results, notes))
}

/// What to check, in the projects' order.
#[derive(Default)]
struct Plan {
    asks: Vec<Ask>,
    /// The `rule` evals.
    rules: Vec<(Eval, RunContext)>,
    /// Each project's evals, for the ones its live tests answer.
    tested: Vec<(Vec<Eval>, RunContext)>,
    notes: Vec<String>,
}

fn plan(root: &Path, commit: &str, at: DateTime<Utc>) -> Result<Plan> {
    let mut asks = Vec::new();
    let mut rules = Vec::new();
    let mut tested = Vec::new();
    let mut notes = Vec::new();
    for project in top_level_dirs(root)? {
        let Some(text) = read_optional(&root.join(&project).join(EVALS))? else {
            continue;
        };
        let Ok(file) = parse_evals(&text) else {
            // The verdicts count it at 0% and say why (EVL-009).
            notes.push(format!("{project}/{EVALS} can't be read"));
            continue;
        };
        let sites = deploy_urls(root, &project)?;
        let ctx = |deploy_url| RunContext {
            project: project.clone(),
            stage: Stage::Observe,
            commit: commit.to_string(),
            run: None,
            evidence: None,
            at,
            partial: true,
            deploy_url,
            deployer: None,
            load_url: None,
            worker: None,
        };
        if live_tests::has_any(root, &project)? {
            tested.push((file.evals.clone(), ctx(None)));
        }
        for eval in file.evals {
            if matches!(eval.kind, Kind::Rule { .. }) {
                rules.push((eval, ctx(None)));
                continue;
            }
            let Kind::Http { path, deploy, .. } = &eval.kind else {
                continue;
            };
            if eval.run_stage(Stage::Observe).is_none() {
                continue;
            }
            let site = match path.as_ref().map(|_| site(&sites, deploy.as_deref())) {
                None => None,
                Some(Ok(site)) => Some(site.to_string()),
                Some(Err(why)) => {
                    notes.push(format!("{project} `{}`: not checked, {why}", eval.id));
                    continue;
                }
            };
            asks.push(Ask {
                ctx: ctx(site),
                file: EvalsFile {
                    prefix: file.prefix.clone(),
                    evals: vec![Eval {
                        stages: vec![Stage::Observe],
                        ..eval
                    }],
                },
            });
        }
    }
    Ok(Plan {
        asks,
        rules,
        tested,
        notes,
    })
}

/// Stops asking a site after [`GIVE_UP_AFTER`] requests with no answer at
/// all. Its other evals still fail, with the same reason.
struct Patient<'a> {
    fetch: &'a (dyn Fetch + Sync),
    /// By site: how many requests went unanswered, and the last reason.
    silent: Mutex<BTreeMap<String, (u32, String)>>,
}

impl Patient<'_> {
    fn silent(&self) -> MutexGuard<'_, BTreeMap<String, (u32, String)>> {
        self.silent.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Fetch for Patient<'_> {
    fn fetch(&self, method: &str, url: &str, follow: bool) -> Result<Response, String> {
        // `https://host`, without the path.
        let site: String = url.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
        if let Some((times, why)) = self.silent().get(&site)
            && *times >= GIVE_UP_AFTER
        {
            return Err(why.clone());
        }
        let answer = self.fetch.fetch(method, url, follow);
        if let Err(why) = &answer {
            let mut silent = self.silent();
            let entry = silent.entry(site).or_default();
            *entry = (entry.0 + 1, why.clone());
        }
        answer
    }
}

/// `earlier` results from the last [`KEEP_DAYS`] days, then `new` ones.
pub fn keep(earlier: Vec<EvalResult>, new: Vec<EvalResult>, now: DateTime<Utc>) -> Vec<EvalResult> {
    let oldest = now - Duration::days(KEEP_DAYS);
    earlier
        .into_iter()
        .filter(|r| r.at > oldest)
        .chain(new)
        .collect()
}

/// The address an eval with a `path` asks: the one of the sub-project its
/// `deploy` names, or the project's only one.
fn site<'a>(
    sites: &'a BTreeMap<String, String>,
    deploy: Option<&str>,
) -> std::result::Result<&'a str, String> {
    if let Some(deploy) = deploy {
        return sites
            .get(deploy)
            .map(String::as_str)
            .ok_or_else(|| format!("{deploy} has no DEPLOY_URL"));
    }
    let mut all = sites.values();
    match (all.next(), all.next()) {
        (Some(only), None) => Ok(only),
        (None, _) => Err("nothing is live yet".to_string()),
        _ => Err("the project has several sites; say which with `deploy`".to_string()),
    }
}

/// Each live address of a project: its `DEPLOY_URL`s ([`env_lines`]).
pub fn deploy_urls(root: &Path, project: &str) -> Result<BTreeMap<String, String>> {
    env_lines(root, project, "DEPLOY_URL")
}

/// The `name` setting in a project's own `mise.toml` (under an empty name)
/// and in its sub-projects', such as `cookbook/cloudflare`.
pub fn env_lines(root: &Path, project: &str, name: &str) -> Result<BTreeMap<String, String>> {
    let dir = root.join(project);
    let mut files = vec![(String::new(), dir.join("mise.toml"))];
    for entry in fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        files.push((name, entry.path().join("mise.toml")));
    }
    let mut found = BTreeMap::new();
    for (sub, file) in files {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        // A plain `NAME = "..."` line, as every project's [env] has.
        let value = text.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == name).then(|| value.trim().trim_matches('"').to_string())
        });
        if let Some(value) = value {
            found.insert(sub, value);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use evals_model::ResultStatus;

    use super::*;

    /// Answers every address with one page, and remembers what was asked.
    struct Live {
        body: &'static str,
        asked: Mutex<Vec<String>>,
    }

    impl Live {
        fn new(body: &'static str) -> Self {
            Self {
                body,
                asked: Mutex::default(),
            }
        }
    }

    impl Live {
        /// The addresses asked, sorted: threads ask in any order.
        fn asked(&self) -> Vec<String> {
            let mut asked = self.asked.lock().map(|a| a.clone()).unwrap_or_default();
            asked.sort();
            asked
        }
    }

    impl Fetch for Live {
        fn fetch(&self, _: &str, url: &str, _: bool) -> std::result::Result<Response, String> {
            self.asked
                .lock()
                .map_err(|e| e.to_string())?
                .push(url.to_string());
            if url.contains("down.example") {
                return Err(format!("{url}: timed out"));
            }
            Ok(Response {
                status: 200,
                body: self.body.as_bytes().to_vec(),
                ..Response::default()
            })
        }
    }

    fn check(root: &Path, live: &Live) -> Result<(Vec<EvalResult>, Vec<String>)> {
        let retry = Retry {
            attempts: 1,
            ..Retry::default()
        };
        let at = "2026-12-28T09:25:00Z".parse()?;
        run(root, None, None, "abc", at, live, retry)
    }

    fn write(root: &Path, path: &str, text: &str) -> Result<()> {
        let path = root.join(path);
        fs::create_dir_all(path.parent().context("a folder")?)?;
        Ok(fs::write(path, text)?)
    }

    fn eval(id: &str, stages: &str, fields: &str) -> String {
        format!(
            "[[eval]]\nid = \"{id}\"\nrequirement = \"COOK-001\"\nstages = {stages}\n\
             kind = \"http\"\nbody_contains = \"leek\"\n{fields}\n\n"
        )
    }

    fn repo(evals: &[String]) -> Result<tempfile::TempDir> {
        let dir = tempfile::tempdir()?;
        let text = format!("prefix = \"COOK\"\n\n{}", evals.concat());
        write(dir.path(), "cookbook/evals.toml", &text)?;
        write(dir.path(), "cookbook/mise.toml", "[env]\n")?;
        write(
            dir.path(),
            "cookbook/site/mise.toml",
            "[env]\nDEPLOY_URL = \"https://site.example\"\n",
        )?;
        Ok(dir)
    }

    #[test]
    fn checks_a_rule_and_a_site_nobody_deployed() -> Result<()> {
        let dir = repo(&[
            eval("rule", "[\"observe\"]", "url = \"https://rule.example/\""),
            eval("page", "[\"ci\", \"cd\"]", "path = \"/leek\""),
            eval("not-live", "[\"ci\"]", "path = \"/draft\""),
        ])?;
        let live = Live::new("a leek");
        let (results, notes) = check(dir.path(), &live)?;
        assert_eq!(
            live.asked(),
            ["https://rule.example/", "https://site.example/leek"]
        );
        assert_eq!(notes, Vec::<String>::new());
        for result in &results {
            // Never `cd`: nothing was deployed.
            assert_eq!(result.stage, Stage::Observe);
            assert_eq!(result.status, ResultStatus::Pass);
            assert_eq!(result.commit, "abc");
        }
        assert_eq!(results.len(), 2);
        Ok(())
    }

    /// The same check with the live page broken: it must fail.
    #[test]
    fn a_broken_live_page_fails() -> Result<()> {
        let dir = repo(&[
            eval("rule", "[\"observe\"]", "url = \"https://rule.example/\""),
            eval("page", "[\"cd\"]", "path = \"/leek\""),
        ])?;
        let (results, _) = check(dir.path(), &Live::new("an error page"))?;
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| r.status == ResultStatus::Fail));
        Ok(())
    }

    /// A rule is checked beside the sites, and one that breaks fails.
    #[test]
    fn a_rule_is_checked_on_the_files_themselves() -> Result<()> {
        let dir = repo(&[eval("page", "[\"cd\"]", "path = \"/leek\"")])?;
        let rule = "prefix = \"RELY\"\n[[eval]]\nid = \"listed\"\nrequirement = \"RELY-004\"\n\
                    stages = [\"observe\"]\nkind = \"rule\"\nrule = \"backup-inventory\"\n";
        write(dir.path(), "reliability/evals.toml", rule)?;
        write(dir.path(), "infra/src/stacks/zones.rs", "")?;
        let database = "[[d1_databases]]\ndatabase_name = \"recipes\"\n";
        write(dir.path(), "cookbook/site/wrangler.toml", database)?;
        let inventory = "reliability/docs/backups/inventory.md";
        for (row, status) in [
            (
                "| D1 `recipes` | cookbook | 1 | nightly | copy |",
                ResultStatus::Pass,
            ),
            (
                "| D1 `menus` | cookbook | 1 | nightly | copy |",
                ResultStatus::Fail,
            ),
        ] {
            write(dir.path(), inventory, row)?;
            let (results, _) = check(dir.path(), &Live::new("leek"))?;
            let [page, listed] = results.as_slice() else {
                panic!("{results:?}");
            };
            assert_eq!(page.status, ResultStatus::Pass);
            assert_eq!((listed.eval.as_str(), listed.status), ("listed", status));
            assert_eq!(
                (listed.project.as_str(), listed.kind.as_str(), listed.stage),
                ("reliability", "rule", Stage::Observe)
            );
        }
        Ok(())
    }

    #[test]
    fn an_eval_with_no_clear_address_is_named_and_not_guessed() -> Result<()> {
        let dir = repo(&[
            eval("either", "[\"cd\"]", "path = \"/\""),
            eval("named", "[\"cd\"]", "path = \"/\"\ndeploy = \"site\""),
            eval("gone", "[\"cd\"]", "path = \"/\"\ndeploy = \"old\""),
        ])?;
        write(
            dir.path(),
            "cookbook/api/mise.toml",
            "DEPLOY_URL = \"https://api.example\"\n",
        )?;
        write(dir.path(), "broken/evals.toml", "prefix = ")?;
        let live = Live::new("leek");
        let (results, notes) = check(dir.path(), &live)?;
        assert_eq!(live.asked(), ["https://site.example/"]);
        assert_eq!(results.len(), 1);
        assert_eq!(notes.len(), 3, "{notes:?}");
        assert!(notes[0].contains("broken/evals.toml can't be read"));
        assert!(notes[1].contains("`either`") && notes[1].contains("several sites"));
        assert!(notes[2].contains("`gone`") && notes[2].contains("old has no DEPLOY_URL"));
        Ok(())
    }

    /// A site that hangs must not cost the others their check.
    #[test]
    fn a_silent_site_is_given_up_on_and_the_rest_are_checked() -> Result<()> {
        let mut evals: Vec<String> = (0..40)
            .map(|i| {
                let url = format!("url = \"https://down.example/{i}\"");
                eval(&format!("down-{i}"), "[\"cd\"]", &url)
            })
            .collect();
        evals.push(eval("page", "[\"cd\"]", "path = \"/\""));
        let dir = repo(&evals)?;
        let live = Live::new("leek");
        let (results, _) = check(dir.path(), &live)?;
        let passed = |r: &&EvalResult| r.status == ResultStatus::Pass;
        assert_eq!(results.len(), 41);
        assert_eq!(results.iter().filter(passed).count(), 1);
        let asked = live.asked();
        let down = asked.iter().filter(|url| url.contains("down")).count();
        assert!(down < GIVE_UP_AFTER as usize + AT_ONCE, "{down} asked");
        Ok(())
    }

    #[test]
    fn keeps_only_the_days_the_verdicts_look_at() -> Result<()> {
        let dir = repo(&[eval("page", "[\"cd\"]", "path = \"/\"")])?;
        let (new, _) = check(dir.path(), &Live::new("leek"))?;
        let now = new[0].at;
        let ago = |days: i64| EvalResult {
            at: now - Duration::days(days),
            ..new[0].clone()
        };
        let kept = keep(
            vec![ago(KEEP_DAYS), ago(KEEP_DAYS - 1), ago(1)],
            new.clone(),
            now,
        );
        assert_eq!(kept, [ago(KEEP_DAYS - 1), ago(1), ago(0)]);
        Ok(())
    }
}
