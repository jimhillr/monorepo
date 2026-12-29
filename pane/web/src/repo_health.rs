//! The Repo health lights on Today and their drill-down on the Health page
//! (pane decision 0003). The checks are the rows of
//! `standards/repo-health.toml`, the same file the root README's Repo health
//! tables are written from, so pane and the README always list the same
//! checks in the same domains. Each check's light comes from pane's
//! read-only API, `GET /api/v1/checks`, which agents read too.

use dioxus::prelude::*;
use pane_model::job_runs::{github_page, startable};
use pane_model::lights::{self, CHECKS_URL, CheckLight, Report};
use pane_model::repo_health::{Domain, RepoHealth, Row, anchor};
use pane_model::{Health, Snapshot};

use crate::address::Link;
use crate::requirements::health_class;
use crate::run_now::{RunNow, RunOnGithub};
use crate::scope::{repo_wide_hidden, use_scope};
use crate::{Route, markdown, nav, view};

/// The lights as loaded: `None` while loading, then the report or why it
/// couldn't be read.
pub type Lights = Option<Result<Report, String>>;

pub async fn load_lights() -> Result<Report, String> {
    let response = gloo_net::http::Request::get(CHECKS_URL)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.ok() {
        return Err(format!("{CHECKS_URL} returned {}", response.status()));
    }
    let text = response.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str::<Report>(&text).map_err(|e| e.to_string())
}

/// One row's light from the report, whether it is red for missing data,
/// why, and the run behind it; grey with why when there is none.
fn row_light(lights: &Lights, row: &Row) -> (Health, bool, String, Option<String>) {
    let id = anchor(&row.area);
    match lights {
        None => (Health::Grey, false, "loading…".into(), None),
        Some(Err(_)) => (Health::Grey, false, "couldn't read the lights".into(), None),
        Some(Ok(report)) => report.checks.iter().find(|c| c.id == id).map_or_else(
            || {
                (
                    Health::Grey,
                    false,
                    "not in pane's last deploy yet".into(),
                    None,
                )
            },
            |c: &CheckLight| (c.light, c.missing_data, c.reason.clone(), c.run_url.clone()),
        ),
    }
}

/// The worst light in a domain, and whether every red in it is only for
/// missing data (so the domain says "No report", not "Failing").
fn domain_light(lights: &Lights, domain: &Domain) -> (Health, bool) {
    let all: Vec<(Health, bool)> = domain
        .row
        .iter()
        .map(|r| {
            let (light, missing, _, _) = row_light(lights, r);
            (light, missing)
        })
        .collect();
    let worst = all.iter().map(|(l, _)| *l).max().unwrap_or(Health::Grey);
    let missing = all.iter().filter(|(l, _)| *l == worst).all(|(_, m)| *m);
    (worst, worst == Health::Red && missing)
}

/// A traffic light: a coloured dot and a word, so colour is never the only
/// cue. Red for missing data says "No report", so it isn't read as a failing
/// test.
#[component]
fn Light(light: Health, #[props(default)] missing: bool) -> Element {
    let class = health_class(light);
    let word = lights::word(light, missing);
    rsx! {
        span { class: "light light-{class}", "data-light": "{class}",
            span { class: "dot", "aria-hidden": "true" }
            "{word}"
        }
    }
}

/// What the lights say overall, or why they couldn't load.
#[component]
fn Overall(lights: Lights, mut reload: Resource<Result<Report, String>>) -> Element {
    match lights {
        None => rsx! { p { class: "muted", "Loading the lights…" } },
        Some(Err(e)) => rsx! {
            // A status, not an alert: the rest of the page is fine, and the
            // lights say Unknown rather than pretend.
            div { class: "lights-error", role: "status", "data-testid": "lights-error",
                p { "Couldn't read the lights, so every check shows Unknown." }
                p { class: "muted", "{e}" }
                button { r#type: "button", class: "action", onclick: move |_| reload.restart(), "Try again" }
            }
        },
        Some(Ok(report)) => {
            let [green, amber, red, no_report, grey] = lights::counts(&report.checks);
            let overall_missing = report.overall == Health::Red && red == 0;
            let checked = lights::parse_time(&report.generated_at)
                .and_then(|at| {
                    u64::try_from(crate::now())
                        .ok()
                        .map(|now| now.saturating_sub(at))
                })
                .map_or_else(|| report.generated_at.clone(), lights::describe_age);
            rsx! {
                p { class: "overall", "data-testid": "health-overall",
                    Light { light: report.overall, missing: overall_missing }
                    " {green} healthy, {amber} to look at soon, {red} failing, {no_report} with no report, {grey} unknown. "
                    span { class: "muted", "Checked {checked}. Each check's job reports to pane when it finishes; a late report turns its light red as No report." }
                }
            }
        }
    }
}

/// The pane page a row drills into, and its name in the nav.
fn pane_page(route: &str) -> Option<(Route, &'static str)> {
    let target: Route = route.parse().ok()?;
    let label = nav()
        .into_iter()
        .find(|(r, _)| *r == target)
        .map_or("Open", |(_, label)| label);
    Some((target, label))
}

/// The lights of only the checks shown, so the counts and the overall light
/// are the filter's.
fn shown(lights: Lights, health: &RepoHealth) -> Lights {
    lights.map(|l| l.map(|report| lights::only(&report, health)))
}

/// The top-level summary on Today: one card per domain, a light per check.
/// Today loads the lights, since its roll-up reads them too.
#[component]
pub fn Summary(snapshot: Snapshot, reload: Resource<Result<Report, String>>) -> Element {
    let health: RepoHealth = snapshot.repo_health;
    let lights = shown(reload.read().clone(), &health);
    if health.domain.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "group", "data-testid": "today-health",
            h2 {
                "Repo health "
                span { class: "muted count", "{health.rows()} checks" }
            }
            Overall { lights: lights.clone(), reload }
            p { class: "muted",
                "The same checks as the README. "
                Link { to: Route::Health {}, "Open a domain" }
                " for why each light is its colour and what red means."
            }
            ul { class: "domains",
                for domain in health.domain {
                    li { key: "{domain.name}", class: "domain-card", "data-testid": "health-domain",
                        Link { class: "domain-name", to: Route::Health {},
                            span { "{domain.name}" }
                            {
                                let (light, missing) = domain_light(&lights, &domain);
                                rsx! { Light { light, missing } }
                            }
                        }
                        ul { class: "lights",
                            for row in domain.row.iter() {
                                li { key: "{row.area}", "data-testid": "health-light",
                                    span { class: "check-name", "{row.area}" }
                                    {
                                        let (light, missing, _, _) = row_light(&lights, row);
                                        rsx! { Light { light, missing } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The Health page: every domain, and every check with its light and why.
#[component]
pub fn Detail(snapshot: Snapshot) -> Element {
    let reload = use_resource(load_lights);
    let commit = snapshot.commit.clone();
    let health = snapshot.repo_health;
    let lights = shown(reload.read().clone(), &health);
    let repo_wide_hidden = repo_wide_hidden(&use_scope().read());
    rsx! {
        p {
            "Every check that guards the repo or one of its projects, grouped by domain, with a light from the latest report its job sent from "
            code { "main" }
            ". The README lists the same checks, from the same file ("
            code { "{pane_model::repo_health::SOURCE}" }
            "). Agents read these lights from "
            code { "{CHECKS_URL}" }
            "."
        }
        if !health.domain.is_empty() {
            Overall { lights: lights.clone(), reload }
        } else if use_scope().read().is_all() {
            p { class: "muted", "This snapshot has no repo health checks." }
        } else {
            p { "data-testid": "health-none-shown", "No health check is about only the projects shown." }
        }
        if repo_wide_hidden {
            p { class: "muted", "data-testid": "health-repo-wide-hidden",
                "Checks that cover several projects show with Repo-wide or the dev plane."
            }
        }
        nav { class: "domain-index",
            for domain in health.domain.iter() {
                a { key: "{domain.name}", href: "#{anchor(&domain.name)}", "{domain.name}" }
            }
        }
        for domain in health.domain {
            DomainSection { key: "{domain.name}", domain, commit: commit.clone(), lights: lights.clone(), reload }
        }
    }
}

#[component]
fn DomainSection(
    domain: Domain,
    commit: String,
    lights: Lights,
    reload: Resource<Result<Report, String>>,
) -> Element {
    let id = anchor(&domain.name);
    let (light, missing) = domain_light(&lights, &domain);
    rsx! {
        section { class: "group", id: "{id}", "data-testid": "health-section",
            h2 { Light { light, missing } " {domain.name} " span { class: "muted count", "{domain.row.len()}" } }
            p { class: "muted", "{domain.summary}" }
            ul { class: "rows",
                for row in domain.row {
                    CheckRow { key: "{row.area}", row, commit: commit.clone(), lights: lights.clone(), reload }
                }
            }
        }
    }
}

#[component]
fn CheckRow(
    row: Row,
    commit: String,
    lights: Lights,
    mut reload: Resource<Result<Report, String>>,
) -> Element {
    let id = anchor(&row.area);
    let (light, missing, reason, run_url) = row_light(&lights, &row);
    let checks = markdown::to_html(&row.checks, "README.md", &commit);
    let red = markdown::to_html(&row.red, "README.md", &commit);
    let runs = markdown::to_html(&format!("Runs: {}", row.runs), "README.md", &commit);
    let page = row.pane.as_deref().and_then(pane_page);
    let starts: Vec<_> = row.job.iter().filter_map(|job| startable(job)).collect();
    let on_github = github_page(&row).map(str::to_owned);
    rsx! {
        li { id: "{id}", class: "check", "data-testid": "health-check",
            p { class: "row-text",
                Light { light, missing }
                " "
                strong { "{row.area}" }
                span { class: "muted", ": {reason}" }
                if let Some(url) = run_url {
                    " "
                    a { href: "{url}", target: "_blank", rel: "noopener", "Latest run" }
                }
            }
            div { class: "meta",
                span { "data-testid": "check-project", "{view::project_label(row.project.as_deref())}" }
            }
            div { class: "check-text muted", dangerous_inner_html: "{runs}" }
            if !starts.is_empty() {
                RunNow { jobs: starts, what: row.area.clone(), on_done: move |()| reload.restart() }
            }
            if let Some(page) = on_github {
                RunOnGithub { page, what: row.area.clone(), by_hand: row.by_hand.clone().unwrap_or_default() }
            }
            div { class: "check-text", dangerous_inner_html: "{checks}" }
            div { class: "check-text", strong { "Red means: " } span { dangerous_inner_html: "{red}" } }
            if let Some((to, label)) = page {
                p { "In pane: " Link { to, "{label}" } }
            }
        }
    }
}
