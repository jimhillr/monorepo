//! Redirects for old links whose page moved within its own host, when only
//! the query says where: Cloudflare Pages' `_redirects` matches paths, not
//! queries, so these are rules of the zone's Single Redirects ruleset
//! (`zones.rs`), beside the ones that send a whole host elsewhere.

use super::zones::Zone;
use crate::tfschema::cloudflare::{
    BuildRuleset_Rules, BuildRuleset_Rules_ActionParameters,
    BuildRuleset_Rules_ActionParameters_FromValue,
    BuildRuleset_Rules_ActionParameters_FromValue_TargetUrl, Ruleset_Rules,
};

/// The teams with a page of their own at `/teams/<team>`: every one
/// `bear_down/core/src/names.rs` lists but the Bears, whose page is `/`.
const BEAR_DOWN_TEAMS: &[&str] = &[
    "ARI", "ATL", "BAL", "BUF", "CAR", "CIN", "CLE", "DAL", "DEN", "DET", "GB", "HOU", "IND",
    "JAX", "KC", "LV", "LAC", "LA", "MIA", "MIN", "NE", "NO", "NYG", "NYJ", "PHI", "PIT", "SF",
    "SEA", "TB", "TEN", "WAS",
];

/// The team a request asks for, as Bear Down's app reads it: the first
/// `team` of the query, in any case.
const TEAM: &str = "upper(http.request.uri.args[\"team\"][0])";

/// The old link redirects of each zone, by the zone's name.
pub fn rules(zone: &Zone) -> Vec<Ruleset_Rules> {
    match zone.name {
        "jimhillr.com" => vec![bear_down_team(&zone.fqdn("bear-down"))],
        _ => Vec::new(),
    }
}

/// Bear Down's team links from before each team had a page (`/?team=DET`)
/// go to that page (`/teams/DET`), so the team shows at first paint and in a
/// link preview (`bear_down` decision 0011). Only a team in the list matches, so
/// the query never picks any other address. A link that also has a `view=`
/// is to another place (`/?team=DET&view=schedule`), which the app opens.
/// The whole query is kept, `team` included: Cloudflare allows
/// `remove_query_args()` only in Transform Rules, and the app drops it.
fn bear_down_team(host: &str) -> Ruleset_Rules {
    let teams: Vec<String> = BEAR_DOWN_TEAMS
        .iter()
        .map(|team| format!("\"{team}\""))
        .collect();
    BuildRuleset_Rules {
        action: "redirect".into(),
        expression: format!(
            "(http.host eq \"{host}\" and http.request.uri.path eq \"/\" and {TEAM} in {{{}}} and not http.request.uri.query contains \"view=\")",
            teams.join(" ")
        )
        .into(),
    }
    .build()
    .set_ref("old_link_bear_down_team")
    .set_description(format!("301 {host}/?team=<team> to /teams/<team>"))
    .set_enabled(true)
    .set_action_parameters(
        BuildRuleset_Rules_ActionParameters {}
            .build()
            .set_from_value(
                BuildRuleset_Rules_ActionParameters_FromValue {
                    target_url: BuildRuleset_Rules_ActionParameters_FromValue_TargetUrl {}
                        .build()
                        .set_expression(format!("concat(\"https://{host}/teams/\", {TEAM})")),
                }
                .build()
                .set_status_code(301.0)
                .set_preserve_query_string(true),
            ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    #[test]
    fn every_team_but_the_bears_is_redirected() -> anyhow::Result<()> {
        let names = include_str!("../../../bear_down/core/src/names.rs");
        let list = names
            .split_once("pub const ALL: [&str; 32] = [")
            .and_then(|(_, rest)| rest.split_once("];"))
            .context("names.rs has no list of teams")?
            .0;
        let teams: Vec<&str> = list
            .split(',')
            .map(|team| team.trim().trim_matches('"'))
            .filter(|team| !team.is_empty() && *team != "CHI")
            .collect();
        assert_eq!(BEAR_DOWN_TEAMS, teams);
        Ok(())
    }

    #[test]
    fn an_old_bear_down_team_link_goes_to_the_teams_page() -> anyhow::Result<()> {
        let synth = crate::stacks::cloudflare::synth(&[], &[])?;
        let rules =
            &synth.json["resource"]["cloudflare_ruleset"]["jimhillr_com_redirects"]["rules"];
        let rule = rules
            .as_array()
            .and_then(|rules| rules.iter().find(|r| r["ref"] == "old_link_bear_down_team"))
            .context("no rule")?;
        let expression = rule["expression"].as_str().context("no expression")?;
        for part in [
            "http.host eq \"bear-down.jimhillr.com\"",
            "http.request.uri.path eq \"/\"",
            "upper(http.request.uri.args[\"team\"][0]) in {\"ARI\" ",
            "not http.request.uri.query contains \"view=\"",
        ] {
            assert!(expression.contains(part), "{part} isn't in {expression}");
        }
        assert!(!expression.contains("\"CHI\""), "/ is the Bears' page");
        let to = &rule["action_parameters"]["from_value"];
        assert_eq!(
            to["target_url"]["expression"],
            "concat(\"https://bear-down.jimhillr.com/teams/\", upper(http.request.uri.args[\"team\"][0]))"
        );
        assert_eq!(to["preserve_query_string"], true);
        Ok(())
    }
}
