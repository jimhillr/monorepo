//! What a claim is and who may make one, with no git in sight so it tests
//! natively (genai decision 0003).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

/// Holders per project unless the claim names its own cap (genai decision
/// 0002's thread cap).
pub const DEFAULT_MAX_HOLDERS: usize = 2;
/// How long a claim lasts unless renewed: long enough that an hourly
/// `renew` survives a missed one, short enough that a crashed session
/// frees its project the same morning.
pub const DEFAULT_LEASE_SECS: i64 = 2 * 60 * 60;
/// The longest a label, link, project or item may be.
const MAX_FIELD: usize = 200;

/// One claim, the file `claims/<holder>.toml` on the claims branch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    /// The holder's id, also the file name.
    pub holder: String,
    /// `agent`, `person` or `tool`.
    pub kind: String,
    /// Who: a vendor and thread title, or a person's name.
    pub label: String,
    /// Where a person can find the holder: a thread or session link.
    #[serde(default)]
    pub link: String,
    /// A repo path such as `cookbook`, `cahokia/web`, or `repo`.
    pub project: String,
    /// The issue file (path from the repo root) being worked, if any.
    #[serde(default)]
    pub item: String,
    /// Unix seconds.
    pub claimed_at: i64,
    pub expires_at: i64,
}

impl Claim {
    pub fn live(&self, now: i64) -> bool {
        self.expires_at > now
    }

    /// The file this claim lives in on the claims branch.
    pub fn path(&self) -> String {
        format!("claims/{}.toml", self.holder)
    }
}

fn field(name: &str, value: &str, required: bool) -> Result<(), String> {
    if required && value.trim().is_empty() {
        return Err(format!("{name} is required"));
    }
    if value.len() > MAX_FIELD || value.chars().any(char::is_control) {
        return Err(format!(
            "{name} must be at most {MAX_FIELD} printable characters"
        ));
    }
    Ok(())
}

/// A repo path (`cookbook`, `cahokia/web`) or a holder id: safe as a file
/// name or path, no `..`.
pub fn check_path(name: &str, value: &str) -> Result<(), String> {
    field(name, value, true)?;
    let ok = value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '/' | '.'));
    if ok && !value.contains("..") && !value.starts_with('/') {
        Ok(())
    } else {
        Err(format!("{name} must be a repo path like cahokia/web"))
    }
}

/// Check a new claim against the live ones: the item has one holder, and
/// the project has fewer than `cap` others. The holder's own old claim
/// never counts against it.
pub fn admit(mine: &Claim, others: &[Claim], cap: usize, now: i64) -> Result<(), String> {
    check_path("holder", &mine.holder)?;
    if mine.holder.contains('/') {
        return Err("holder must not contain /".into());
    }
    check_path("project", &mine.project)?;
    if !matches!(mine.kind.as_str(), "agent" | "person" | "tool") {
        return Err("kind must be agent, person or tool".into());
    }
    field("label", &mine.label, true)?;
    field("link", &mine.link, false)?;
    field("item", &mine.item, false)?;
    let live = others
        .iter()
        .filter(|c| c.holder != mine.holder && c.live(now));
    if !mine.item.is_empty()
        && let Some(c) = live.clone().find(|c| c.item == mine.item)
    {
        return Err(format!(
            "{} is claimed by {} ({})",
            mine.item, c.label, c.link
        ));
    }
    let on_project = live.filter(|c| c.project == mine.project).count();
    if on_project >= cap {
        return Err(format!(
            "{} has {on_project} holders, at its cap of {cap}",
            mine.project
        ));
    }
    Ok(())
}

/// What `next-task` leaves out because of live claims.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Filters {
    /// One project per live claim, for the product balance.
    pub working: Vec<String>,
    /// Issue files a live claim holds.
    pub skip: Vec<String>,
    /// Projects at the default cap.
    pub exclude: Vec<String>,
}

pub fn filters(claims: &[Claim], now: i64) -> Filters {
    let mut f = Filters::default();
    let mut per_project: BTreeMap<&str, usize> = BTreeMap::new();
    for c in claims.iter().filter(|c| c.live(now)) {
        f.working.push(c.project.clone());
        *per_project.entry(&c.project).or_default() += 1;
        if !c.item.is_empty() {
            f.skip.push(c.item.clone());
        }
    }
    f.exclude = per_project
        .into_iter()
        .filter(|(_, n)| *n >= DEFAULT_MAX_HOLDERS)
        .map(|(p, _)| p.to_string())
        .collect();
    f
}

/// One line per live claim, for people.
pub fn render(claims: &[Claim], now: i64) -> String {
    let mut out = String::new();
    let mut live: Vec<&Claim> = claims.iter().filter(|c| c.live(now)).collect();
    live.sort_by(|a, b| (&a.project, a.claimed_at).cmp(&(&b.project, b.claimed_at)));
    if live.is_empty() {
        out.push_str("No live claims.\n");
    }
    for c in live {
        let what = if c.item.is_empty() {
            c.project.clone()
        } else {
            format!("{} ({})", c.project, c.item)
        };
        let mins = (c.expires_at - now) / 60;
        let _ = writeln!(
            out,
            "{what}: {} {} {}, {mins} min left",
            c.kind, c.label, c.link
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(holder: &str, project: &str, item: &str, expires_at: i64) -> Claim {
        Claim {
            holder: holder.into(),
            kind: "agent".into(),
            label: format!("claude {holder}"),
            link: "https://claude.ai/code/x".into(),
            project: project.into(),
            item: item.into(),
            claimed_at: 0,
            expires_at,
        }
    }

    #[test]
    fn an_item_has_one_holder() {
        let others = [claim("a", "cookbook", "cookbook/issues/x.md", 100)];
        let r = admit(
            &claim("b", "cookbook", "cookbook/issues/x.md", 100),
            &others,
            2,
            1,
        );
        assert!(r.is_err_and(|e| e.contains("claimed by claude a")));
        assert!(
            admit(
                &claim("b", "cookbook", "cookbook/issues/y.md", 100),
                &others,
                2,
                1
            )
            .is_ok()
        );
        // Your own claim never blocks you.
        assert!(
            admit(
                &claim("a", "cookbook", "cookbook/issues/x.md", 100),
                &others,
                2,
                1
            )
            .is_ok()
        );
    }

    #[test]
    fn a_project_stops_at_its_cap() {
        let others = [claim("a", "pane", "", 100), claim("b", "pane", "", 100)];
        assert!(admit(&claim("c", "pane", "", 100), &others, 2, 1).is_err());
        assert!(admit(&claim("c", "pane", "", 100), &others, 3, 1).is_ok());
        assert!(admit(&claim("a", "pane", "p.md", 100), &others, 2, 1).is_ok());
    }

    #[test]
    fn expired_claims_block_nobody() {
        let others = [claim("a", "pane", "pane/issues/p.md", 50)];
        assert!(admit(&claim("b", "pane", "pane/issues/p.md", 200), &others, 1, 60).is_ok());
    }

    #[test]
    fn fields_are_checked() {
        for bad in ["", "../etc", "/etc", "a b", "x;rm"] {
            assert!(admit(&claim("a", bad, "", 9), &[], 2, 0).is_err(), "{bad}");
        }
        assert!(admit(&claim("a/b", "pane", "", 9), &[], 2, 0).is_err());
        let mut odd = claim("a", "pane", "", 9);
        odd.kind = "robot".into();
        assert!(admit(&odd, &[], 2, 0).is_err());
        odd.kind = "person".into();
        odd.link = "x\ny".into();
        assert!(admit(&odd, &[], 2, 0).is_err());
    }

    #[test]
    fn live_claims_fold_into_next_task_filters() {
        let claims = [
            claim("a", "bear_down", "bear_down/issues/a.md", 100),
            claim("b", "bear_down", "", 100),
            claim("c", "cookbook", "cookbook/issues/c.md", 100),
            claim("d", "pane", "pane/issues/old.md", 5),
        ];
        let f = filters(&claims, 10);
        assert_eq!(f.working, ["bear_down", "bear_down", "cookbook"]);
        assert_eq!(f.skip, ["bear_down/issues/a.md", "cookbook/issues/c.md"]);
        assert_eq!(f.exclude, ["bear_down"]);
    }

    #[test]
    fn renders_live_claims_only() {
        let claims = [claim("a", "pane", "", 610), claim("b", "cookbook", "", 5)];
        let r = render(&claims, 10);
        assert!(r.contains("pane: agent claude a https://claude.ai/code/x, 10 min left"));
        assert!(!r.contains("cookbook"));
        assert_eq!(render(&[], 0), "No live claims.\n");
    }

    #[test]
    fn a_claim_round_trips_as_toml() {
        let c = claim("a", "pane", "pane/issues/p.md", 9);
        let text = toml::to_string(&c).unwrap_or_default();
        assert_eq!(toml::from_str::<Claim>(&text).ok(), Some(c.clone()));
        assert_eq!(c.path(), "claims/a.toml");
    }
}
