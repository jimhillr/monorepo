//! Which forge a change goes to (forge decision 0014, Jim 2026-12-19: "have
//! secret management api decide where to open a PR with some logic rather than
//! having an agent decide"). Pure, so `cargo test` checks the rules.
//!
//! The rules, in order:
//!
//! 1. **One change, one forge.** A branch that already has a forge keeps it
//!    for every later push and PR call (NO MIXING). The first push records
//!    the choice in the `BUDGET` Durable Object named `routes`.
//!    A branch that already exists on a forge (pushed before the relay, or
//!    by hand) counts as recorded there, so its open PR stays where it is.
//! 2. **A stopped forge gets no new changes.** A forge whose writes are
//!    stopped (a rate-limit answer, or Jim's `FORGE_STOPPED` var for an
//!    outage) is skipped while another forge is up.
//! 3. **Save GitLab CI minutes.** With `GITLAB_MINUTES_LOW` set, GitLab
//!    gets no new changes while GitHub is up.
//! 4. **Otherwise the default**: `FORGE_DEFAULT`, which is GitHub (Jim:
//!    "new PRs go to GitHub").
//!
//! With every forge stopped, the push is refused and says why.

use serde::{Deserialize, Serialize};

use crate::policy::{GITHUB, GITLAB};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Forge {
    GitHub,
    GitLab,
}

impl Forge {
    pub const ALL: [Self; 2] = [Self::GitHub, Self::GitLab];

    /// The host, as the mint budget names it.
    pub fn host(self) -> &'static str {
        match self {
            Self::GitHub => GITHUB,
            Self::GitLab => GITLAB,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "github" | "github.com" => Some(Self::GitHub),
            "gitlab" | "gitlab.com" => Some(Self::GitLab),
            _ => None,
        }
    }

    /// The repo's smart-HTTP URL on this forge.
    pub fn git_url(self) -> &'static str {
        match self {
            Self::GitHub => "https://github.com/jimhillr/monorepo.git",
            Self::GitLab => "https://gitlab.com/jim.hill.r/monorepo.git",
        }
    }

    /// The Basic auth user name git uses with this forge's token.
    pub fn git_user(self) -> &'static str {
        match self {
            Self::GitHub => "x-access-token",
            Self::GitLab => "oauth2",
        }
    }
}

/// What secret management knows when it chooses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signals {
    /// The forge already recorded for this branch, if any.
    pub recorded: Option<Forge>,
    /// Forges where the branch already exists.
    pub existing: Vec<Forge>,
    /// Forges whose writes are stopped now.
    pub stopped: Vec<Forge>,
    /// `GITLAB_MINUTES_LOW` is set.
    pub gitlab_minutes_low: bool,
    /// `FORGE_DEFAULT`, GitHub when unset.
    pub default: Forge,
}

/// The forge a branch's push goes to, and why, or why none can take it.
pub fn choose(s: &Signals) -> Result<(Forge, &'static str), String> {
    let known = s.recorded.or_else(|| {
        if s.existing.contains(&s.default) {
            Some(s.default)
        } else {
            s.existing.first().copied()
        }
    });
    if let Some(f) = known {
        if s.stopped.contains(&f) {
            return Err(format!(
                "this branch's change is on {} and its writes are stopped; wait, don't move it (one change, one forge)",
                f.host()
            ));
        }
        return Ok((f, "the branch already has this forge"));
    }
    let up: Vec<Forge> = Forge::ALL
        .into_iter()
        .filter(|f| !s.stopped.contains(f))
        .collect();
    if up.is_empty() {
        return Err("every forge's writes are stopped".to_string());
    }
    if !up.contains(&s.default) {
        return Ok((up[0], "the default forge is stopped"));
    }
    if s.default == Forge::GitLab && s.gitlab_minutes_low && up.contains(&Forge::GitHub) {
        return Ok((Forge::GitHub, "GitLab CI minutes are low"));
    }
    Ok((s.default, "the default forge"))
}

/// Fetches go to the default forge unless it is stopped. Main is identical
/// on both, so either serves a clone.
pub fn fetch_forge(stopped: &[Forge], default: Forge) -> Forge {
    if stopped.contains(&default) {
        Forge::ALL
            .into_iter()
            .find(|f| !stopped.contains(f))
            .unwrap_or(default)
    } else {
        default
    }
}

/// The forge for a fetch on a branch's push URL (push negotiation, or a
/// thread reading its own branch). A branch that lives on a stopped forge is
/// refused rather than read there: every request that reaches a forge while
/// it rate limits us can be answered with another 429, which re-arms the
/// stop (secrets/issues/relay-github-429-cause.md, Dec 20).
pub fn branch_fetch_forge(
    recorded: Option<Forge>,
    stopped: &[Forge],
    default: Forge,
) -> Result<Forge, String> {
    match recorded {
        Some(f) if stopped.contains(&f) => Err(format!(
            "this branch's change is on {} and the relay is stopped there; wait for the stop to end (see /mint), then push once",
            f.host()
        )),
        Some(f) => Ok(f),
        None => Ok(fetch_forge(stopped, default)),
    }
}

/// Forges named in a comma-separated var such as `FORGE_STOPPED`.
pub fn forges_in(var: &str) -> Vec<Forge> {
    var.split(',').filter_map(Forge::parse).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s() -> Signals {
        Signals {
            recorded: None,
            existing: vec![],
            stopped: vec![],
            gitlab_minutes_low: false,
            default: Forge::GitHub,
        }
    }

    #[test]
    fn new_changes_go_to_github_by_default() {
        assert_eq!(choose(&s()).map(|c| c.0), Ok(Forge::GitHub));
    }

    #[test]
    fn a_recorded_forge_is_kept() {
        let x = Signals {
            recorded: Some(Forge::GitLab),
            ..s()
        };
        assert_eq!(choose(&x).map(|c| c.0), Ok(Forge::GitLab));
    }

    #[test]
    fn a_recorded_forge_that_is_stopped_is_never_switched() {
        let x = Signals {
            recorded: Some(Forge::GitHub),
            stopped: vec![Forge::GitHub],
            ..s()
        };
        assert!(choose(&x).is_err());
    }

    #[test]
    fn a_stopped_default_sends_new_changes_elsewhere() {
        let x = Signals {
            stopped: vec![Forge::GitHub],
            ..s()
        };
        assert_eq!(choose(&x).map(|c| c.0), Ok(Forge::GitLab));
    }

    #[test]
    fn low_gitlab_minutes_keep_new_changes_on_github() {
        let x = Signals {
            default: Forge::GitLab,
            gitlab_minutes_low: true,
            ..s()
        };
        assert_eq!(choose(&x).map(|c| c.0), Ok(Forge::GitHub));
        // Unless GitHub is stopped too: then GitLab, minutes or not.
        let x = Signals {
            stopped: vec![Forge::GitHub],
            ..x
        };
        assert_eq!(choose(&x).map(|c| c.0), Ok(Forge::GitLab));
    }

    #[test]
    fn a_branch_already_on_a_forge_stays_there() {
        let x = Signals {
            existing: vec![Forge::GitHub],
            stopped: vec![Forge::GitHub],
            ..s()
        };
        // Stopped: wait rather than move a change with an open PR.
        assert!(choose(&x).is_err());
        let x = Signals {
            existing: vec![Forge::GitLab],
            ..s()
        };
        assert_eq!(choose(&x).map(|c| c.0), Ok(Forge::GitLab));
        let x = Signals {
            existing: vec![Forge::GitLab, Forge::GitHub],
            ..s()
        };
        assert_eq!(choose(&x).map(|c| c.0), Ok(Forge::GitHub));
    }

    #[test]
    fn nothing_when_every_forge_is_stopped() {
        let x = Signals {
            stopped: vec![Forge::GitHub, Forge::GitLab],
            ..s()
        };
        assert!(choose(&x).is_err());
    }

    #[test]
    fn fetches_avoid_a_stopped_forge() {
        assert_eq!(fetch_forge(&[], Forge::GitHub), Forge::GitHub);
        assert_eq!(fetch_forge(&[Forge::GitHub], Forge::GitHub), Forge::GitLab);
    }

    #[test]
    fn a_branch_on_a_stopped_forge_is_not_read_there() {
        let gh = Some(Forge::GitHub);
        assert_eq!(
            branch_fetch_forge(gh, &[], Forge::GitLab),
            Ok(Forge::GitHub)
        );
        assert!(branch_fetch_forge(gh, &[Forge::GitHub], Forge::GitLab).is_err());
        assert_eq!(
            branch_fetch_forge(None, &[Forge::GitHub], Forge::GitHub),
            Ok(Forge::GitLab)
        );
    }

    #[test]
    fn reads_forge_lists() {
        assert_eq!(
            forges_in("github, gitlab.com,codeberg"),
            vec![Forge::GitHub, Forge::GitLab]
        );
        assert_eq!(forges_in(""), vec![]);
    }
}
