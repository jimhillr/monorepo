//! Fans who disagree with a verdict and say why (BEAR-010,
//! `docs/plans/2026-11-fan-feedback.md`), and the A/B test's arms and
//! exposures: the events the page posts to the `telemetry` Worker. Pure
//! logic, tested natively; `main.rs` does the browser calls.

use bear_down_core::Tier;
use serde::Serialize;

use crate::data::Goal;

/// The team an event names: none for the Bears, whose guide the A/B test was
/// set up on, so their events and keys stay as they were before every team
/// could vote (decision 0011).
fn other_team(team: &str) -> Option<&str> {
    (team != bear_down_core::BEARS).then_some(team)
}

/// `.KC` on a key for another team's guide, nothing for the Bears.
fn key_suffix(team: &str) -> String {
    other_team(team)
        .map(|t| format!(".{t}"))
        .unwrap_or_default()
}

/// Where feedback goes: the `telemetry` Worker (`../../telemetry/README.md`).
pub const TELEMETRY_URL: &str = "https://jimhillr-telemetry.jim-hill-r.workers.dev/event";

/// The most characters a note may have; the Worker cuts longer ones.
pub const MAX_NOTE: usize = 200;

/// The A/B test's arms (step 4 of the plan): which "doesn't matter" line the
/// page applies to the Super Bowl and playoff goals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Arm {
    /// The published line, 0.05 points (BEAR-005).
    #[default]
    A,
    /// 0.02 points, so more small games become picks.
    B,
}

impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Arm::A => "a",
            Arm::B => "b",
        }
    }

    /// The "doesn't matter" line, as a probability.
    pub fn line(self) -> f64 {
        match self {
            Arm::A => bear_down_core::NEGLIGIBLE_SWING,
            Arm::B => 0.0002,
        }
    }

    /// The line in Super Bowl or playoff points, as the page writes it.
    pub fn line_label(self) -> &'static str {
        match self {
            Arm::A => "0.05",
            Arm::B => "0.02",
        }
    }

    /// The arm forced by the page's query string (`?arm=a` or `?arm=b`), for
    /// UAT and for Jim.
    pub fn from_query(search: &str) -> Option<Arm> {
        search
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| match pair {
                "arm=a" => Some(Arm::A),
                "arm=b" => Some(Arm::B),
                _ => None,
            })
    }

    /// The arm for a browser's random id: the last hex digit's parity, so
    /// half of all ids land in each arm and an id always lands in the same
    /// one.
    pub fn for_id(id: &str) -> Arm {
        match id.chars().last().and_then(|c| c.to_digit(16)) {
            Some(digit) if digit % 2 == 1 => Arm::B,
            _ => Arm::A,
        }
    }
}

/// The `localStorage` key of this browser's random A/B id.
pub const ARM_ID_KEY: &str = "bear_down.ab_id";

/// The fingerprint of `docs/privacy.toml`'s consent-needing entries
/// (`design_system_privacy::Manifest::consent_hash`), which a saved consent
/// answer must match. `tests/stored_choices.rs` fails when the manifest
/// changes without it.
pub const CONSENT_HASH: &str = "a741b64ac0f1a2bb";

/// The `sessionStorage` key that records an exposure, so each visit sends
/// one per team, arm, week and tab.
pub fn exposure_key(team: &str, arm: Arm, season: u16, week: u8, goal: Goal) -> String {
    format!(
        "bear_down.seen.{}.{season}.{week}.{}{}",
        arm.name(),
        goal.tab(),
        key_suffix(team)
    )
}

/// The `exposure` event: this browser saw `goal`'s tab of `team`'s guide in
/// `arm`.
pub fn exposure(team: &str, arm: Arm, season: u16, week: u8, goal: Goal) -> String {
    #[derive(Serialize)]
    struct Exposure<'a> {
        kind: &'static str,
        project: &'static str,
        arm: &'static str,
        season: u16,
        week: u8,
        tab: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        team: Option<&'a str>,
    }
    serde_json::to_string(&Exposure {
        kind: "exposure",
        project: "bear_down",
        arm: arm.name(),
        season,
        week,
        tab: goal.tab(),
        team: other_team(team),
    })
    .unwrap_or_default()
}

impl Goal {
    /// The tab's name in events: `super_bowl`, `playoffs` or `nfc_north`.
    pub fn tab(self) -> &'static str {
        match self {
            Goal::SuperBowl => "super_bowl",
            Goal::Playoffs => "playoffs",
            Goal::NfcNorth => "nfc_north",
        }
    }
}

/// What the page showed for a game: the team to root for, or why there is
/// none.
pub fn verdict(root: Option<&str>, tier: Tier) -> String {
    match (root, tier) {
        (Some(team), _) => team.to_string(),
        (None, Tier::None) => "cant_matter".to_string(),
        (None, Tier::Small) => "too_close".to_string(),
        (None, Tier::Matters | Tier::Negligible) => "doesnt_matter".to_string(),
    }
}

/// One `feedback` event, as the Worker takes it.
#[derive(Debug, Serialize)]
struct Feedback<'a> {
    kind: &'static str,
    project: &'static str,
    arm: &'a str,
    season: u16,
    week: u8,
    tab: &'static str,
    game: &'a str,
    verdict: &'a str,
    vote: &'static str,
    note: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    team: Option<&'a str>,
}

/// A game's verdict as the page showed it, which a fan can disagree with.
#[derive(Clone, Debug, PartialEq)]
pub struct Assessment {
    /// The team whose guide showed the verdict.
    pub team: String,
    pub arm: String,
    pub season: u16,
    pub week: u8,
    pub goal: Goal,
    pub game: String,
    pub verdict: String,
}

impl Assessment {
    /// The one event a fan sends by tapping **Send** in the "Disagree? Tell us
    /// why" form: the game, the verdict shown and what they wrote, cut to
    /// [`MAX_NOTE`] characters. Its `vote` is `no`, so the weekly export
    /// counts each disagreement where it counted "No" votes. Nothing to send
    /// without a reason.
    pub fn disagree(&self, why: &str) -> Option<String> {
        let why = why.trim();
        if why.is_empty() {
            return None;
        }
        let end = why
            .char_indices()
            .nth(MAX_NOTE)
            .map_or(why.len(), |(index, _)| index);
        serde_json::to_string(&Feedback {
            kind: "feedback",
            project: "bear_down",
            arm: &self.arm,
            season: self.season,
            week: self.week,
            tab: self.goal.tab(),
            game: &self.game,
            verdict: &self.verdict,
            vote: "no",
            note: &why[..end],
            team: other_team(&self.team),
        })
        .ok()
    }
}

/// What the disagree form says it will send, and where, before the fan
/// taps **Send** (decision 0020 point 4: explicit send, nothing else).
pub fn what_is_sent(guide: &str, matchup: &str, shown: &str) -> String {
    format!(
        "Send sends only this to our feedback service, jimhillr-telemetry.jim-hill-r.workers.dev: \
         the game ({matchup}), the verdict shown (\u{201c}{shown}\u{201d}), the {guide} guide, \
         the ranking you are on and what you write. No id, no cookie, no tracking. \
         What you write stays private and is kept about 90 days; only weekly counts are kept longer."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assessment() -> Assessment {
        Assessment {
            team: "CHI".to_string(),
            arm: "a".to_string(),
            season: 2026,
            week: 12,
            goal: Goal::SuperBowl,
            game: "2026_12_PHI_DAL".to_string(),
            verdict: verdict(None, Tier::Negligible),
        }
    }

    /// Cloudflare Pages sends `public/_headers`; its CSP must let the page
    /// post to the telemetry Worker, or every disagreement is silently
    /// blocked.
    #[test]
    fn the_pages_csp_allows_posting_to_the_telemetry_worker() {
        let headers = include_str!("../public/_headers");
        let csp = headers
            .lines()
            .find_map(|line| line.trim().strip_prefix("Content-Security-Policy:"))
            .expect("_headers sends a Content-Security-Policy");
        let connect = csp
            .split(';')
            .map(str::trim)
            .find_map(|d| d.strip_prefix("connect-src "))
            .expect("the CSP has a connect-src");
        let origin = TELEMETRY_URL.trim_end_matches("/event");
        assert!(connect.split(' ').any(|s| s == origin), "{connect}");
        assert!(csp.contains("frame-ancestors 'none'"));
    }

    #[test]
    fn a_disagreement_is_one_feedback_event_with_its_reason() {
        assert_eq!(
            assessment().disagree(" Felt like it mattered "),
            Some(
                r#"{"kind":"feedback","project":"bear_down","arm":"a","season":2026,"week":12,"tab":"super_bowl","game":"2026_12_PHI_DAL","verdict":"doesnt_matter","vote":"no","note":"Felt like it mattered"}"#
                    .to_string()
            )
        );
    }

    #[test]
    fn a_disagreement_needs_a_reason_and_is_cut() {
        assert_eq!(assessment().disagree("   "), None);
        let Some(long) = assessment().disagree(&"é".repeat(300)) else {
            panic!("a long reason should make an event");
        };
        assert_eq!(long.matches('é').count(), MAX_NOTE);
    }

    #[test]
    fn the_form_says_what_is_sent_and_where() {
        let text = what_is_sent("Bears", "Eagles at Cowboys", "Doesn't matter");
        for fact in [
            "jimhillr-telemetry.jim-hill-r.workers.dev",
            "Eagles at Cowboys",
            "\u{201c}Doesn't matter\u{201d}",
            "Bears guide",
            "No id, no cookie, no tracking",
            "our feedback service",
            "only weekly counts are kept longer",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
    }

    #[test]
    fn verdicts_name_the_pick_or_why_there_is_none() {
        assert_eq!(verdict(Some("CHI"), Tier::Matters), "CHI");
        assert_eq!(verdict(None, Tier::Small), "too_close");
        assert_eq!(verdict(None, Tier::None), "cant_matter");
        assert_eq!(verdict(None, Tier::Negligible), "doesnt_matter");
    }

    #[test]
    fn arms_come_from_the_query_or_the_id() {
        assert_eq!(Arm::from_query("?arm=b"), Some(Arm::B));
        assert_eq!(Arm::from_query("?x=1&arm=a"), Some(Arm::A));
        assert_eq!(Arm::from_query("?arm=c"), None);
        assert_eq!(Arm::from_query(""), None);
        assert_eq!(Arm::for_id("3f0a"), Arm::A);
        assert_eq!(Arm::for_id("3f0b"), Arm::B);
        assert_eq!(Arm::for_id(""), Arm::A);
        // Half of all ids land in each arm.
        let b = (0..16)
            .filter(|n| Arm::for_id(&format!("{n:x}")) == Arm::B)
            .count();
        assert_eq!(b, 8);
        assert!(Arm::B.line() < Arm::A.line());
        // The labels say the same lines in points (percentage points).
        for arm in [Arm::A, Arm::B] {
            assert_eq!(format!("{:.2}", arm.line() * 100.0), arm.line_label());
        }
    }

    #[test]
    fn an_exposure_names_the_arm_week_and_tab() {
        assert_eq!(
            exposure("CHI", Arm::B, 2026, 12, Goal::Playoffs),
            r#"{"kind":"exposure","project":"bear_down","arm":"b","season":2026,"week":12,"tab":"playoffs"}"#
        );
        assert_ne!(
            exposure_key("CHI", Arm::A, 2026, 12, Goal::Playoffs),
            exposure_key("CHI", Arm::B, 2026, 12, Goal::Playoffs)
        );
    }

    #[test]
    fn another_teams_guide_names_its_team_and_keeps_its_own_keys() {
        let chiefs = Assessment {
            team: "KC".to_string(),
            ..assessment()
        };
        let Some(event) = chiefs.disagree("Too low") else {
            panic!("a reason should make an event");
        };
        assert!(event.ends_with(r#""vote":"no","note":"Too low","team":"KC"}"#));
        assert!(
            exposure("KC", Arm::A, 2026, 13, Goal::SuperBowl)
                .ends_with(r#""tab":"super_bowl","team":"KC"}"#)
        );
        // The Bears' events name no team, as before every team could vote.
        assert!(
            !assessment()
                .disagree("x")
                .unwrap_or_default()
                .contains("team")
        );
        assert_ne!(
            exposure_key("KC", Arm::A, 2026, 13, Goal::Playoffs),
            exposure_key("CHI", Arm::A, 2026, 13, Goal::Playoffs)
        );
    }
}
