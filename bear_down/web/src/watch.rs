//! "Watch every game": the cheapest way to watch the team's remaining
//! games at home (BEAR-013). The nightly build works out both plans (the
//! `watch` section of `rooting.json`, `docs/rooting-json.md`); the page
//! only asks whether the fan is in the team's home market, keeps the
//! answer in this browser and shows that plan. Never an address or a
//! location (Jim, 2026-12-05), and no antenna is counted. The words are
//! `bear_down_core::words::watch`, shared with `cli/src/places/watch.rs`.

use bear_down_core::words::watch as words;
use serde::{Deserialize, Deserializer};

pub use bear_down_core::words::watch::{ChannelSource, dollars};

/// Where the in-market answer is kept, in this browser only.
const MARKET_KEY: &str = "bear_down.watch_market";

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Watch {
    pub market: Market,
    pub in_market: Plan,
    pub out_of_market: Plan,
    pub offers: Vec<Offer>,
    /// Deals on those offers, shown beside a plan, never in its total.
    /// Missing in older files.
    #[serde(default)]
    pub deals: Vec<Deal>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Market {
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Plan {
    pub total_cents: u64,
    pub subscriptions: Vec<Subscription>,
    pub games: Vec<WatchGame>,
    /// The next cheapest plan with other services, at most $10 more.
    #[serde(default)]
    pub runner_up: Option<Box<Plan>>,
    /// What flexes could add (phase 5); missing until the model is on.
    #[serde(default)]
    pub flex: Option<Flex>,
    /// Plans that show fewer games for less, most games first; missing
    /// when there are none and in older files.
    #[serde(default)]
    pub fewer: Vec<Fewer>,
}

/// A plan that shows fewer of the games for less: the most games for its
/// price.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Fewer {
    pub total_cents: u64,
    /// How many of the plan's games it shows.
    pub shows: usize,
    pub subscriptions: Vec<Subscription>,
    /// The ids of the games it leaves out.
    pub missed: Vec<String>,
    /// Likely moves that take a game it shows off it.
    #[serde(default)]
    pub flex: Vec<FlexGame>,
}

/// The flex estimate on a plan: the league moving a Sunday afternoon game to
/// a night slot, and so to another service.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Flex {
    pub expected_cents: u64,
    /// Games over a 10% chance of moving to a service the plan lacks.
    pub games: Vec<FlexGame>,
    /// The plan that covers those games up front, when close in price.
    pub robust: Option<RobustPlan>,
    /// Switches between CBS and FOX that would hurt the plan; missing in
    /// files written before it was added.
    #[serde(default)]
    pub cross: Option<CrossFlex>,
}

/// Sunday afternoon games a switch between CBS and FOX would hurt.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct CrossFlex {
    pub games: usize,
    pub chance: f64,
    pub worst_cents: u64,
    pub lost: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct FlexGame {
    pub id: String,
    /// `SNF`, `MNF` or `TNF`, `SUN` for a night game moved out to a
    /// Sunday afternoon, or `SWAP` for a switch between CBS and FOX.
    pub window: String,
    pub outlet: String,
    pub gameday: String,
    pub chance: f64,
    pub added_cents: u64,
    /// Whether the plan as bought would no longer show it; missing in
    /// files written before it was added.
    #[serde(default)]
    pub lost: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RobustPlan {
    pub total_cents: u64,
    pub subscriptions: Vec<Subscription>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Subscription {
    pub offer: String,
    pub start: String,
    pub cancel_by: Option<String>,
    pub price_cents: u32,
    pub games: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct WatchGame {
    pub id: String,
    pub gameday: String,
    pub gametime: Option<String>,
    pub away: String,
    pub home: String,
    pub outlets: Vec<String>,
    pub watch: String,
    /// Where the outlets were found: `Some(None)` when the file says null
    /// (the Sunday afternoon rule or not set yet), `None` in files written
    /// before the field, which the page then says nothing about.
    #[serde(default, deserialize_with = "present")]
    pub source: Option<Option<String>>,
    #[serde(default)]
    pub checked: Option<String>,
}

/// Tells a field written as null apart from a missing one.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<String>>, D::Error> {
    Option::<String>::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Offer {
    pub id: String,
    pub name: String,
    pub price_cents: u32,
    pub period: String,
    pub source: String,
    pub checked: String,
    #[serde(default)]
    pub note: String,
}

/// A dated, sourced deal on one or more offers (`data/watch/deals.toml`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Deal {
    pub id: String,
    pub offers: Vec<String>,
    pub text: String,
    pub source: String,
    pub checked: String,
    #[serde(default)]
    pub ends: Option<String>,
}

/// The deals for `plan`: each only when the plan buys every offer it
/// names, in the file's order.
pub fn plan_deals(watch: &Watch, plan: &Plan) -> Vec<Deal> {
    watch
        .deals
        .iter()
        .filter(|deal| {
            deal.offers
                .iter()
                .all(|id| plan.subscriptions.iter().any(|s| &s.offer == id))
        })
        .cloned()
        .collect()
}

/// An offer's name, or its id when the file doesn't list it.
fn offer_name<'a>(id: &'a str, offers: &'a [Offer]) -> &'a str {
    offers
        .iter()
        .find(|offer| offer.id == id)
        .map_or(id, |offer| offer.name.as_str())
}

/// The line under a game: its outlets and what the plan watches it on.
pub fn game_line(game: &WatchGame, in_market: bool, offers: &[Offer]) -> String {
    words::game_line(
        &game.watch,
        offers
            .iter()
            .find(|offer| offer.id == game.watch)
            .map(|offer| offer.name.as_str()),
        &game.outlets,
        in_market,
    )
}

/// Where `game`'s channel comes from, or `None` when the page has nothing
/// to say: not set yet, or a file written before sources were added.
pub fn channel_source(game: &WatchGame) -> Option<ChannelSource> {
    let source = game.source.as_ref()?;
    words::channel_source(
        &game.watch,
        &game.outlets,
        source.as_deref(),
        game.checked.as_deref(),
    )
}

/// The line under the total that names the runner-up plan. `None` when the
/// plan has none.
pub fn runner_up_line(plan: &Plan, offers: &[Offer]) -> Option<String> {
    let runner_up = plan.runner_up.as_deref()?;
    let services: Vec<&str> = runner_up
        .subscriptions
        .iter()
        .map(|subscription| offer_name(&subscription.offer, offers))
        .collect();
    Some(words::runner_up_line(
        runner_up.total_cents.saturating_sub(plan.total_cents),
        &services,
        plan.subscriptions.len(),
        runner_up.subscriptions.len(),
    ))
}

/// The line under the total: how many of the fan's games could move to a
/// service the plan doesn't cover, and the most that could cost if every
/// one did (for a game that could go two ways, the dearer). `None` without
/// an estimate or when no game could.
pub fn flex_line(plan: &Plan) -> Option<String> {
    let moves = &plan.flex.as_ref()?.games;
    let (games, worst_cents) = words::flex_worst(
        moves
            .iter()
            .map(|game| (game.id.as_str(), game.added_cents)),
    );
    words::flex_line(games, worst_cents)
}

/// The line on switches between CBS and FOX that would hurt the plan.
/// `None` without an estimate or when none would.
pub fn cross_line(plan: &Plan) -> Option<String> {
    let cross = plan.flex.as_ref()?.cross.as_ref()?;
    Some(words::cross_line(
        cross.games,
        cross.chance,
        cross.worst_cents,
        cross.lost,
    ))
}

/// What could happen to one game: "a 1 in 3 chance it moves to Thursday
/// night on Prime Video (+$8.99)".
pub fn flex_warning(game: &FlexGame) -> String {
    words::flex_warning(
        game.chance,
        &game.window,
        &game.outlet,
        game.added_cents,
        game.lost,
    )
}

/// One line of a list of likely moves, from the plan's games: "Lions at
/// Bears, Sun, Jan 3: a 1 in 20 chance ...".
pub fn flex_game_line(moved: &FlexGame, plan: &Plan) -> String {
    let warning = flex_warning(moved);
    plan.games
        .iter()
        .find(|game| game.id == moved.id)
        .map_or_else(
            || format!("{}: {warning}", moved.id),
            |game| {
                words::flex_game(
                    &bear_down_core::words::schedule::matchup(&game.away, &game.home),
                    &game.gameday,
                    &warning,
                )
            },
        )
}

/// The line that opens one plan for fewer games: "$8.99 for 1 of 3
/// games: Prime Video".
pub fn fewer_line(fewer: &Fewer, plan: &Plan, offers: &[Offer]) -> String {
    let services: Vec<&str> = fewer
        .subscriptions
        .iter()
        .map(|subscription| offer_name(&subscription.offer, offers))
        .collect();
    words::fewer_line(fewer.total_cents, fewer.shows, plan.games.len(), &services)
}

/// "Misses Chiefs at 49ers, Sun, Dec 27, on FOX", from the plan's games.
pub fn misses_line(fewer: &Fewer, plan: &Plan, in_market: bool) -> String {
    let games: Vec<String> = fewer
        .missed
        .iter()
        .map(|id| {
            plan.games.iter().find(|game| &game.id == id).map_or_else(
                || id.clone(),
                |game| {
                    words::missed_game(
                        &bear_down_core::words::schedule::matchup(&game.away, &game.home),
                        &game.gameday,
                        &game.outlets,
                        in_market,
                    )
                },
            )
        })
        .collect();
    words::misses(&games)
}

/// The summary of the plan that covers the likely flexes now.
pub fn robust_line(plan: &Plan) -> Option<String> {
    let robust = plan.flex.as_ref()?.robust.as_ref()?;
    Some(words::robust_line(robust.total_cents, plan.total_cents))
}

/// One line of the subscribe-and-cancel plan.
pub fn step(subscription: &Subscription, offers: &[Offer]) -> String {
    words::step(
        offer_name(&subscription.offer, offers),
        subscription.price_cents,
        subscription.games.len(),
        subscription.cancel_by.as_deref(),
    )
}

/// "$8.99 a month" or "$108.00 for the season".
pub fn price(offer: &Offer) -> String {
    words::price(offer.price_cents, &offer.period)
}

/// Whether this browser's answer is "in market" (the default).
pub fn saved_in_market() -> bool {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(MARKET_KEY).ok().flatten())
        .is_none_or(|value| value != "out")
}

/// Keeps the answer in this browser, like the star.
pub fn save_in_market(in_market: bool) {
    if let Some(storage) = crate::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(MARKET_KEY, if in_market { "in" } else { "out" });
    }
}

/// The plan for the fan's answer.
pub fn plan(watch: &Watch, in_market: bool) -> &Plan {
    if in_market {
        &watch.in_market
    } else {
        &watch.out_of_market
    }
}

/// The rooting guide's line for one of the team's games this week: the
/// channel and the service that shows it ("FOX · FOX One"). `None` for a
/// game the plan doesn't list (another team's game).
pub fn guide_line(watch: &Watch, game_id: &str, in_market: bool) -> Option<String> {
    let game = plan(watch, in_market)
        .games
        .iter()
        .find(|game| game.id == game_id)?;
    Some(game_line(game, in_market, &watch.offers))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(id: &str, period: &str) -> Offer {
        Offer {
            id: id.into(),
            name: "Prime Video".into(),
            price_cents: 899,
            period: period.into(),
            source: "https://example.com".into(),
            checked: "2026-12-05".into(),
            note: String::new(),
        }
    }

    fn game(watch: &str, outlets: &[&str]) -> WatchGame {
        WatchGame {
            id: "2026_16_GB_CHI".into(),
            gameday: "2026-12-25".into(),
            gametime: Some("20:15".into()),
            away: "GB".into(),
            home: "CHI".into(),
            outlets: outlets.iter().map(|code| (*code).to_string()).collect(),
            watch: watch.into(),
            source: Some(None),
            checked: None,
        }
    }

    #[test]
    fn formats_money() {
        assert_eq!(dollars(3797), "$37.97");
        assert_eq!(dollars(10_800), "$108.00");
        assert_eq!(dollars(5), "$0.05");
        assert_eq!(price(&offer("prime", "month")), "$8.99 a month");
        assert_eq!(price(&offer("ticket", "season")), "$8.99 for the season");
    }

    #[test]
    fn says_how_each_game_is_watched() {
        let offers = [offer("prime", "month")];
        assert_eq!(
            game_line(&game("unknown", &[]), true, &offers),
            "Channel not set yet"
        );
        assert_eq!(
            game_line(&game("prime", &["PRIME"]), true, &offers),
            "Prime Video · Prime Video"
        );
        assert_eq!(
            game_line(&game("free", &["NETFLIX", "LOCAL"]), false, &offers),
            "Netflix · Free"
        );
    }

    #[test]
    fn names_where_each_channel_comes_from() -> Result<(), serde_json::Error> {
        let mut listed = game("prime", &["PRIME"]);
        listed.source = Some(Some(
            "Thursday night window, Prime Video's package: https://example.com/tnf".into(),
        ));
        listed.checked = Some("2026-12-05".into());
        assert_eq!(
            channel_source(&listed),
            Some(ChannelSource::Checked {
                text: "Checked Sat, Dec 5: Thursday night window, Prime Video's package".into(),
                url: Some("https://example.com/tnf".into()),
            })
        );
        listed.source = Some(Some("https://example.com/mnf".into()));
        assert_eq!(
            channel_source(&listed),
            Some(ChannelSource::Checked {
                text: "Checked Sat, Dec 5".into(),
                url: Some("https://example.com/mnf".into()),
            })
        );
        assert_eq!(
            channel_source(&game("fox-one", &["FOX"])),
            Some(ChannelSource::Rule)
        );
        assert_eq!(channel_source(&game("unknown", &[])), None);
        let old: WatchGame = serde_json::from_str(
            r#"{"id":"a","gameday":"2026-12-13","gametime":null,"away":"CLE","home":"CHI","outlets":["FOX"],"watch":"fox-one"}"#,
        )?;
        assert_eq!(old.source, None);
        assert_eq!(channel_source(&old), None);
        let rule: WatchGame = serde_json::from_str(
            r#"{"id":"a","gameday":"2026-12-13","gametime":null,"away":"CLE","home":"CHI","outlets":["FOX"],"watch":"fox-one","source":null,"checked":null}"#,
        )?;
        assert_eq!(channel_source(&rule), Some(ChannelSource::Rule));
        Ok(())
    }

    #[test]
    fn words_the_flex_estimate() -> Result<(), serde_json::Error> {
        let json = r#"{"total_cents":4797,"subscriptions":[],"games":[],
            "flex":{"expected_cents":270,"seasons":[2023,2024,2025],
              "games":[{"id":"2026_16_CHI_GB","window":"TNF","outlet":"PRIME","gameday":"2026-12-24","chance":0.3,"added_cents":899},
                {"id":"2026_17_BUF_CHI","window":"SUN","outlet":"FOX","gameday":"2027-01-03","chance":0.2,"added_cents":1999,"lost":true},
                {"id":"2026_17_BUF_CHI","window":"SUN","outlet":"CBS","gameday":"2027-01-03","chance":0.1,"added_cents":0,"lost":true}],
              "robust":{"total_cents":5696,"subscriptions":[]}}}"#;
        let plan: Plan = serde_json::from_str(json)?;
        assert_eq!(
            flex_line(&plan).as_deref(),
            Some(
                "2 of your games could move to a service this plan doesn't cover. If both did, up to $28.98 more"
            )
        );
        let flex = plan.flex.as_ref().map(|flex| flex_warning(&flex.games[0]));
        assert_eq!(
            flex.as_deref(),
            Some("a 1 in 3 chance it moves to Thursday night on Prime Video (+$8.99)")
        );
        let lost: FlexGame = serde_json::from_str(
            r#"{"id":"2026_16_BUF_CHI","window":"SUN","outlet":"FOX","gameday":"2026-12-27","chance":0.2,"added_cents":700,"lost":true}"#,
        )?;
        assert_eq!(
            flex_warning(&lost),
            "a 1 in 5 chance it moves to Sunday afternoon on FOX, which your plan doesn't show (+$7.00 to keep it)"
        );
        assert_eq!(
            robust_line(&plan).as_deref(),
            Some("Or cover them now for $8.99 more ($56.96 in all)")
        );
        // No estimate, or nothing to add: no line.
        let plain: Plan =
            serde_json::from_str(r#"{"total_cents":0,"subscriptions":[],"games":[]}"#)?;
        assert_eq!(flex_line(&plain), None);
        assert_eq!(cross_line(&plain), None);
        let crossed: Plan = serde_json::from_str(
            r#"{"total_cents":899,"subscriptions":[],"games":[],
            "flex":{"expected_cents":0,"seasons":[2025],"games":[],"robust":null,
              "cross":{"games":3,"chance":0.016,"worst_cents":1999,"lost":true}}}"#,
        )?;
        assert_eq!(flex_line(&crossed), None);
        assert_eq!(
            cross_line(&crossed).as_deref(),
            Some(
                "3 of your Sunday afternoon games could be switched between CBS and FOX, about 1 in 63 each. If one is, this plan won't show it: up to $19.99 more to keep it."
            )
        );
        assert_eq!(robust_line(&plain), None);
        Ok(())
    }

    #[test]
    fn names_the_runner_up_plan() {
        let subscription = |offer: &str| Subscription {
            offer: offer.into(),
            start: "2026-12-06".into(),
            cancel_by: Some("2027-01-04".into()),
            price_cents: 899,
            games: vec!["a".into()],
        };
        let offers = [
            Offer {
                id: "fox-one".into(),
                name: "FOX One".into(),
                ..offer("fox-one", "month")
            },
            Offer {
                id: "youtube-tv".into(),
                name: "YouTube TV".into(),
                ..offer("youtube-tv", "month")
            },
        ];
        let mut plan = Plan {
            total_cents: 3797,
            subscriptions: (0..7).map(|_| subscription("prime")).collect(),
            games: Vec::new(),
            runner_up: None,
            flex: None,
            fewer: Vec::new(),
        };
        assert_eq!(runner_up_line(&plan, &offers), None);
        plan.runner_up = Some(Box::new(Plan {
            total_cents: 4501,
            subscriptions: vec![
                subscription("fox-one"),
                subscription("youtube-tv"),
                subscription("fox-one"),
            ],
            games: Vec::new(),
            runner_up: None,
            flex: None,
            fewer: Vec::new(),
        }));
        assert_eq!(
            runner_up_line(&plan, &offers).as_deref(),
            Some("For $7.04 more: FOX One and YouTube TV, 3 subscriptions instead of 7")
        );
    }

    #[test]
    fn names_a_plan_for_fewer_games_and_what_it_misses() {
        let offers = [offer("prime", "month")];
        let mut skipped = game("fox-one", &["FOX"]);
        skipped.id = "2026_16_KC_SF".into();
        skipped.away = "KC".into();
        skipped.home = "SF".into();
        skipped.gameday = "2026-12-27".into();
        let plan = Plan {
            total_cents: 2898,
            subscriptions: Vec::new(),
            games: vec![skipped, game("prime", &["PRIME"])],
            runner_up: None,
            flex: None,
            fewer: Vec::new(),
        };
        let fewer = Fewer {
            total_cents: 899,
            shows: 1,
            subscriptions: vec![Subscription {
                offer: "prime".into(),
                start: "2026-12-25".into(),
                cancel_by: Some("2027-01-23".into()),
                price_cents: 899,
                games: vec!["2026_16_GB_CHI".into()],
            }],
            missed: vec!["2026_16_KC_SF".into()],
            flex: Vec::new(),
        };
        assert_eq!(
            fewer_line(&fewer, &plan, &offers),
            "$8.99 for 1 of 2 games: Prime Video"
        );
        assert_eq!(
            misses_line(&fewer, &plan, true),
            "Misses Chiefs at 49ers, Sun, Dec 27, on FOX"
        );
    }

    #[test]
    fn writes_each_step_of_the_plan() {
        let offers = [offer("prime", "month")];
        let monthly = Subscription {
            offer: "prime".into(),
            start: "2026-12-06".into(),
            cancel_by: Some("2027-01-04".into()),
            price_cents: 899,
            games: vec!["a".into(), "b".into()],
        };
        assert_eq!(
            step(&monthly, &offers),
            "Prime Video, $8.99: cancel by Mon, Jan 4 (2 games)"
        );
        let season = Subscription {
            cancel_by: None,
            games: vec!["a".into()],
            ..monthly
        };
        assert_eq!(
            step(&season, &offers),
            "Prime Video, $8.99 for the rest of the season (1 game)"
        );
    }

    fn sample_watch() -> Watch {
        let plan = |watch: &str, cents: u64| Plan {
            total_cents: cents,
            subscriptions: Vec::new(),
            games: vec![game(watch, &["FOX"])],
            runner_up: None,
            flex: None,
            fewer: Vec::new(),
        };
        Watch {
            market: Market {
                name: "Chicago".into(),
                description: "The Chicago TV area.".into(),
            },
            in_market: plan("fox-one", 3797),
            out_of_market: plan("sunday-ticket", 12_598),
            offers: vec![
                Offer {
                    id: "fox-one".into(),
                    name: "FOX One".into(),
                    ..offer("fox-one", "month")
                },
                Offer {
                    id: "sunday-ticket".into(),
                    name: "NFL Sunday Ticket".into(),
                    ..offer("sunday-ticket", "season")
                },
            ],
            deals: Vec::new(),
        }
    }

    #[test]
    fn a_deal_shows_only_beside_a_plan_that_buys_all_its_offers() {
        let subscription = |offer: &str| Subscription {
            offer: offer.into(),
            start: "2026-12-13".into(),
            cancel_by: None,
            price_cents: 999,
            games: Vec::new(),
        };
        let deal = |id: &str, offers: &[&str]| Deal {
            id: id.into(),
            offers: offers.iter().map(|o| (*o).to_string()).collect(),
            text: "A deal.".into(),
            source: "https://example.com".into(),
            checked: "2026-12-14".into(),
            ends: None,
        };
        let mut watch = sample_watch();
        watch.deals = vec![
            deal("bundle", &["fox-one", "espn-unlimited"]),
            deal("fox", &["fox-one"]),
        ];
        let mut plan = watch.in_market.clone();
        plan.subscriptions = vec![subscription("fox-one")];
        let ids = |plan: &Plan| {
            plan_deals(&watch, plan)
                .into_iter()
                .map(|d| d.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&plan), ["fox"]);
        plan.subscriptions.push(subscription("espn-unlimited"));
        assert_eq!(ids(&plan), ["bundle", "fox"]);
        assert!(ids(&watch.out_of_market).is_empty());
        // Older files have no deals.
        let json = r#"{"market":{"name":"a","description":"b"},"in_market":{"total_cents":0,"subscriptions":[],"games":[]},"out_of_market":{"total_cents":0,"subscriptions":[],"games":[]},"offers":[]}"#;
        assert!(serde_json::from_str::<Watch>(json).is_ok_and(|w| w.deals.is_empty()));
    }

    #[test]
    fn the_guide_names_each_team_game_channel_and_service() {
        let watch = sample_watch();
        assert_eq!(
            guide_line(&watch, "2026_16_GB_CHI", true).as_deref(),
            Some("FOX · FOX One")
        );
        assert_eq!(
            guide_line(&watch, "2026_16_GB_CHI", false).as_deref(),
            Some("FOX · NFL Sunday Ticket")
        );
        assert_eq!(guide_line(&watch, "2026_16_KC_DEN", true), None);
    }
}
