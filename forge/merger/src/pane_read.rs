//! Strict read-only allowlist of GitHub API paths for Pane (`forge/docs/plans/2026-12-private-github.md`, Phase 6).
//!
//! Replaces Pane's anonymous browser fetches to `https://api.github.com` so
//! Pane keeps working once `jimhillr/monorepo` is private. Only the exact five
//! read-only queries Pane uses are accepted; everything else returns `None`
//! (404), preventing arbitrary path proxying or SSRF.

/// Maps a `/v1/pane/github/<rest>` path + optional query string to the exact
/// read-only GitHub REST API path (starting with `/`) for `repo` (e.g.
/// `"jimhillr/monorepo"`). Returns `None` for any disallowed route or invalid
/// parameter.
#[must_use]
pub fn allowlisted_github_path(repo: &str, subpath: &str, query: Option<&str>) -> Option<String> {
    let encoded_repo = repo.replace('/', "%2F");
    match subpath {
        "/pulls" => Some(format!("/repos/{repo}/pulls?state=open&per_page=100")),
        "/ready" => Some(format!(
            "/search/issues?q=repo%3A{encoded_repo}+is%3Apr+is%3Aopen+review%3Arequired+status%3Asuccess&per_page=100"
        )),
        "/merged" => {
            let since = param(query?, "since")?;
            let page = parse_page(param(query?, "page"))?;
            if !is_iso_date(since) {
                return None;
            }
            Some(format!(
                "/search/issues?q=repo%3A{encoded_repo}+is%3Apr+is%3Amerged+merged%3A%3E%3D{since}&per_page=100&page={page}"
            ))
        }
        "/commits" => {
            let since = param(query?, "since")?;
            let page = parse_page(param(query?, "page"))?;
            if !is_iso_date(since) {
                return None;
            }
            Some(format!(
                "/repos/{repo}/commits?sha=main&since={since}T00%3A00%3A00Z&per_page=100&page={page}"
            ))
        }
        other => {
            let num_str = other.strip_prefix("/reviews/")?;
            if num_str.is_empty() || !num_str.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let number: u64 = num_str.parse().ok()?;
            (number > 0).then(|| format!("/repos/{repo}/pulls/{number}/reviews?per_page=100"))
        }
    }
}

fn param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

fn parse_page(raw: Option<&str>) -> Option<u32> {
    let page: u32 = match raw {
        Some(s) => s.parse().ok()?,
        None => 1,
    };
    (1..=20).contains(&page).then_some(page)
}

fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_five_pane_routes_and_rejects_everything_else() {
        let repo = "jimhillr/monorepo";
        assert_eq!(
            allowlisted_github_path(repo, "/pulls", None).as_deref(),
            Some("/repos/jimhillr/monorepo/pulls?state=open&per_page=100")
        );
        assert_eq!(
            allowlisted_github_path(repo, "/ready", None).as_deref(),
            Some(
                "/search/issues?q=repo%3Ajimhillr%2Fmonorepo+is%3Apr+is%3Aopen+review%3Arequired+status%3Asuccess&per_page=100"
            )
        );
        assert_eq!(
            allowlisted_github_path(repo, "/merged", Some("since=2026-12-01&page=2")).as_deref(),
            Some(
                "/search/issues?q=repo%3Ajimhillr%2Fmonorepo+is%3Apr+is%3Amerged+merged%3A%3E%3D2026-12-01&per_page=100&page=2"
            )
        );
        assert_eq!(
            allowlisted_github_path(repo, "/commits", Some("since=2026-12-01&page=1")).as_deref(),
            Some(
                "/repos/jimhillr/monorepo/commits?sha=main&since=2026-12-01T00%3A00%3A00Z&per_page=100&page=1"
            )
        );
        assert_eq!(
            allowlisted_github_path(repo, "/reviews/42", None).as_deref(),
            Some("/repos/jimhillr/monorepo/pulls/42/reviews?per_page=100")
        );

        // Disallowed paths and bad params fail closed.
        assert_eq!(allowlisted_github_path(repo, "/secrets", None), None);
        assert_eq!(allowlisted_github_path(repo, "/reviews/0", None), None);
        assert_eq!(
            allowlisted_github_path(repo, "/reviews/42/extra", None),
            None
        );
        assert_eq!(
            allowlisted_github_path(repo, "/merged", Some("since=2026-12-01+evil&page=1")),
            None
        );
        assert_eq!(
            allowlisted_github_path(repo, "/commits", Some("since=2026-12-01&page=99")),
            None
        );
    }
}
