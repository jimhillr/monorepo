//! Reading many projects' `docs/project.toml` from main in one request
//! (decision 0022), so a change that touches many projects costs the
//! merger one subrequest, not one per project (2026-12-08: PR 1285 touched
//! about 38 projects, and reading them one at a time used up every run's
//! budget of 45, so the gate landed nothing for 40 minutes).
//!
//! Pure: builds each host's GraphQL request and reads its answer. The
//! callers send it, then hand each file to
//! [`crate::policy::Policy::set_project_file`].

use serde_json::{Value, json};

use crate::policy::{is_project_name, project_file};
use crate::{Result, no};

/// The most projects one request asks for. A change wider than this is
/// refused with a clear reason rather than read in parts.
pub const MAX_PROJECTS: usize = 200;

/// When the one request fails, at most this many files are read one by one
/// instead, so one wide change can never use a run's whole budget.
pub const REST_FALLBACK_MAX: usize = 3;

/// One project's file as main has it: `None` when main has no such file.
pub type File = (String, Option<String>);

fn check(projects: &[String]) -> Result<()> {
    if projects.len() > MAX_PROJECTS {
        return no(format!(
            "the change touches {} projects, more than the {MAX_PROJECTS} the gate reads at once",
            projects.len()
        ));
    }
    if let Some(bad) = projects.iter().find(|p| !is_project_name(p)) {
        return no(format!("{bad:?} can't be a project folder"));
    }
    Ok(())
}

fn safe_part(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// The GitHub GraphQL body that reads every project's file on main, one
/// alias (`p0`, `p1`, ...) per project. `repo` is `owner/name`.
///
/// # Errors
///
/// When `repo` or a project name is unsafe, or there are too many projects.
pub fn github_query(repo: &str, projects: &[String]) -> Result<Value> {
    check(projects)?;
    let Some((owner, name)) = repo
        .split_once('/')
        .filter(|(o, n)| safe_part(o) && safe_part(n))
    else {
        return no(format!("{repo:?} is not owner/name"));
    };
    let fields: Vec<String> = projects
        .iter()
        .enumerate()
        .map(|(i, p)| {
            format!(
                "p{i}: object(expression: \"main:{}\") {{ ... on Blob {{ text isTruncated }} }}",
                project_file(p)
            )
        })
        .collect();
    Ok(json!({
        "query": format!(
            "query {{ repository(owner: \"{owner}\", name: \"{name}\") {{ {} }} }}",
            fields.join(" ")
        )
    }))
}

/// Each project's file from GitHub's answer to [`github_query`]. A null
/// alias means main has no such file. Errors, a missing repository, or a
/// file GitHub didn't send whole fail closed.
///
/// # Errors
///
/// On GraphQL errors, a missing alias, or a file not sent whole.
pub fn github_files(projects: &[String], answer: &Value) -> Result<Vec<File>> {
    graphql_errors(answer)?;
    let Some(repo) = answer.pointer("/data/repository").filter(|r| r.is_object()) else {
        return no("GitHub's answer has no repository");
    };
    let mut out = vec![];
    for (i, p) in projects.iter().enumerate() {
        let text = match repo.get(format!("p{i}")) {
            None => return no(format!("GitHub's answer leaves out {}", project_file(p))),
            Some(Value::Null) => None,
            Some(blob) => {
                if blob.get("isTruncated").and_then(Value::as_bool) != Some(false) {
                    return no(format!("GitHub didn't send {} whole", project_file(p)));
                }
                match blob.get("text").and_then(Value::as_str) {
                    Some(t) => Some(t.to_string()),
                    None => return no(format!("{} on main is not text", project_file(p))),
                }
            }
        };
        out.push((p.clone(), text));
    }
    Ok(out)
}

/// The GitLab GraphQL body that reads every project's file on main.
/// `full_path` is the GitLab project's path, such as `jim.hill.r/monorepo`.
///
/// # Errors
///
/// When the path or a project name is unsafe, or there are too many projects.
pub fn gitlab_query(full_path: &str, projects: &[String]) -> Result<Value> {
    check(projects)?;
    if !full_path.split('/').all(safe_part) {
        return no(format!("{full_path:?} is not a GitLab project path"));
    }
    let paths: Vec<String> = projects.iter().map(|p| project_file(p)).collect();
    Ok(json!({
        "query": "query($path: ID!, $paths: [String!]!) { project(fullPath: $path) { repository { blobs(ref: \"main\", paths: $paths) { nodes { path rawBlob } } } } }",
        "variables": { "path": full_path, "paths": paths },
    }))
}

/// Each project's file from GitLab's answer to [`gitlab_query`]. A path
/// GitLab leaves out means main has no such file.
///
/// # Errors
///
/// On GraphQL errors, no blobs in the answer, or a file not sent whole.
pub fn gitlab_files(projects: &[String], answer: &Value) -> Result<Vec<File>> {
    graphql_errors(answer)?;
    let Some(nodes) = answer
        .pointer("/data/project/repository/blobs/nodes")
        .and_then(Value::as_array)
    else {
        return no("GitLab's answer has no blobs");
    };
    let mut out = vec![];
    for p in projects {
        let file = project_file(p);
        let text = match nodes
            .iter()
            .find(|n| n.get("path").and_then(Value::as_str) == Some(file.as_str()))
        {
            None => None,
            Some(n) => match n.get("rawBlob").and_then(Value::as_str) {
                Some(t) => Some(t.to_string()),
                None => return no(format!("GitLab didn't send {file} whole")),
            },
        };
        out.push((p.clone(), text));
    }
    Ok(out)
}

fn graphql_errors(answer: &Value) -> Result<()> {
    match answer.get("errors").and_then(Value::as_array) {
        Some(errors) if !errors.is_empty() => {
            let first = errors[0]
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown error");
            no(format!("GraphQL: {first}"))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn github_reads_every_project_in_one_query() {
        let q = github_query("jimhillr/monorepo", &names(&["cookbook", "me"])).expect("ok");
        let text = q["query"].as_str().expect("query");
        assert!(text.contains("repository(owner: \"jimhillr\", name: \"monorepo\")"));
        assert!(text.contains("p0: object(expression: \"main:cookbook/docs/project.toml\")"));
        assert!(text.contains("p1: object(expression: \"main:me/docs/project.toml\")"));
        assert!(github_query("jimhillr/mono\"repo", &names(&["a"])).is_err());
        assert!(github_query("jimhillr/monorepo", &names(&["a\"b"])).is_err());
        let wide: Vec<String> = (0..=MAX_PROJECTS).map(|i| format!("p{i}")).collect();
        assert!(github_query("jimhillr/monorepo", &wide).is_err());
    }

    #[test]
    fn github_answers_map_to_files() {
        let projects = names(&["cookbook", "newthing"]);
        let answer = json!({"data": {"repository": {
            "p0": {"text": "plane = \"product\"\n", "isTruncated": false},
            "p1": null
        }}});
        assert_eq!(
            github_files(&projects, &answer).expect("ok"),
            vec![
                (
                    "cookbook".to_string(),
                    Some("plane = \"product\"\n".to_string())
                ),
                ("newthing".to_string(), None)
            ]
        );
        let missing = json!({"data": {"repository": {"p0": null}}});
        assert!(github_files(&projects, &missing).is_err());
        let truncated = json!({"data": {"repository": {
            "p0": {"text": "x", "isTruncated": true}, "p1": null}}});
        assert!(github_files(&projects, &truncated).is_err());
        let errors = json!({"data": null, "errors": [{"message": "Bad credentials"}]});
        assert!(github_files(&projects, &errors).is_err());
        assert!(github_files(&projects, &json!({"data": {"repository": null}})).is_err());
    }

    #[test]
    fn gitlab_reads_every_project_in_one_query() {
        let q = gitlab_query("jim.hill.r/monorepo", &names(&["cookbook", "me"])).expect("ok");
        assert_eq!(q["variables"]["path"], "jim.hill.r/monorepo");
        assert_eq!(
            q["variables"]["paths"],
            json!(["cookbook/docs/project.toml", "me/docs/project.toml"])
        );
        assert!(gitlab_query("jim.hill.r/mono repo", &names(&["a"])).is_err());
    }

    #[test]
    fn gitlab_answers_map_to_files() {
        let projects = names(&["cookbook", "newthing"]);
        let answer = json!({"data": {"project": {"repository": {"blobs": {"nodes": [
            {"path": "cookbook/docs/project.toml", "rawBlob": "plane = \"product\"\n"}
        ]}}}}});
        assert_eq!(
            gitlab_files(&projects, &answer).expect("ok"),
            vec![
                (
                    "cookbook".to_string(),
                    Some("plane = \"product\"\n".to_string())
                ),
                ("newthing".to_string(), None)
            ]
        );
        let no_raw = json!({"data": {"project": {"repository": {"blobs": {"nodes": [
            {"path": "cookbook/docs/project.toml", "rawBlob": null}]}}}}});
        assert!(gitlab_files(&projects, &no_raw).is_err());
        assert!(gitlab_files(&projects, &json!({"data": {"project": null}})).is_err());
        let errors = json!({"errors": [{"message": "nope"}]});
        assert!(gitlab_files(&projects, &errors).is_err());
    }
}
