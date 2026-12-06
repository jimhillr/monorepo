//! `chores deploy-ref`: the guard in front of a hand-run deploy.
//!
//! Live deploys come only from commits on main (AGENTS.md), apart from a
//! documented break-glass procedure
//! (reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md). Push
//! Main CI/CD accepts a `ref` to roll back to; before this guard it accepted
//! any ref, so #1095 and #1131 went live from PR branches with nothing
//! recording it (deploy/issues/deploy-only-main-shas.md).
//!
//! The guard allows a ref whose commit is on main (a rollback to an older
//! main commit included). Anything else is refused unless the run says it
//! is break-glass, gives a reason and names the PR whose head is exactly
//! that commit, and Jim ([`BREAK_GLASS_APPROVER`]) has approved that head
//! (Jim, 2026-12-05: "Only me"; counted like the `human-review` check,
//! `gate::humans`, but only his reviews count). A run started from a
//! branch other than main is always refused: its workflow file is the
//! branch's own, so its checks can't be trusted.
//!
//! The command makes no HTTP calls: the workflow reads the PR and its
//! reviews with `gh api` and passes them as files, so this is testable
//! offline. It prints a record for the job summary either way.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::gate::{self, Humans, Review};

/// The only GitHub login whose approval allows a break-glass deploy (Jim,
/// 2026-12-05, asked whether any human collaborator would do: "Only me").
pub const BREAK_GLASS_APPROVER: &str = "jimhillr";

/// The fewest words a break-glass reason may have, so it says something.
const MIN_REASON_WORDS: usize = 4;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The ref the run was asked to deploy (commit SHA, tag or branch).
    /// Empty means the commit the run is on.
    #[arg(long, default_value = "")]
    pub r#ref: String,
    /// The branch the workflow run is on (`github.ref`).
    #[arg(long)]
    pub run_ref: String,
    /// The branch that holds landed commits.
    #[arg(long, default_value = "origin/main")]
    pub main: String,
    /// The run is a break-glass deploy of a commit not on main.
    #[arg(long)]
    pub break_glass: bool,
    /// Why main can't wait, for the record.
    #[arg(long, default_value = "")]
    pub reason: String,
    /// The approved PR whose head is the commit, as
    /// `GET /repos/{repo}/pulls/{n}` JSON.
    #[arg(long)]
    pub pr: Option<PathBuf>,
    /// That PR's reviews, as `GET /repos/{repo}/pulls/{n}/reviews` JSON.
    #[arg(long)]
    pub reviews: Option<PathBuf>,
    /// Who started the run (`github.actor`), for the record.
    #[arg(long, default_value = "")]
    pub actor: String,
    /// Also write the verdict as JSON to this file.
    #[arg(long)]
    pub json: Option<PathBuf>,
}

/// The parts of `GET /repos/{repo}/pulls/{n}` the guard reads.
#[derive(Debug, Clone, Deserialize)]
pub struct Pull {
    pub number: u64,
    pub html_url: String,
    pub head: Head,
    #[serde(default)]
    pub merged: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Head {
    pub sha: String,
}

/// Everything the decision reads.
pub struct Input<'a> {
    pub run_ref: &'a str,
    /// Whether a ref was given at all.
    pub ref_given: bool,
    /// The commit the ref names.
    pub sha: &'a str,
    pub on_main: bool,
    pub break_glass: bool,
    pub reason: &'a str,
    pub pr: Option<&'a Pull>,
    pub reviews: &'a [Review],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// The commit is on main: a normal deploy or a rollback.
    OnMain,
    /// Not on main, allowed by an approved break-glass.
    BreakGlass,
    /// Refused.
    Refused,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Verdict {
    pub kind: Kind,
    pub sha: String,
    /// Why, one line each.
    pub reasons: Vec<String>,
}

impl Verdict {
    pub fn allowed(&self) -> bool {
        self.kind != Kind::Refused
    }
}

pub fn decide(input: &Input<'_>) -> Verdict {
    let verdict = |kind, reasons: Vec<String>| Verdict {
        kind,
        sha: input.sha.to_string(),
        reasons,
    };
    if input.run_ref != "refs/heads/main" {
        return verdict(
            Kind::Refused,
            vec![format!(
                "the run is on {}, not main: start Push Main CI/CD from main and pass the commit as `ref`",
                input.run_ref
            )],
        );
    }
    if !input.ref_given || input.on_main {
        let mut reasons = vec![format!("{} is on main", short(input.sha))];
        if input.break_glass {
            reasons.push("break_glass was set but isn't needed".to_string());
        }
        return verdict(Kind::OnMain, reasons);
    }
    if !input.break_glass {
        return verdict(
            Kind::Refused,
            vec![format!(
                "{} is not on main; only commits on main go live, except by break-glass \
                 (reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md)",
                short(input.sha)
            )],
        );
    }
    let mut problems = Vec::new();
    if input.reason.split_whitespace().count() < MIN_REASON_WORDS {
        problems.push(format!(
            "a break-glass reason needs at least {MIN_REASON_WORDS} words"
        ));
    }
    match input.pr {
        None => problems.push("a break-glass deploy names its approved PR".to_string()),
        Some(pr) if pr.head.sha != input.sha => problems.push(format!(
            "PR #{}'s head is {}, not {}: deploy exactly the approved head",
            pr.number,
            short(&pr.head.sha),
            short(input.sha)
        )),
        Some(pr) if !approved_by_jim(input.reviews, input.sha) => {
            problems.push(format!(
                "{BREAK_GLASS_APPROVER} has not approved PR #{} at {}; only his approval allows break-glass",
                pr.number,
                short(input.sha)
            ));
        }
        Some(_) => {}
    }
    if problems.is_empty() {
        let pr = input.pr.map_or(String::new(), |p| p.html_url.clone());
        verdict(
            Kind::BreakGlass,
            vec![format!(
                "{} is not on main; break-glass approved in {pr}",
                short(input.sha)
            )],
        )
    } else {
        verdict(Kind::Refused, problems)
    }
}

/// Whether Jim's last word on the PR approves `sha`: his reviews only, read
/// the way the `human-review` check reads a human's.
fn approved_by_jim(reviews: &[Review], sha: &str) -> bool {
    let his: Vec<Review> = reviews
        .iter()
        .filter(|r| {
            r.user
                .as_ref()
                .is_some_and(|u| u.login.eq_ignore_ascii_case(BREAK_GLASS_APPROVER))
        })
        .cloned()
        .collect();
    gate::humans(&his, sha) == Humans::Approved
}

fn short(sha: &str) -> &str {
    sha.get(..12).unwrap_or(sha)
}

/// The record for the job summary.
pub fn render(v: &Verdict, args: &Args, pr: Option<&Pull>) -> String {
    let mut out = String::new();
    let title = match v.kind {
        Kind::OnMain => "Deploy ref check: on main",
        Kind::BreakGlass => "BREAK-GLASS deploy of a commit not on main",
        Kind::Refused => "Deploy refused",
    };
    let _ = writeln!(out, "### {title}\n");
    let _ = writeln!(out, "| | |\n| --- | --- |");
    let _ = writeln!(out, "| Commit | `{}` |", v.sha);
    if !args.r#ref.is_empty() {
        let _ = writeln!(out, "| Ref | `{}` |", args.r#ref);
    }
    if !args.actor.is_empty() {
        let _ = writeln!(out, "| Started by | {} |", args.actor);
    }
    if v.kind != Kind::OnMain {
        if let Some(pr) = pr {
            let _ = writeln!(out, "| PR | {} |", pr.html_url);
        }
        if !args.reason.is_empty() {
            let _ = writeln!(out, "| Reason | {} |", args.reason.replace('|', "/"));
        }
    }
    out.push('\n');
    for r in &v.reasons {
        let _ = writeln!(out, "- {r}");
    }
    if v.kind == Kind::BreakGlass {
        out.push_str(
            "\nGet back to normal: the gate lands this PR on main, then the next push \
             deploy replaces this commit. Until then, add this run to the incident \
             record and keep the follow-up open \
             (reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md).\n",
        );
    }
    out
}

pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let wanted = if args.r#ref.is_empty() {
        "HEAD"
    } else {
        &args.r#ref
    };
    let sha = resolve(root, wanted)?;
    let main = resolve(root, &args.main)
        .with_context(|| format!("{} must be fetched before the check", args.main))?;
    let on_main = is_ancestor(root, &sha, &main)?;
    let pr: Option<Pull> = read_json(args.pr.as_deref())?;
    let reviews: Vec<Review> = read_json(args.reviews.as_deref())?.unwrap_or_default();
    let verdict = decide(&Input {
        run_ref: &args.run_ref,
        ref_given: !args.r#ref.is_empty(),
        sha: &sha,
        on_main,
        break_glass: args.break_glass,
        reason: &args.reason,
        pr: pr.as_ref(),
        reviews: &reviews,
    });
    if let Some(pr) = pr.as_ref().filter(|p| p.merged) {
        eprintln!("note: PR #{} is already merged", pr.number);
    }
    print!("{}", render(&verdict, args, pr.as_ref()));
    if let Some(path) = &args.json {
        std::fs::write(path, serde_json::to_string_pretty(&verdict)?)
            .with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(verdict.allowed())
}

fn read_json<T: for<'de> Deserialize<'de>>(path: Option<&Path>) -> Result<Option<T>> {
    let Some(path) = path else { return Ok(None) };
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(Some(
        serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?,
    ))
}

/// The commit a ref names, trying `origin/<ref>` for a branch only the
/// remote has.
fn resolve(root: &Path, r: &str) -> Result<String> {
    for candidate in [r.to_string(), format!("origin/{r}")] {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["rev-parse", "--verify", "--quiet"])
            .arg(format!("{candidate}^{{commit}}"))
            .output()
            .context("running git rev-parse")?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
    }
    bail!("{r} names no commit here")
}

fn is_ancestor(root: &Path, sha: &str, main: &str) -> Result<bool> {
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["merge-base", "--is-ancestor", sha, main])
        .status()
        .context("running git merge-base")?;
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => bail!("git merge-base --is-ancestor {sha} {main} failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "2cb74530d8eeb4f007d3f8cf7cca57d52184689d";
    const MAIN: &str = "refs/heads/main";

    fn review(login: &str, state: &str, commit: &str) -> Review {
        serde_json::from_value(serde_json::json!({
            "user": {"login": login},
            "state": state,
            "commit_id": commit,
            "author_association": "OWNER",
        }))
        .unwrap()
    }

    fn pull(head: &str) -> Pull {
        Pull {
            number: 1131,
            html_url: "https://github.com/jimhillr/monorepo/pull/1131".into(),
            head: Head { sha: head.into() },
            merged: false,
        }
    }

    fn input<'a>(pr: Option<&'a Pull>, reviews: &'a [Review]) -> Input<'a> {
        Input {
            run_ref: MAIN,
            ref_given: true,
            sha: SHA,
            on_main: false,
            break_glass: true,
            reason: "gate stopped and its fix cannot land",
            pr,
            reviews,
        }
    }

    #[test]
    fn a_push_or_a_rollback_on_main_passes() {
        let mut i = input(None, &[]);
        i.break_glass = false;
        i.on_main = true;
        assert_eq!(decide(&i).kind, Kind::OnMain);
        i.ref_given = false;
        i.on_main = false;
        assert_eq!(decide(&i).kind, Kind::OnMain);
    }

    #[test]
    fn a_commit_off_main_is_refused_without_break_glass() {
        let mut i = input(None, &[]);
        i.break_glass = false;
        let v = decide(&i);
        assert_eq!(v.kind, Kind::Refused);
        assert!(v.reasons[0].contains("not on main"));
    }

    #[test]
    fn a_run_from_another_branch_is_always_refused() {
        let pr = pull(SHA);
        let reviews = [review("jimhillr", "APPROVED", SHA)];
        let mut i = input(Some(&pr), &reviews);
        i.run_ref = "refs/heads/claude/fix";
        assert_eq!(decide(&i).kind, Kind::Refused);
        i.on_main = true;
        assert_eq!(decide(&i).kind, Kind::Refused);
    }

    #[test]
    fn break_glass_needs_a_human_approval_of_that_exact_head() {
        let pr = pull(SHA);
        let ok = [review("jimhillr", "APPROVED", SHA)];
        assert_eq!(decide(&input(Some(&pr), &ok)).kind, Kind::BreakGlass);

        let agent = [review("jimhillr-agt", "APPROVED", SHA)];
        assert_eq!(decide(&input(Some(&pr), &agent)).kind, Kind::Refused);
        let reviewer = [review("jimhillr-reviewer", "APPROVED", SHA)];
        assert_eq!(decide(&input(Some(&pr), &reviewer)).kind, Kind::Refused);
        let old = [review("jimhillr", "APPROVED", "0000000000")];
        assert_eq!(decide(&input(Some(&pr), &old)).kind, Kind::Refused);
    }

    #[test]
    fn only_jim_can_approve_break_glass() {
        let pr = pull(SHA);
        let other = [review("another-human", "APPROVED", SHA)];
        let v = decide(&input(Some(&pr), &other));
        assert_eq!(v.kind, Kind::Refused);
        assert!(v.reasons[0].contains("only his approval"));
        let both = [
            review("another-human", "APPROVED", SHA),
            review("jimhillr", "APPROVED", SHA),
        ];
        assert_eq!(decide(&input(Some(&pr), &both)).kind, Kind::BreakGlass);
        let withdrawn = [
            review("jimhillr", "APPROVED", SHA),
            review("jimhillr", "DISMISSED", SHA),
        ];
        assert_eq!(decide(&input(Some(&pr), &withdrawn)).kind, Kind::Refused);
    }

    #[test]
    fn break_glass_deploys_only_the_prs_head() {
        let pr = pull("1111111111111111");
        let ok = [review("jimhillr", "APPROVED", SHA)];
        let v = decide(&input(Some(&pr), &ok));
        assert_eq!(v.kind, Kind::Refused);
        assert!(v.reasons[0].contains("not 2cb74530d8ee"));
    }

    #[test]
    fn break_glass_needs_a_pr_and_a_reason() {
        let ok = [review("jimhillr", "APPROVED", SHA)];
        assert_eq!(decide(&input(None, &ok)).kind, Kind::Refused);
        let pr = pull(SHA);
        let mut i = input(Some(&pr), &ok);
        i.reason = "urgent";
        let v = decide(&i);
        assert_eq!(v.kind, Kind::Refused);
        assert!(v.reasons[0].contains("reason"));
    }

    #[test]
    fn the_record_names_the_pr_and_the_way_back() {
        let pr = pull(SHA);
        let ok = [review("jimhillr", "APPROVED", SHA)];
        let v = decide(&input(Some(&pr), &ok));
        let args = Args {
            r#ref: SHA.into(),
            run_ref: MAIN.into(),
            main: "origin/main".into(),
            break_glass: true,
            reason: "gate stopped | fix cannot land".into(),
            pr: None,
            reviews: None,
            actor: "jimhillr-agt".into(),
            json: None,
        };
        let text = render(&v, &args, Some(&pr));
        assert!(text.contains("BREAK-GLASS"));
        assert!(text.contains("pull/1131"));
        assert!(text.contains("gate stopped / fix cannot land"));
        assert!(text.contains("Get back to normal"));
    }

    #[test]
    fn git_checks_ancestry_in_a_real_repo() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let git = |args: &[&str]| {
            Command::new("git")
                .arg("-C")
                .arg(dir.path())
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .output()
        };
        git(&["init", "-q", "-b", "main"])?;
        git(&["commit", "-q", "--allow-empty", "-m", "one"])?;
        let one = resolve(dir.path(), "HEAD")?;
        git(&["checkout", "-q", "-b", "side"])?;
        git(&["commit", "-q", "--allow-empty", "-m", "two"])?;
        let two = resolve(dir.path(), "side")?;
        assert!(is_ancestor(dir.path(), &one, "main")?);
        assert!(!is_ancestor(dir.path(), &two, "main")?);
        assert!(resolve(dir.path(), "nope").is_err());
        Ok(())
    }
}
