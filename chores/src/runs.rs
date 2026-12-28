//! `chores creds runs`: read-only CI runs on `main`, through secret
//! management's `/runs` routes (pane decision 0003,
//! secrets/service/README.md), for sessions that can't reach the forge's
//! API themselves.
//!
//!   `chores creds runs [--branch claude/x] [--workflow push-main.yml] [--limit 20] [--failed]`
//!            the latest runs on `main` (or an agent branch), newest first.
//!   `chores creds runs --run <id>`         one run, its jobs and failed steps.
//!   `chores creds runs --run <id> --log [--lines 80]`
//!            the tail of each failed job's log.
//!   `chores creds runs --run <id> --plan`
//!            what each infra plan of the run changes: resource addresses,
//!            actions and attribute names, never values, plus each app's
//!            public Auth0 client ID.

use anyhow::Result;

/// What to read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ask {
    pub run: Option<u64>,
    pub log: bool,
    pub plan: bool,
    pub lines: Option<u32>,
    pub branch: Option<String>,
    pub workflow: Option<String>,
    pub limit: Option<u32>,
    pub failed: bool,
}

/// The `/runs` path for an ask.
pub fn path(ask: &Ask) -> String {
    let mut query: Vec<String> = Vec::new();
    let base = match ask.run {
        Some(id) if ask.log => {
            if let Some(n) = ask.lines {
                query.push(format!("lines={n}"));
            }
            format!("/runs/{id}/log")
        }
        Some(id) if ask.plan => format!("/runs/{id}/plan"),
        Some(id) => format!("/runs/{id}"),
        None => {
            if let Some(b) = &ask.branch {
                query.push(format!("branch={b}"));
            }
            if let Some(w) = &ask.workflow {
                query.push(format!("workflow={w}"));
            }
            if let Some(n) = ask.limit {
                query.push(format!("limit={n}"));
            }
            if ask.failed {
                query.push("failed=1".into());
            }
            "/runs".into()
        }
    };
    if query.is_empty() {
        base
    } else {
        format!("{base}?{}", query.join("&"))
    }
}

/// Reads and prints the answer as JSON.
pub fn run(ask: &Ask) -> Result<()> {
    let v = crate::relay::call("GET", &path(ask), None)?;
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_paths() {
        assert_eq!(path(&Ask::default()), "/runs");
        let list = Ask {
            branch: Some("claude/x".into()),
            workflow: Some("push-main.yml".into()),
            limit: Some(5),
            failed: true,
            ..Ask::default()
        };
        assert_eq!(
            path(&list),
            "/runs?branch=claude/x&workflow=push-main.yml&limit=5&failed=1"
        );
        let one = Ask {
            run: Some(42),
            ..Ask::default()
        };
        assert_eq!(path(&one), "/runs/42");
        let log = Ask {
            run: Some(42),
            log: true,
            lines: Some(30),
            ..Ask::default()
        };
        assert_eq!(path(&log), "/runs/42/log?lines=30");
        let plan = Ask {
            run: Some(42),
            plan: true,
            ..Ask::default()
        };
        assert_eq!(path(&plan), "/runs/42/plan");
    }
}
