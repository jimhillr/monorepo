//! Fans who disagree with a verdict and say why (BEAR-010,
//! `docs/plans/2026-11-fan-feedback.md`), and the A/B test's arms and
//! exposures: what the page sends to Bear Down's own `/api/feedback` and
//! `/api/exposure` (`../../live/src/fans.rs`). Pure logic, tested natively;
//! `main.rs` does the browser calls and the shared `feedback_dioxus` form
//! sends the feedback.

use bear_down_core::Tier;
use feedback_dioxus::{About, Product, Topic};
use serde::Serialize;

/// `.KC` on a key for another team's guide, nothing for the Bears, whose
/// guide the A/B test was set up on, so their keys stay as they were
/// (decision 0011).
fn key_suffix(team: &str) -> String {
    if team == bear_down_core::BEARS {
        String::new()
    } else {
        format!(".{team}")
    }
}

/// Where exposures go, on the page's own origin; feedback goes to
/// `feedback_widget::FEEDBACK_PATH` beside it.
pub const EXPOSURE_PATH: &str = "/api/exposure";

/// Whether the page on `host` has those routes. The old `pages.dev` address
/// and previews are Pages alone, with no Worker behind `/api/`.
pub fn takes_feedback(host: &str) -> bool {
    host != "pages.dev" && !host.ends_with(".pages.dev")
}

/// What the shared form is told about Bear Down under a game. The Worker
/// checks the same name and topics (`FEEDBACK_CONFIG` in
/// `../../live/src/fans.rs`; a test keeps them in step). One topic to a
/// form, so the form doesn't ask for it.
pub fn product() -> Product {
    Product {
        name: "bear-down".to_string(),
        build: env!("CARGO_PKG_VERSION").to_string(),
        topics: vec![Topic::new("verdict", "The verdict")],
    }
}

/// The same under the Threats list (BEAR-030), whose topic is its own.
pub fn threats_product() -> Product {
    Product {
        topics: vec![Topic::new("threats", "The threats list")],
        ..product()
    }
}

/// What a disagreement with the Threats list says it is about, as short
/// codes (`bear_down_core::threats::List::item` and `shown`): the team and
/// week, and the order the list showed. No A/B arm: the list has one
/// version.
pub fn threats_about(item: &str, shown: &str) -> About {
    About {
        item: item.to_string(),
        shown: shown.to_string(),
        variant: None,
    }
}

/// The A/B test's arms (step 4 of the plan): which "doesn't matter" line the
/// page applies.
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

    /// The line in Super Bowl points, as the page writes it.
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
pub const CONSENT_HASH: &str = "706af75db8aaf65c";

/// The `sessionStorage` key that records an exposure, so each visit sends
/// one per team, arm and week.
pub fn exposure_key(team: &str, arm: Arm, season: u16, week: u8) -> String {
    format!(
        "bear_down.seen.{}.{season}.{week}{}",
        arm.name(),
        key_suffix(team)
    )
}

/// An exposure: this browser opened Picks on `team`'s guide in `arm`.
/// The Worker takes these fields and no other.
pub fn exposure(team: &str, arm: Arm, season: u16, week: u8) -> String {
    #[derive(Serialize)]
    struct Exposure<'a> {
        arm: &'static str,
        season: u16,
        week: u8,
        team: &'a str,
    }
    serde_json::to_string(&Exposure {
        arm: arm.name(),
        season,
        week,
        team,
    })
    .unwrap_or_default()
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

/// A game's verdict as the page showed it, which a fan can disagree with.
#[derive(Clone, Debug, PartialEq)]
pub struct Assessment {
    /// The team whose guide showed the verdict.
    pub team: String,
    pub arm: String,
    pub game: String,
    pub verdict: String,
}

impl Assessment {
    /// What the form says it is about, as short codes: the team and the game
    /// (whose id holds the season and week), the verdict shown and the arm.
    pub fn about(&self) -> About {
        About {
            item: format!("{}.{}", self.team, self.game),
            shown: self.verdict.clone(),
            variant: Some(self.arm.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use feedback_dioxus::Form;

    fn assessment() -> Assessment {
        Assessment {
            team: "CHI".to_string(),
            arm: "a".to_string(),
            game: "2026_12_PHI_DAL".to_string(),
            verdict: verdict(None, Tier::Negligible),
        }
    }

    /// Everything fans send stays on the page's own origin (FDBK-004), so
    /// the CSP needs no other host for it.
    #[test]
    fn the_pages_csp_allows_only_its_own_origin_for_what_fans_send() {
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
        assert!(connect.split(' ').any(|s| s == "'self'"), "{connect}");
        assert!(!connect.contains("telemetry"), "{connect}");
        assert!(csp.contains("frame-ancestors 'none'"));
        assert!(EXPOSURE_PATH.starts_with("/api/"));
    }

    #[test]
    fn a_disagreement_names_the_team_game_verdict_and_arm() {
        let form = Form {
            note: " Felt like it mattered ".to_string(),
            ..Form::for_product(&product())
        };
        let body = form.preview_on(&product(), "/?team=KC", Some(&assessment().about()));
        assert_eq!(
            body.unwrap_or_default(),
            format!(
                r#"{{"product":"bear-down","build":"{}","page":"/","topic":"verdict","note":"Felt like it mattered","about":{{"item":"CHI.2026_12_PHI_DAL","shown":"doesnt_matter","variant":"a"}}}}"#,
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    /// Every team, verdict and arm makes a body the form can send:
    /// the shared model refuses a code that is too long or has a character
    /// it doesn't allow, and Send would then stay off.
    #[test]
    fn every_verdict_can_be_disagreed_with() {
        for team in crate::teams::ALL {
            for shown in [
                verdict(Some(team), Tier::Matters),
                verdict(None, Tier::Small),
            ] {
                let about = Assessment {
                    team: team.to_string(),
                    verdict: shown,
                    ..assessment()
                }
                .about();
                let form = Form::for_product(&product());
                assert!(form.preview_on(&product(), "/", Some(&about)).is_ok());
            }
        }
    }

    /// The live Worker takes this product and topic, and exposures with
    /// these fields.
    #[test]
    fn the_worker_takes_what_the_page_sends() {
        let worker = include_str!("../../live/src/fans.rs");
        let product = product();
        assert!(worker.contains(&format!("product: \"{}\"", product.name)));
        assert!(worker.contains(&format!(
            "topics: &[\"{}\", \"{}\"]",
            product.topics[0].id,
            threats_product().topics[0].id
        )));
        assert!(worker.contains(EXPOSURE_PATH));
    }

    /// BEAR-030: a disagreement with the Threats list names the team, the
    /// week and the order shown, and every team's longest list fits the
    /// shared model's codes.
    #[test]
    fn a_disagreement_with_the_threats_names_the_team_week_and_order() {
        use bear_down_core::threats::{List, Row};
        let row = |rival: &str| Row {
            rival: rival.to_string(),
            one_seed: 0.01,
            division: 0.0,
            wild_card: 0.0,
            game: None,
        };
        let list = |rivals: &[&str]| List {
            season: 2026,
            week: 17,
            basis: String::new(),
            plays: None,
            rows: rivals.iter().map(|rival| row(rival)).collect(),
        };
        let product = threats_product();
        let form = Form {
            note: "The Vikings are too low".to_string(),
            ..Form::for_product(&product)
        };
        let short = list(&["SF", "MIN"]);
        let about = threats_about(&short.item("CHI"), &short.shown());
        assert_eq!(
            form.preview_on(&product, "/threats?team=KC", Some(&about))
                .unwrap_or_default(),
            format!(
                r#"{{"product":"bear-down","build":"{}","page":"/threats","topic":"threats","note":"The Vikings are too low","about":{{"item":"CHI.2026_17.threats","shown":"SF-MIN"}}}}"#,
                env!("CARGO_PKG_VERSION")
            )
        );
        for conference in [&crate::teams::ALL[..16], &crate::teams::ALL[16..]] {
            for team in conference {
                // The longest list a team can have: all 15 other teams of
                // a conference, whichever the names.
                let rivals: Vec<&str> = crate::teams::ALL
                    .iter()
                    .copied()
                    .filter(|rival| rival != team)
                    .rev()
                    .take(15)
                    .collect();
                let long = list(&rivals);
                let about = threats_about(&long.item(team), &long.shown());
                let form = Form::for_product(&product);
                assert!(
                    form.preview_on(&product, "/threats", Some(&about)).is_ok(),
                    "{team}: {}",
                    long.shown()
                );
            }
        }
        let empty = list(&[]);
        let about = threats_about(&empty.item("CHI"), &empty.shown());
        assert!(form.preview_on(&product, "/threats", Some(&about)).is_ok());
    }

    #[test]
    fn the_old_address_and_previews_take_no_feedback() {
        assert!(takes_feedback("bear-down.jimhillr.com"));
        assert!(takes_feedback("localhost"));
        assert!(!takes_feedback("jimhillr-bear-down.pages.dev"));
        assert!(!takes_feedback("abc123.jimhillr-bear-down.pages.dev"));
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
    fn an_exposure_names_the_arm_week_and_team_and_nothing_else() {
        assert_eq!(
            exposure("CHI", Arm::B, 2026, 12),
            r#"{"arm":"b","season":2026,"week":12,"team":"CHI"}"#
        );
        assert_ne!(
            exposure_key("CHI", Arm::A, 2026, 12),
            exposure_key("CHI", Arm::B, 2026, 12)
        );
    }

    #[test]
    fn another_teams_guide_names_its_team_and_keeps_its_own_keys() {
        let chiefs = Assessment {
            team: "KC".to_string(),
            ..assessment()
        };
        assert_eq!(chiefs.about().item, "KC.2026_12_PHI_DAL");
        assert!(exposure("KC", Arm::A, 2026, 13).ends_with(r#""team":"KC"}"#));
        assert_ne!(
            exposure_key("KC", Arm::A, 2026, 13),
            exposure_key("CHI", Arm::A, 2026, 13)
        );
    }
}
