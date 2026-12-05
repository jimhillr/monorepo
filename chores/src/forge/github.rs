//! The GitHub adapter (REST API, plus GraphQL for the draft switch, which
//! REST can't do).

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use super::budget::Kind;
use super::client::Client;
use super::http::{Method, encode};
use super::mr::{Check, Checks, MrRef, NewMr, State, Status, Update, combine};

fn repo(c: &Client) -> String {
    format!("/repos/{}", c.repo.path)
}

fn mr_ref(v: &Value) -> Result<MrRef> {
    Ok(MrRef {
        number: v["number"].as_u64().context("PR without a number")?,
        url: v["html_url"].as_str().unwrap_or_default().to_string(),
    })
}

pub fn find_open(c: &Client, source: &str) -> Result<Option<MrRef>> {
    let owner = c.repo.path.split('/').next().unwrap_or_default();
    let list = c.get(&format!(
        "{}/pulls?state=open&head={}",
        repo(c),
        encode(&format!("{owner}:{source}"))
    ))?;
    list.as_array()
        .and_then(|a| a.first())
        .map(mr_ref)
        .transpose()
}

/// Labels, assignees and reviewers go on after the PR exists. A failure
/// there doesn't undo the PR, so it is reported and the rest carries on.
fn decorate(
    c: &Client,
    number: u64,
    labels: &[String],
    assignees: &[String],
    reviewers: &[String],
) {
    let steps = [
        (
            "labels",
            format!("{}/issues/{number}/labels", repo(c)),
            json!({ "labels": labels }),
            labels.is_empty(),
        ),
        (
            "assignees",
            format!("{}/issues/{number}/assignees", repo(c)),
            json!({ "assignees": assignees }),
            assignees.is_empty(),
        ),
        (
            "reviewers",
            format!("{}/pulls/{number}/requested_reviewers", repo(c)),
            json!({ "reviewers": reviewers }),
            reviewers.is_empty(),
        ),
    ];
    for (what, path, body, skip) in steps {
        if skip {
            continue;
        }
        if let Err(e) = c.write(Method::Post, &path, body) {
            eprintln!("chores forge: couldn't add {what} to #{number}: {e:#}");
        }
    }
}

pub fn create(c: &Client, mr: &NewMr) -> Result<MrRef> {
    let body = json!({
        "title": mr.title,
        "head": mr.source,
        "base": mr.target,
        "body": mr.body,
        "draft": mr.draft,
    });
    let path = format!("{}/pulls", repo(c));
    let made = mr_ref(
        &c.call(Method::Post, &path, Some(body), Kind::NewMr)?
            .json()?,
    )?;
    decorate(c, made.number, &mr.labels, &mr.assignees, &mr.reviewers);
    Ok(made)
}

fn set_draft(c: &Client, node_id: &str, draft: bool) -> Result<()> {
    let mutation = if draft {
        "mutation($id: ID!) { convertPullRequestToDraft(input: {pullRequestId: $id}) { clientMutationId } }"
    } else {
        "mutation($id: ID!) { markPullRequestReadyForReview(input: {pullRequestId: $id}) { clientMutationId } }"
    };
    let v = c.write(
        Method::Post,
        "/graphql",
        json!({ "query": mutation, "variables": { "id": node_id } }),
    )?;
    if let Some(errors) = v.get("errors") {
        bail!("GitHub GraphQL refused the draft change: {errors}");
    }
    Ok(())
}

pub fn update(c: &Client, number: u64, u: &Update) -> Result<MrRef> {
    let path = format!("{}/pulls/{number}", repo(c));
    let mut body = serde_json::Map::new();
    if let Some(t) = &u.title {
        body.insert("title".into(), json!(t));
    }
    if let Some(b) = &u.body {
        body.insert("body".into(), json!(b));
    }
    if u.close {
        body.insert("state".into(), json!("closed"));
    }
    let mut pr = if body.is_empty() {
        c.get(&path)?
    } else {
        c.write(Method::Patch, &path, Value::Object(body))?
    };
    if let Some(draft) = u.draft
        && pr["draft"].as_bool() != Some(draft)
    {
        set_draft(
            c,
            pr["node_id"].as_str().context("PR without a node_id")?,
            draft,
        )?;
        pr["draft"] = json!(draft);
    }
    decorate(c, number, &u.add_labels, &[], &[]);
    for label in &u.remove_labels {
        let label_path = format!("{}/issues/{number}/labels/{}", repo(c), encode(label));
        c.call(Method::Delete, &label_path, None, Kind::Write)?;
    }
    mr_ref(&pr)
}

pub fn comment(c: &Client, number: u64, text: &str) -> Result<String> {
    let v = c.write(
        Method::Post,
        &format!("{}/issues/{number}/comments", repo(c)),
        json!({ "body": text }),
    )?;
    Ok(v["html_url"].as_str().unwrap_or_default().to_string())
}

fn run_outcome(run: &Value) -> Checks {
    if run["status"] != "completed" {
        return Checks::Pending;
    }
    match run["conclusion"].as_str() {
        Some("success" | "neutral" | "skipped") => Checks::Passed,
        _ => Checks::Failed,
    }
}

fn status_outcome(state: &str) -> Checks {
    match state {
        "success" => Checks::Passed,
        "pending" => Checks::Pending,
        _ => Checks::Failed,
    }
}

fn head_checks(c: &Client, sha: &str) -> Result<(Checks, Vec<Check>)> {
    let runs = c.get(&format!(
        "{}/commits/{sha}/check-runs?per_page=100",
        repo(c)
    ))?;
    let statuses = c.get(&format!("{}/commits/{sha}/status", repo(c)))?;
    let mut outcomes = Vec::new();
    let mut open = Vec::new();
    for run in runs["check_runs"].as_array().into_iter().flatten() {
        let o = run_outcome(run);
        outcomes.push(o);
        if o != Checks::Passed {
            open.push(Check {
                name: run["name"].as_str().unwrap_or_default().to_string(),
                status: run["conclusion"]
                    .as_str()
                    .or_else(|| run["status"].as_str())
                    .unwrap_or_default()
                    .to_string(),
                url: run["html_url"].as_str().map(str::to_string),
            });
        }
    }
    for s in statuses["statuses"].as_array().into_iter().flatten() {
        let state = s["state"].as_str().unwrap_or_default();
        let o = status_outcome(state);
        outcomes.push(o);
        if o != Checks::Passed {
            open.push(Check {
                name: s["context"].as_str().unwrap_or_default().to_string(),
                status: state.to_string(),
                url: s["target_url"].as_str().map(str::to_string),
            });
        }
    }
    Ok((combine(&outcomes), open))
}

/// Logins whose latest review is an approval of `head`.
pub fn approvals(reviews: &Value, head: &str) -> Vec<String> {
    let mut latest: Vec<(String, String, String)> = Vec::new();
    for r in reviews.as_array().into_iter().flatten() {
        let login = r["user"]["login"].as_str().unwrap_or_default().to_string();
        let state = r["state"].as_str().unwrap_or_default().to_string();
        if state == "COMMENTED" || state == "PENDING" {
            continue;
        }
        let commit = r["commit_id"].as_str().unwrap_or_default().to_string();
        latest.retain(|(l, _, _)| *l != login);
        latest.push((login, state, commit));
    }
    latest
        .into_iter()
        .filter(|(_, state, commit)| state == "APPROVED" && commit == head)
        .map(|(login, _, _)| login)
        .collect()
}

pub fn status(c: &Client, number: u64) -> Result<Status> {
    let pr = c.get(&format!("{}/pulls/{number}", repo(c)))?;
    let head = pr["head"]["sha"].as_str().unwrap_or_default().to_string();
    let state = if pr["merged"] == true || !pr["merged_at"].is_null() {
        State::Merged
    } else if pr["state"] == "closed" {
        State::Closed
    } else {
        State::Open
    };
    let (checks, open_checks) = head_checks(c, &head)?;
    let reviews = c.get(&format!("{}/pulls/{number}/reviews?per_page=100", repo(c)))?;
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    Ok(Status {
        host: c.repo.host.clone(),
        number,
        url: text(&pr["html_url"]),
        title: text(&pr["title"]),
        state,
        draft: pr["draft"].as_bool().unwrap_or(false),
        source: text(&pr["head"]["ref"]),
        target: text(&pr["base"]["ref"]),
        approved_by: approvals(&reviews, &head),
        head,
        labels: pr["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| l["name"].as_str().map(str::to_string))
            .collect(),
        checks,
        open_checks,
        merge_state: pr["mergeable_state"].as_str().map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_latest_approval_of_the_head_counts() {
        let reviews = json!([
            {"user": {"login": "jimhillr"}, "state": "APPROVED", "commit_id": "old"},
            {"user": {"login": "jimhillr"}, "state": "COMMENTED", "commit_id": "new"},
            {"user": {"login": "pat"}, "state": "APPROVED", "commit_id": "new"},
            {"user": {"login": "sam"}, "state": "APPROVED", "commit_id": "new"},
            {"user": {"login": "sam"}, "state": "CHANGES_REQUESTED", "commit_id": "new"},
        ]);
        assert_eq!(approvals(&reviews, "new"), vec!["pat".to_string()]);
        assert!(approvals(&reviews, "old").contains(&"jimhillr".to_string()));
    }
}
