//! The GitLab adapter (REST API v4). Drafts are the `Draft: ` title prefix,
//! which is how GitLab itself marks them.

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use super::budget::Kind;
use super::client::Client;
use super::http::{Method, encode};
use super::mr::{Check, Checks, MrRef, NewMr, State, Status, Update, combine};

const DRAFT: &str = "Draft: ";

fn project(c: &Client) -> String {
    format!("/projects/{}", encode(&c.repo.path))
}

fn mr_ref(v: &Value) -> Result<MrRef> {
    Ok(MrRef {
        number: v["iid"].as_u64().context("MR without an iid")?,
        url: v["web_url"].as_str().unwrap_or_default().to_string(),
    })
}

pub fn find_open(c: &Client, source: &str) -> Result<Option<MrRef>> {
    let list = c.get(&format!(
        "{}/merge_requests?state=opened&source_branch={}",
        project(c),
        encode(source)
    ))?;
    list.as_array()
        .and_then(|a| a.first())
        .map(mr_ref)
        .transpose()
}

fn user_ids(c: &Client, logins: &[String]) -> Result<Vec<u64>> {
    logins
        .iter()
        .map(|login| {
            let found = c.get(&format!("/users?username={}", encode(login)))?;
            found
                .as_array()
                .and_then(|a| a.first())
                .and_then(|u| u["id"].as_u64())
                .with_context(|| format!("no GitLab user {login:?}"))
        })
        .collect()
}

pub fn with_draft(title: &str, draft: bool) -> String {
    let bare = strip_draft(title);
    if draft {
        format!("{DRAFT}{bare}")
    } else {
        bare.to_string()
    }
}

fn strip_draft(title: &str) -> &str {
    for prefix in ["Draft: ", "Draft:", "[Draft]", "(Draft)", "WIP: ", "[WIP]"] {
        if let Some(rest) = title.strip_prefix(prefix) {
            return rest.trim_start();
        }
    }
    title
}

pub fn create(c: &Client, mr: &NewMr) -> Result<MrRef> {
    let body = json!({
        "source_branch": mr.source,
        "target_branch": mr.target,
        "title": with_draft(&mr.title, mr.draft),
        "description": mr.body,
        "labels": mr.labels.join(","),
        "assignee_ids": user_ids(c, &mr.assignees)?,
        "reviewer_ids": user_ids(c, &mr.reviewers)?,
        "remove_source_branch": true,
        "squash": true,
    });
    let path = format!("{}/merge_requests", project(c));
    let v = c
        .call(Method::Post, &path, Some(body), Kind::NewMr)?
        .json()?;
    mr_ref(&v)
}

pub fn update(c: &Client, number: u64, u: &Update) -> Result<MrRef> {
    let path = format!("{}/merge_requests/{number}", project(c));
    let mut body = serde_json::Map::new();
    if u.draft.is_some() || u.title.is_some() {
        let current = c.get(&path)?;
        let title = match &u.title {
            Some(t) => t.clone(),
            None => current["title"].as_str().unwrap_or_default().to_string(),
        };
        let draft = u
            .draft
            .unwrap_or_else(|| current["draft"].as_bool().unwrap_or(false));
        body.insert("title".into(), json!(with_draft(&title, draft)));
    }
    if let Some(b) = &u.body {
        body.insert("description".into(), json!(b));
    }
    if !u.add_labels.is_empty() {
        body.insert("add_labels".into(), json!(u.add_labels.join(",")));
    }
    if !u.remove_labels.is_empty() {
        body.insert("remove_labels".into(), json!(u.remove_labels.join(",")));
    }
    if u.close {
        body.insert("state_event".into(), json!("close"));
    }
    let v = c.write(Method::Put, &path, Value::Object(body))?;
    mr_ref(&v)
}

pub fn comment(c: &Client, number: u64, text: &str) -> Result<String> {
    let path = format!("{}/merge_requests/{number}", project(c));
    let note = c.write(
        Method::Post,
        &format!("{path}/notes"),
        json!({ "body": text }),
    )?;
    let id = note["id"].as_u64().context("note without an id")?;
    let mr = c.get(&path)?;
    Ok(format!(
        "{}#note_{id}",
        mr["web_url"].as_str().unwrap_or_default()
    ))
}

fn outcome(status: &str) -> Checks {
    match status {
        "success" | "skipped" => Checks::Passed,
        "failed" | "canceled" => Checks::Failed,
        _ => Checks::Pending,
    }
}

fn pipeline_checks(c: &Client, pipeline: &Value) -> Result<(Checks, Vec<Check>)> {
    let Some(id) = pipeline["id"].as_u64() else {
        return Ok((Checks::None, Vec::new()));
    };
    let verdict = combine(&[outcome(pipeline["status"].as_str().unwrap_or_default())]);
    if verdict == Checks::Passed {
        return Ok((verdict, Vec::new()));
    }
    let jobs = c.get(&format!(
        "{}/pipelines/{id}/jobs?per_page=100&scope%5B%5D=failed&scope%5B%5D=running&scope%5B%5D=pending&scope%5B%5D=created",
        project(c)
    ))?;
    let open = jobs
        .as_array()
        .into_iter()
        .flatten()
        .filter(|j| !(j["status"] == "failed" && j["allow_failure"] == true))
        .map(|j| Check {
            name: j["name"].as_str().unwrap_or_default().to_string(),
            status: j["status"].as_str().unwrap_or_default().to_string(),
            url: j["web_url"].as_str().map(str::to_string),
        })
        .collect();
    Ok((verdict, open))
}

pub fn status(c: &Client, number: u64) -> Result<Status> {
    let path = format!("{}/merge_requests/{number}", project(c));
    let mr = c.get(&path)?;
    let state = match mr["state"].as_str() {
        Some("opened") => State::Open,
        Some("merged") => State::Merged,
        Some("closed" | "locked") => State::Closed,
        other => bail!("unknown MR state {other:?}"),
    };
    let (checks, open_checks) = pipeline_checks(c, &mr["head_pipeline"])?;
    let approvals = c.get(&format!("{path}/approvals"))?;
    let approved_by = approvals["approved_by"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["user"]["username"].as_str().map(str::to_string))
        .collect();
    let text = |k: &str| mr[k].as_str().unwrap_or_default().to_string();
    Ok(Status {
        host: c.repo.host.clone(),
        number,
        url: text("web_url"),
        title: strip_draft(&text("title")).to_string(),
        state,
        draft: mr["draft"].as_bool().unwrap_or(false),
        source: text("source_branch"),
        target: text("target_branch"),
        head: text("sha"),
        labels: mr["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| l.as_str().map(str::to_string))
            .collect(),
        checks,
        open_checks,
        approved_by,
        merge_state: mr["detailed_merge_status"].as_str().map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_titles_round_trip() {
        assert_eq!(with_draft("forge: mr", true), "Draft: forge: mr");
        assert_eq!(with_draft("Draft: forge: mr", true), "Draft: forge: mr");
        assert_eq!(with_draft("Draft: forge: mr", false), "forge: mr");
        assert_eq!(with_draft("[Draft] x", false), "x");
    }
}
