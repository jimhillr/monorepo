//! `chores retire-approved`: which `[[retired]]` entries in
//! `standards/resources.toml` the weekly `all-retire-resources.yml` run
//! deletes ("Part 4: deleting safely" and "Phase 3: approved deletion" in
//! standards/docs/plans/2026-11-resource-cleanup.md, "Safe deletion order"
//! in standards/docs/resources.md).
//!
//! Jim approving the PR that added an entry is the approval to delete it.
//! This applies the guards and writes the plan; the workflow deletes. It
//! reads only files, so the guards are tested without an account.
//!
//! | Outcome | When |
//! | --- | --- |
//! | `delete` | A Pages project, Containers application or Worker past `delete_after` that is live and passes every guard |
//! | `held` | A guard stops it: the name is claimed on `main`, its `replaced_by` isn't, a production deploy in the last 7 days (Pages), a running instance or unreadable instance count (container), a custom domain not itself retired and due or a Containers application not deleted in the same run (Worker), an open human issue still names it, its deployments can't be read, or its kind couldn't be listed |
//! | `pending` | `delete_after` is today or later |
//! | `gone` | Past `delete_after` and no longer live: the sweep sets `deleted` |
//! | `manual` | A kind this workflow can't delete yet (Pages, containers and Workers today: the deploy token has Pages Write, Containers Write and Workers Scripts Write, and nothing else that deletes) |
//!
//! Entries with `deleted` set are done and skipped. Nothing is ever deleted
//! because it is unclaimed: only entries Jim approved are looked at.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::new_issue;
use crate::retire::{self, PagesProject};
use crate::sweep;

/// Days after a production deployment during which a retired Pages project
/// is held: something still deploys to it.
pub const RECENT_DEPLOY_DAYS: i64 = 7;

/// The kinds this workflow deletes.
pub const DELETABLE: &[&str] = &["pages", "container", "worker"];

/// A Workers custom domain's kind: infra's OpenTofu type. Removed with
/// the Worker it points at, never on its own.
pub const DOMAIN_KIND: &str = "cloudflare_workers_custom_domain";

/// One `[[retired]]` entry, as `standards/resources.toml` has it.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Retired {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    /// What replaces it; when set, something on `main` must claim it.
    #[serde(default)]
    pub replaced_by: String,
    #[serde(default = "yes")]
    pub match_name: bool,
    #[serde(default)]
    pub delete_after: String,
    #[serde(default)]
    pub deleted: String,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Default, Deserialize)]
struct Entries {
    #[serde(default)]
    retired: Vec<Retired>,
}

/// What the workflow listed: the same file as `retire-temporary` reads,
/// plus whether the Pages listing worked at all.
#[derive(Debug, Default, Deserialize)]
pub struct Live {
    /// False when the Cloudflare secrets were missing or the listing
    /// failed, so an empty `pages` means "unknown", not "none".
    #[serde(default)]
    pub pages_listed: bool,
    #[serde(default)]
    pub pages: Vec<PagesProject>,
    /// False when the Containers applications couldn't be listed, so an
    /// empty `containers` means "unknown", not "none".
    #[serde(default)]
    pub containers_listed: bool,
    #[serde(default)]
    pub containers: Vec<ContainerApp>,
    /// False when the Workers, their custom domains or the Durable Object
    /// namespaces couldn't all be listed, so an empty `workers` means
    /// "unknown", not "none".
    #[serde(default)]
    pub workers_listed: bool,
    #[serde(default)]
    pub workers: Vec<WorkerScript>,
    #[serde(default)]
    pub worker_domains: Vec<WorkerDomain>,
    #[serde(default)]
    pub namespaces: Vec<Namespace>,
}

/// One Worker, as `GET .../workers/scripts` lists it (its `id` is the name).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct WorkerScript {
    #[serde(default)]
    pub name: String,
}

/// One Workers custom domain, as `GET .../workers/domains` lists it.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct WorkerDomain {
    /// The id the delete call takes.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub hostname: String,
    /// The Worker it points at.
    #[serde(default)]
    #[serde(skip_serializing)]
    pub service: String,
}

/// One Durable Object namespace, as
/// `GET .../workers/durable_objects/namespaces` lists it.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Namespace {
    #[serde(default)]
    pub id: String,
    /// The Worker that holds its class.
    #[serde(default)]
    pub script: String,
}

/// One Containers application, as `GET .../containers/applications`
/// lists it.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ContainerApp {
    /// The application id the delete call takes.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Instances active, starting or scheduling (`health.instances`), or
    /// none when the listing didn't say: then it is held.
    #[serde(default)]
    pub live_instances: Option<u64>,
    /// The Durable Object namespace it is bound to
    /// (`durable_objects.namespace_id`), empty when the listing didn't say.
    #[serde(default)]
    pub namespace_id: String,
}

/// An open human task file and its text.
#[derive(Debug, Clone)]
pub struct HumanIssue {
    pub path: String,
    pub text: String,
}

/// One entry and what happens to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub kind: String,
    pub name: String,
    pub url: String,
    /// The live id the delete call takes (a Containers application id);
    /// empty for kinds deleted by name.
    pub id: String,
    /// A Worker's custom domains, removed before the Worker (step 2 of the
    /// safe order): each is itself a due `[[retired]]` entry.
    pub domains: Vec<WorkerDomain>,
    pub reason: String,
}

/// The plan for one run.
#[derive(Debug, Default, Serialize)]
pub struct Plan {
    pub today: String,
    pub delete: Vec<Item>,
    pub held: Vec<Item>,
    pub pending: Vec<Item>,
    pub gone: Vec<Item>,
    pub manual: Vec<Item>,
    /// Entries with `deleted` set.
    pub done: usize,
}

/// Everything the guards look at.
pub struct Inputs<'a> {
    pub entries: &'a [Retired],
    /// `(kind, name)` claimed on `main`, from `resources.sh claims`.
    pub claimed: &'a BTreeSet<(String, String)>,
    pub live: &'a Live,
    pub human: &'a [HumanIssue],
}

/// Apply the guards as of `today` (YYYY-MM-DD).
pub fn plan(inputs: &Inputs<'_>, today: &str) -> Result<Plan> {
    let now =
        retire::day_number(today).with_context(|| format!("'{today}' is not a YYYY-MM-DD date"))?;
    let mut out = Plan {
        today: today.to_string(),
        ..Plan::default()
    };
    for e in inputs.entries {
        if !e.deleted.is_empty() {
            out.done += 1;
            continue;
        }
        let (bucket, reason) = judge(e, inputs, now);
        let id = if e.kind == "container" {
            container(inputs.live, &e.name).map_or_else(String::new, |c| c.id.clone())
        } else {
            String::new()
        };
        let domains = if e.kind == "worker" && matches!(bucket, Bucket::Delete) {
            domains_of(inputs.live, &e.name)
                .into_iter()
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        let item = Item {
            kind: e.kind.clone(),
            name: e.name.clone(),
            url: e.url.clone(),
            id,
            domains,
            reason,
        };
        match bucket {
            Bucket::Delete => out.delete.push(item),
            Bucket::Held => out.held.push(item),
            Bucket::Pending => out.pending.push(item),
            Bucket::Gone => out.gone.push(item),
            Bucket::Manual => out.manual.push(item),
        }
    }
    hold_workers_with_bound_apps(&mut out, inputs.live);
    Ok(out)
}

/// A Worker goes only after every Containers application bound to its
/// Durable Object namespaces: the workflow deletes applications first, so
/// each must be in this run's `delete` list, or the Worker waits.
fn hold_workers_with_bound_apps(out: &mut Plan, live: &Live) {
    let deleting: BTreeSet<String> = out
        .delete
        .iter()
        .filter(|i| i.kind == "container")
        .map(|i| i.name.clone())
        .collect();
    let mut kept = Vec::new();
    for mut item in std::mem::take(&mut out.delete) {
        let waiting: Vec<String> = if item.kind == "worker" {
            bound_apps(live, &item.name)
                .into_iter()
                .filter(|a| !deleting.contains(&a.name))
                .map(|a| format!("`{}`", a.name))
                .collect()
        } else {
            Vec::new()
        };
        if waiting.is_empty() {
            kept.push(item);
        } else {
            item.reason = format!(
                "Containers application {} is still bound to it: it must be retired and deleted first",
                waiting.join(", ")
            );
            item.domains.clear();
            out.held.push(item);
        }
    }
    out.delete = kept;
}

enum Bucket {
    Delete,
    Held,
    Pending,
    Gone,
    Manual,
}

fn judge(e: &Retired, inputs: &Inputs<'_>, now: i64) -> (Bucket, String) {
    let Some(after) = retire::day_number(&e.delete_after) else {
        return (
            Bucket::Held,
            format!("delete_after '{}' is not a date", e.delete_after),
        );
    };
    if now <= after {
        return (Bucket::Pending, format!("deleted after {}", e.delete_after));
    }
    if e.kind == DOMAIN_KIND && inputs.live.workers_listed {
        let gone = !inputs
            .live
            .worker_domains
            .iter()
            .any(|d| d.hostname.eq_ignore_ascii_case(host(&e.url)));
        if gone {
            return (
                Bucket::Gone,
                "no longer live: the sweep sets `deleted`".into(),
            );
        }
    }
    if !DELETABLE.contains(&e.kind.as_str()) {
        return (
            Bucket::Manual,
            format!(
                "this workflow deletes only {}; follow the runbook",
                DELETABLE.join(", ")
            ),
        );
    }
    if inputs.claimed.contains(&(e.kind.clone(), e.name.clone())) {
        return (
            Bucket::Held,
            "still claimed by a file on main: remove the claim or the entry".into(),
        );
    }
    if !e.replaced_by.is_empty() && !inputs.claimed.iter().any(|(_, n)| *n == e.replaced_by) {
        return (
            Bucket::Held,
            format!(
                "its replacement `{}` isn't claimed on main yet",
                e.replaced_by
            ),
        );
    }
    if let Some(issue) = inputs.human.iter().find(|h| mentions(&h.text, e)) {
        return (
            Bucket::Held,
            format!(
                "the open human task {} still names it: an inbound reference may remain",
                issue.path
            ),
        );
    }
    if e.kind == "container" {
        return judge_container(e, inputs.live);
    }
    if e.kind == "worker" {
        return judge_worker(e, inputs, now);
    }
    judge_pages(e, inputs.live, now)
}

fn domains_of<'a>(live: &'a Live, worker: &str) -> Vec<&'a WorkerDomain> {
    live.worker_domains
        .iter()
        .filter(|d| d.service == worker)
        .collect()
}

/// The Containers applications bound to a Worker's Durable Object
/// namespaces.
fn bound_apps<'a>(live: &'a Live, worker: &str) -> Vec<&'a ContainerApp> {
    let ids: BTreeSet<&str> = live
        .namespaces
        .iter()
        .filter(|n| n.script == worker)
        .map(|n| n.id.as_str())
        .collect();
    live.containers
        .iter()
        .filter(|c| ids.contains(c.namespace_id.as_str()))
        .collect()
}

/// The host of a url, without scheme, path or port.
fn host(url: &str) -> &str {
    let rest = url.trim().split_once("://").map_or(url.trim(), |(_, r)| r);
    let rest = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    rest.split(':').next().unwrap_or(rest)
}

/// A Worker is deleted with `force=true`, which also deletes its Durable
/// Object namespaces, so it goes only when nothing outside it points at it:
/// each custom domain on it must be a due `[[retired]]` entry of its own
/// (the workflow removes those first), and no Containers application of
/// unknown binding may be listed while it has namespaces. Bound
/// applications are checked against the whole run afterwards.
fn judge_worker(e: &Retired, inputs: &Inputs<'_>, now: i64) -> (Bucket, String) {
    let live = inputs.live;
    if !live.workers_listed {
        return (
            Bucket::Held,
            "Workers, their custom domains or Durable Object namespaces couldn't be listed, so nothing is deleted".into(),
        );
    }
    if !live.workers.iter().any(|w| w.name == e.name) {
        return (
            Bucket::Gone,
            "no longer live: the sweep sets `deleted`".into(),
        );
    }
    for d in domains_of(live, &e.name) {
        let retired = inputs.entries.iter().any(|r| {
            r.deleted.is_empty()
                && !r.url.is_empty()
                && host(&r.url).eq_ignore_ascii_case(&d.hostname)
                && retire::day_number(&r.delete_after).is_some_and(|after| now > after)
        });
        if !retired {
            return (
                Bucket::Held,
                format!(
                    "its custom domain {} isn't a retired entry past delete_after: retire the domain first",
                    d.hostname
                ),
            );
        }
    }
    let has_namespaces = live.namespaces.iter().any(|n| n.script == e.name);
    if has_namespaces {
        if !live.containers_listed {
            return (
                Bucket::Held,
                "it has Durable Objects and Containers applications couldn't be listed".into(),
            );
        }
        if live.containers.iter().any(|c| c.namespace_id.is_empty()) {
            return (
                Bucket::Held,
                "it has Durable Objects and a Containers application's namespace couldn't be read"
                    .into(),
            );
        }
    }
    let n = domains_of(live, &e.name).len();
    let reason = if n == 0 {
        "no custom domains".to_string()
    } else {
        format!("its {n} retired custom domains go first")
    };
    (Bucket::Delete, reason)
}

fn container<'a>(live: &'a Live, name: &str) -> Option<&'a ContainerApp> {
    live.containers.iter().find(|c| c.name == name)
}

/// A Containers application is deleted only while nothing runs on it: an
/// instance still active, starting or scheduling means something still
/// starts it, and an unreadable count holds it the same way.
fn judge_container(e: &Retired, live: &Live) -> (Bucket, String) {
    if !live.containers_listed {
        return (
            Bucket::Held,
            "Containers applications couldn't be listed, so nothing is deleted".into(),
        );
    }
    let Some(app) = container(live, &e.name) else {
        return (
            Bucket::Gone,
            "no longer live: the sweep sets `deleted`".into(),
        );
    };
    if app.id.is_empty() {
        return (Bucket::Held, "the listing gave no application id".into());
    }
    match app.live_instances {
        None => (Bucket::Held, "its instance count couldn't be read".into()),
        Some(0) => (Bucket::Delete, "no running instances".into()),
        Some(n) => (
            Bucket::Held,
            format!("{n} instances still running: something still starts it"),
        ),
    }
}

fn judge_pages(e: &Retired, live: &Live, now: i64) -> (Bucket, String) {
    if !live.pages_listed {
        return (
            Bucket::Held,
            "Pages projects couldn't be listed, so nothing is deleted".into(),
        );
    }
    let Some(project) = live.pages.iter().find(|p| p.name == e.name) else {
        return (
            Bucket::Gone,
            "no longer live: the sweep sets `deleted`".into(),
        );
    };
    let mut newest: Option<i64> = None;
    for d in project
        .deployments
        .iter()
        .filter(|d| d.environment == "production")
    {
        let Some(day) = retire::day_number(&d.created_on) else {
            return (
                Bucket::Held,
                format!("production deployment {} has no readable date", d.id),
            );
        };
        newest = Some(newest.map_or(day, |n| n.max(day)));
    }
    match newest {
        Some(day) if now - day <= RECENT_DEPLOY_DAYS => (
            Bucket::Held,
            format!(
                "a production deployment {} days ago: something still deploys to it",
                now - day
            ),
        ),
        Some(day) => (
            Bucket::Delete,
            format!("last production deployment {} days ago", now - day),
        ),
        None => (Bucket::Delete, "no production deployments".into()),
    }
}

/// Whether a text names the entry: its url (with or without the scheme),
/// or its name as a whole word unless `match_name` is false.
pub fn mentions(text: &str, e: &Retired) -> bool {
    let url = e.url.trim().trim_end_matches('/');
    if !url.is_empty() {
        let bare = url.split_once("://").map_or(url, |(_, r)| r);
        if text.contains(bare) {
            return true;
        }
    }
    e.match_name && !e.name.is_empty() && has_word(text, &e.name)
}

fn has_word(text: &str, word: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !before.is_some_and(part) && !after.is_some_and(part)
    })
}

/// The run summary, in Markdown.
pub fn render(plan: &Plan) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "### Retired resources ({})\n", plan.today);
    let _ = writeln!(
        s,
        "- To delete: {}\n- Held by a guard: {}\n- Not due yet: {}\n- Already gone: {}\n- Delete by hand: {}\n- Done earlier: {}",
        plan.delete.len(),
        plan.held.len(),
        plan.pending.len(),
        plan.gone.len(),
        plan.manual.len(),
        plan.done
    );
    let groups = [
        ("Delete", &plan.delete),
        ("Held", &plan.held),
        ("Not due", &plan.pending),
        ("Gone", &plan.gone),
        ("By hand", &plan.manual),
    ];
    if groups.iter().all(|(_, items)| items.is_empty()) {
        return s;
    }
    s.push_str("\n| Outcome | Kind | Name | Why |\n| --- | --- | --- | --- |\n");
    for (label, items) in groups {
        for i in items {
            let _ = writeln!(s, "| {label} | {} | `{}` | {} |", i.kind, i.name, i.reason);
        }
    }
    s
}

fn load_entries(root: &Path) -> Result<Vec<Retired>> {
    let path = root.join(sweep::RESOURCES);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let entries: Entries = toml::from_str(&std::fs::read_to_string(&path)?)
        .with_context(|| format!("reading {}", sweep::RESOURCES))?;
    Ok(entries.retired)
}

/// Every tracked human task file (`issues/human/` in any folder), except
/// the folder READMEs.
fn load_human(root: &Path) -> Result<Vec<HumanIssue>> {
    let out = Command::new("git")
        .args(["ls-files", "--", "*issues/human/*.md"])
        .current_dir(root)
        .output()
        .context("running git ls-files")?;
    if !out.status.success() {
        bail!("git ls-files failed in {}", root.display());
    }
    let mut issues = Vec::new();
    for path in String::from_utf8_lossy(&out.stdout).lines() {
        if path.ends_with("/README.md") || !root.join(path).is_file() {
            continue;
        }
        let text =
            std::fs::read_to_string(root.join(path)).with_context(|| format!("reading {path}"))?;
        issues.push(HumanIssue {
            path: path.to_string(),
            text,
        });
    }
    Ok(issues)
}

/// Read the files, write the plan as JSON to `json` when given, and return
/// it.
pub fn run(
    root: &Path,
    live: &Path,
    claims: &Path,
    today: Option<&str>,
    json: Option<&Path>,
) -> Result<Plan> {
    let text =
        std::fs::read_to_string(live).with_context(|| format!("reading {}", live.display()))?;
    let live: Live =
        serde_json::from_str(&text).with_context(|| format!("parsing {}", live.display()))?;
    let tsv =
        std::fs::read_to_string(claims).with_context(|| format!("reading {}", claims.display()))?;
    let claimed = sweep::load_claims(root, &tsv)?.claimed;
    let entries = load_entries(root)?;
    let human = load_human(root)?;
    let today = today.map_or_else(new_issue::today, str::to_string);
    let plan = plan(
        &Inputs {
            entries: &entries,
            claimed: &claimed,
            live: &live,
            human: &human,
        },
        &today,
    )?;
    if let Some(path) = json {
        std::fs::write(path, serde_json::to_string_pretty(&plan)?)
            .with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retire::Deployment;

    fn entry(kind: &str, name: &str, url: &str, after: &str) -> Retired {
        Retired {
            kind: kind.into(),
            name: name.into(),
            url: url.into(),
            replaced_by: String::new(),
            match_name: true,
            delete_after: after.into(),
            deleted: String::new(),
        }
    }

    fn project(name: &str, prod: &[&str]) -> PagesProject {
        PagesProject {
            name: name.into(),
            canonical: String::new(),
            deployments: prod
                .iter()
                .enumerate()
                .map(|(i, c)| Deployment {
                    id: format!("d{i}"),
                    environment: "production".into(),
                    branch: "main".into(),
                    created_on: (*c).into(),
                })
                .collect(),
        }
    }

    fn listed(pages: Vec<PagesProject>) -> Live {
        Live {
            pages_listed: true,
            pages,
            ..Live::default()
        }
    }

    fn with_apps(apps: &[(&str, Option<u64>)]) -> Live {
        Live {
            containers_listed: true,
            containers: apps
                .iter()
                .map(|(name, live)| ContainerApp {
                    id: format!("id-{name}"),
                    name: (*name).into(),
                    live_instances: *live,
                    namespace_id: String::new(),
                })
                .collect(),
            ..Live::default()
        }
    }

    #[test]
    fn an_idle_due_container_app_is_deleted_by_id() {
        let p = run_plan(
            &[entry("container", "jhr-old", "", "2026-12-01")],
            &with_apps(&[("jhr-old", Some(0)), ("jhr-new", Some(1))]),
            &[],
        );
        assert_eq!(names(&p.delete), ["jhr-old"]);
        assert_eq!(p.delete[0].id, "id-jhr-old");
        assert!(p.manual.is_empty());
    }

    #[test]
    fn a_running_or_unreadable_container_app_is_held() {
        let p = run_plan(
            &[entry("container", "jhr-old", "", "2026-12-01")],
            &with_apps(&[("jhr-old", Some(2))]),
            &[],
        );
        assert_eq!(names(&p.held), ["jhr-old"]);
        assert!(p.held[0].reason.contains("2 instances still running"));
        let p = run_plan(
            &[entry("container", "jhr-old", "", "2026-12-01")],
            &with_apps(&[("jhr-old", None)]),
            &[],
        );
        assert_eq!(names(&p.held), ["jhr-old"]);
    }

    #[test]
    fn containers_not_listed_hold_and_a_missing_app_is_gone() {
        let e = [entry("container", "jhr-old", "", "2026-12-01")];
        let p = run_plan(&e, &listed(vec![]), &[]);
        assert_eq!(names(&p.held), ["jhr-old"]);
        assert!(p.held[0].reason.contains("couldn't be listed"));
        let p = run_plan(&e, &with_apps(&[]), &[]);
        assert_eq!(names(&p.gone), ["jhr-old"]);
        assert!(p.gone[0].id.is_empty());
    }

    #[test]
    fn a_container_app_still_claimed_on_main_is_held() {
        let claimed = BTreeSet::from([("container".to_string(), "jhr-old".to_string())]);
        let entries = [entry("container", "jhr-old", "", "2026-12-01")];
        let live = with_apps(&[("jhr-old", Some(0))]);
        let p = plan(
            &Inputs {
                entries: &entries,
                claimed: &claimed,
                live: &live,
                human: &[],
            },
            "2026-12-07",
        )
        .unwrap();
        assert_eq!(names(&p.held), ["jhr-old"]);
        assert!(p.held[0].reason.contains("claimed"));
    }

    const OLD_WORKER: &str = "https://old-live.example.workers.dev";

    /// One Worker `old-live` with a Durable Object namespace `ns-old`, a
    /// custom domain on `old-live.example.com`, and the application
    /// `jhr-app` bound to its namespace.
    fn worker_live(app_instances: Option<u64>) -> Live {
        Live {
            containers_listed: true,
            containers: vec![ContainerApp {
                id: "id-jhr-app".into(),
                name: "jhr-app".into(),
                live_instances: app_instances,
                namespace_id: "ns-old".into(),
            }],
            workers_listed: true,
            workers: vec![
                WorkerScript {
                    name: "old-live".into(),
                },
                WorkerScript {
                    name: "new-live".into(),
                },
            ],
            worker_domains: vec![
                WorkerDomain {
                    id: "dom-1".into(),
                    hostname: "old-live.example.com".into(),
                    service: "old-live".into(),
                },
                WorkerDomain {
                    id: "dom-2".into(),
                    hostname: "api.example.com".into(),
                    service: "new-live".into(),
                },
            ],
            namespaces: vec![
                Namespace {
                    id: "ns-old".into(),
                    script: "old-live".into(),
                },
                Namespace {
                    id: "ns-new".into(),
                    script: "new-live".into(),
                },
            ],
            ..Live::default()
        }
    }

    fn worker_entries(domain_after: &str, app_after: &str) -> Vec<Retired> {
        vec![
            entry("worker", "old-live", OLD_WORKER, "2026-12-01"),
            entry(
                DOMAIN_KIND,
                "example_com_old_live",
                "https://old-live.example.com",
                domain_after,
            ),
            entry("container", "jhr-app", "", app_after),
        ]
    }

    #[test]
    fn a_due_worker_goes_after_its_bound_app_with_its_retired_domains() {
        let p = run_plan(
            &worker_entries("2026-12-01", "2026-12-01"),
            &worker_live(Some(0)),
            &[],
        );
        assert_eq!(names(&p.delete), ["old-live", "jhr-app"]);
        let w = &p.delete[0];
        assert_eq!(w.domains.len(), 1);
        assert_eq!(w.domains[0].id, "dom-1");
        assert_eq!(w.domains[0].hostname, "old-live.example.com");
        // The domain itself is removed with its Worker, not on its own.
        assert_eq!(names(&p.manual), ["example_com_old_live"]);
        let json = serde_json::to_value(&p).unwrap();
        assert!(json["delete"][0]["domains"][0].get("service").is_none());
    }

    #[test]
    fn a_worker_waits_for_a_bound_app_that_isnt_deleted_this_run() {
        // The application is still running.
        let p = run_plan(
            &worker_entries("2026-12-01", "2026-12-01"),
            &worker_live(Some(1)),
            &[],
        );
        assert_eq!(names(&p.held), ["jhr-app", "old-live"]);
        assert!(p.held[1].reason.contains("`jhr-app` is still bound"));
        assert!(p.held[1].domains.is_empty());
        // The application isn't due yet.
        let p = run_plan(
            &worker_entries("2026-12-01", "2026-12-30"),
            &worker_live(Some(0)),
            &[],
        );
        assert_eq!(names(&p.held), ["old-live"]);
        // The application was never retired.
        let p = run_plan(
            &worker_entries("2026-12-01", "2026-12-01")[..2],
            &worker_live(Some(0)),
            &[],
        );
        assert_eq!(names(&p.held), ["old-live"]);
    }

    #[test]
    fn a_worker_with_a_custom_domain_not_retired_and_due_is_held() {
        let p = run_plan(
            &worker_entries("2026-12-30", "2026-12-01"),
            &worker_live(Some(0)),
            &[],
        );
        assert_eq!(names(&p.held), ["old-live"]);
        assert!(p.held[0].reason.contains("old-live.example.com"));
        let mut entries = worker_entries("2026-12-01", "2026-12-01");
        entries.remove(1);
        let p = run_plan(&entries, &worker_live(Some(0)), &[]);
        assert_eq!(names(&p.held), ["old-live"]);
    }

    #[test]
    fn workers_not_listed_hold_and_a_missing_worker_is_gone() {
        let mut live = worker_live(Some(0));
        live.workers_listed = false;
        let p = run_plan(&worker_entries("2026-12-01", "2026-12-01"), &live, &[]);
        assert_eq!(names(&p.held), ["old-live"]);
        assert!(p.held[0].reason.contains("couldn't be listed"));
        let mut live = worker_live(Some(0));
        live.workers.retain(|w| w.name != "old-live");
        live.worker_domains.retain(|d| d.service != "old-live");
        let p = run_plan(&worker_entries("2026-12-01", "2026-12-01"), &live, &[]);
        assert_eq!(names(&p.gone), ["old-live", "example_com_old_live"]);
        assert_eq!(names(&p.delete), ["jhr-app"]);
    }

    #[test]
    fn a_worker_with_durable_objects_holds_when_bindings_are_unknown() {
        let mut live = worker_live(Some(0));
        live.containers_listed = false;
        let p = run_plan(&worker_entries("2026-12-01", "2026-12-01"), &live, &[]);
        assert!(names(&p.held).contains(&"old-live"));
        let mut live = worker_live(Some(0));
        live.containers[0].namespace_id.clear();
        let p = run_plan(&worker_entries("2026-12-01", "2026-12-01"), &live, &[]);
        assert!(names(&p.held).contains(&"old-live"));
        assert!(p.held[0].reason.contains("namespace couldn't be read"));
    }

    #[test]
    fn a_worker_named_in_an_open_human_task_or_claimed_is_held() {
        let human = [HumanIssue {
            path: "issues/human/move-key.md".into(),
            text: "Delete the key on `old-live` first.".into(),
        }];
        let p = run_plan(
            &worker_entries("2026-12-01", "2026-12-01"),
            &worker_live(Some(0)),
            &human,
        );
        assert!(names(&p.held).contains(&"old-live"));
        let claimed = BTreeSet::from([("worker".to_string(), "old-live".to_string())]);
        let entries = worker_entries("2026-12-01", "2026-12-01");
        let live = worker_live(Some(0));
        let p = plan(
            &Inputs {
                entries: &entries,
                claimed: &claimed,
                live: &live,
                human: &[],
            },
            "2026-12-07",
        )
        .unwrap();
        assert!(names(&p.held).contains(&"old-live"));
        assert!(p.held[0].reason.contains("claimed"));
    }

    #[test]
    fn host_strips_scheme_path_and_port() {
        assert_eq!(host("https://a.example.com/x?y"), "a.example.com");
        assert_eq!(host("a.example.com:443"), "a.example.com");
        assert_eq!(host(" http://b.example.com "), "b.example.com");
    }

    fn run_plan(entries: &[Retired], live: &Live, human: &[HumanIssue]) -> Plan {
        let claimed = BTreeSet::new();
        plan(
            &Inputs {
                entries,
                claimed: &claimed,
                live,
                human,
            },
            "2026-12-07",
        )
        .unwrap()
    }

    fn names(items: &[Item]) -> Vec<&str> {
        items.iter().map(|i| i.name.as_str()).collect()
    }

    const OLD: &str = "https://old.pages.dev";

    #[test]
    fn a_due_unclaimed_quiet_pages_project_is_deleted() {
        let live = listed(vec![project("old", &["2026-11-20T10:00:00Z"])]);
        let p = run_plan(&[entry("pages", "old", OLD, "2026-12-05")], &live, &[]);
        assert_eq!(names(&p.delete), ["old"]);
        assert!(p.delete[0].reason.contains("17 days ago"));
    }

    #[test]
    fn nothing_is_deleted_on_or_before_delete_after() {
        let live = listed(vec![project("old", &[])]);
        let p = run_plan(&[entry("pages", "old", OLD, "2026-12-07")], &live, &[]);
        assert!(p.delete.is_empty());
        assert_eq!(names(&p.pending), ["old"]);
    }

    #[test]
    fn a_claim_on_main_holds_it() {
        let live = listed(vec![project("old", &[])]);
        let claimed = BTreeSet::from([("pages".to_string(), "old".to_string())]);
        let entries = [entry("pages", "old", OLD, "2026-12-01")];
        let p = plan(
            &Inputs {
                entries: &entries,
                claimed: &claimed,
                live: &live,
                human: &[],
            },
            "2026-12-07",
        )
        .unwrap();
        assert_eq!(names(&p.held), ["old"]);
        assert!(p.held[0].reason.contains("claimed"));
    }

    #[test]
    fn a_worker_of_the_same_name_is_not_a_claim_on_the_pages_project() {
        let live = listed(vec![project("shared-name", &[])]);
        let claimed = BTreeSet::from([("worker".to_string(), "shared-name".to_string())]);
        let mut e = entry(
            "pages",
            "shared-name",
            "https://shared-name.pages.dev",
            "2026-12-05",
        );
        e.replaced_by = "shared-name".into();
        let entries = [e];
        let p = plan(
            &Inputs {
                entries: &entries,
                claimed: &claimed,
                live: &live,
                human: &[],
            },
            "2026-12-07",
        )
        .unwrap();
        assert_eq!(names(&p.delete), ["shared-name"]);
    }

    #[test]
    fn an_unclaimed_replacement_holds_it() {
        let live = listed(vec![project("old", &[])]);
        let mut e = entry("pages", "old", OLD, "2026-12-01");
        e.replaced_by = "jimhillr-new".into();
        let p = run_plan(&[e], &live, &[]);
        assert_eq!(names(&p.held), ["old"]);
        assert!(p.held[0].reason.contains("jimhillr-new"));
    }

    #[test]
    fn a_production_deploy_in_the_last_7_days_holds_it() {
        let live = listed(vec![project(
            "old",
            &["2026-10-01T00:00:00Z", "2026-11-30T23:00:00Z"],
        )]);
        let p = run_plan(&[entry("pages", "old", OLD, "2026-12-01")], &live, &[]);
        assert_eq!(names(&p.held), ["old"]);
        assert!(p.held[0].reason.contains("7 days ago"));
        // Eight days is quiet enough.
        let live = listed(vec![project("old", &["2026-11-29T23:00:00Z"])]);
        let p = run_plan(&[entry("pages", "old", OLD, "2026-12-01")], &live, &[]);
        assert_eq!(names(&p.delete), ["old"]);
    }

    #[test]
    fn previews_do_not_count_as_deploys() {
        let mut proj = project("old", &[]);
        proj.deployments.push(Deployment {
            id: "p".into(),
            environment: "preview".into(),
            branch: "x".into(),
            created_on: "2026-12-06T00:00:00Z".into(),
        });
        let p = run_plan(
            &[entry("pages", "old", OLD, "2026-12-01")],
            &listed(vec![proj]),
            &[],
        );
        assert_eq!(names(&p.delete), ["old"]);
    }

    #[test]
    fn an_unreadable_deploy_date_holds_it() {
        let live = listed(vec![project("old", &["soon"])]);
        let p = run_plan(&[entry("pages", "old", OLD, "2026-12-01")], &live, &[]);
        assert_eq!(names(&p.held), ["old"]);
    }

    #[test]
    fn an_open_human_task_naming_it_holds_it() {
        let live = listed(vec![project("old", &[])]);
        let human = [HumanIssue {
            path: "issues/human/remove-auth0-urls.md".into(),
            text: "Remove https://old.pages.dev/callback from Auth0.".into(),
        }];
        let p = run_plan(&[entry("pages", "old", OLD, "2026-12-01")], &live, &human);
        assert_eq!(names(&p.held), ["old"]);
        assert!(
            p.held[0]
                .reason
                .contains("issues/human/remove-auth0-urls.md")
        );
    }

    #[test]
    fn mentions_matches_the_url_or_the_whole_name() {
        let mut e = entry(
            "pages",
            "cahokia-web",
            "https://cahokia-web.pages.dev/",
            "x",
        );
        assert!(mentions("delete cahokia-web.pages.dev now", &e));
        assert!(mentions("the `cahokia-web` project", &e));
        assert!(!mentions("the jimhillr-cahokia-web project", &e));
        assert!(!mentions("cahokia-webapp", &e));
        e.match_name = false;
        assert!(!mentions("the `cahokia-web` project", &e));
        assert!(mentions("https://cahokia-web.pages.dev", &e));
    }

    #[test]
    fn an_unlisted_account_holds_everything() {
        let p = run_plan(
            &[entry("pages", "old", OLD, "2026-12-01")],
            &Live::default(),
            &[],
        );
        assert_eq!(names(&p.held), ["old"]);
        assert!(p.gone.is_empty());
    }

    #[test]
    fn a_project_no_longer_live_is_gone() {
        let p = run_plan(
            &[entry("pages", "old", OLD, "2026-12-01")],
            &listed(vec![]),
            &[],
        );
        assert_eq!(names(&p.gone), ["old"]);
    }

    #[test]
    fn other_kinds_are_left_for_a_person() {
        let p = run_plan(
            &[entry("d1", "old-db", "", "2026-12-01")],
            &listed(vec![]),
            &[],
        );
        assert_eq!(names(&p.manual), ["old-db"]);
    }

    #[test]
    fn done_entries_and_bad_dates() {
        let mut done = entry("pages", "a", "", "2026-12-01");
        done.deleted = "2026-12-02".into();
        let bad = entry("pages", "b", "", "next week");
        let p = run_plan(&[done, bad], &listed(vec![project("a", &[])]), &[]);
        assert_eq!(p.done, 1);
        assert_eq!(names(&p.held), ["b"]);
        assert!(p.delete.is_empty());
    }

    #[test]
    fn a_bad_today_is_an_error() {
        let claimed = BTreeSet::new();
        let live = Live::default();
        let inputs = Inputs {
            entries: &[],
            claimed: &claimed,
            live: &live,
            human: &[],
        };
        assert!(plan(&inputs, "soon").is_err());
    }

    #[test]
    fn render_lists_every_outcome() {
        let live = listed(vec![project("old", &[])]);
        let entries = [
            entry("pages", "old", OLD, "2026-12-01"),
            entry("pages", "later", "", "2026-12-30"),
        ];
        let text = render(&run_plan(&entries, &live, &[]));
        assert!(text.contains("- To delete: 1"));
        assert!(text.contains("| Delete | pages | `old` | no production deployments |"));
        assert!(text.contains("| Not due | pages | `later` | deleted after 2026-12-30 |"));
        let empty = render(&run_plan(&[], &live, &[]));
        assert!(!empty.contains("| Outcome |"));
    }

    #[test]
    fn run_reads_the_repo_and_writes_the_plan() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .args(args)
                    .current_dir(root)
                    .output()
                    .unwrap()
                    .status
                    .success()
            );
        };
        git(&["init", "-q"]);
        std::fs::create_dir_all(root.join("standards")).unwrap();
        std::fs::create_dir_all(root.join("issues/human")).unwrap();
        std::fs::write(
            root.join(sweep::RESOURCES),
            "[[retired]]\nkind = \"pages\"\nname = \"old\"\nurl = \"https://old.pages.dev\"\ndelete_after = \"2026-12-01\"\n\n[[retired]]\nkind = \"pages\"\nname = \"other\"\nurl = \"https://other.pages.dev\"\ndelete_after = \"2026-12-01\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("issues/human/remove-urls.md"),
            "Remove other.pages.dev from Auth0.",
        )
        .unwrap();
        std::fs::write(root.join("issues/human/README.md"), "old other").unwrap();
        git(&["add", "-A"]);
        let live = root.join("live.json");
        std::fs::write(
            &live,
            r#"{"pages_listed":true,"pages":[{"name":"old"},{"name":"other"}]}"#,
        )
        .unwrap();
        let claims = root.join("claims.tsv");
        std::fs::write(&claims, "worker\told\n").unwrap();
        let out = root.join("plan.json");
        let p = run(root, &live, &claims, Some("2026-12-07"), Some(&out)).unwrap();
        assert_eq!(names(&p.delete), ["old"]);
        assert_eq!(names(&p.held), ["other"]);
        let written: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(out).unwrap()).unwrap();
        assert_eq!(written["delete"][0]["name"], "old");
    }
}
