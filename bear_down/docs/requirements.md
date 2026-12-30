# bear_down requirements

What the rooting guide must do for a Bears fan, in the format of
[standards/docs/evals.md](../../standards/docs/evals.md). Written
2026-11-26 from Jim's feedback on the first live version. How we get there is
in [plans/2026-11-robust-recommendations.md](plans/2026-11-robust-recommendations.md).
Since [decision 0011](decisions/0011-any-team.md) a fan can pick any team,
and BEAR-001 to BEAR-008 hold for that team's guide: read "the Bears" as
the team picked.

The hard part, and the reason the app exists: most games touch the Bears
through more than one channel, and the channels often pull opposite ways.
Take Saints at Bengals in week 12 of 2026:

- The Bears beat the Saints in week 11, so a Saints win raises the Bears'
  strength of victory, a tiebreaker.
- The Saints are an NFC team, so a Saints loss keeps one more NFC team
  behind the Bears in the wild-card race.
- The Bengals are an AFC team, so their result also changes the field the
  Bears could meet in the Super Bowl.

A fan can't weigh those by hand. The app has to, and then say in plain words
which effects exist, which way each one pulls, how big each is and what the
net is, including when the net is close to zero.

## BEAR-001: Every game this week gets a verdict

- Priority: must
- Why: a fan watching any game wants to know whom to cheer for, not only for
  the games the app finds interesting.
- Accept: every regular-season game left in the current week appears once,
  with either a team to root for or "doesn't matter", and the Bears' own game
  is always a pick. A side proven to help the Bears
  ([decision 0027](decisions/0027-a-pick-is-proven-from-stated-axioms.md)) is
  always shown, however small the help (Jim, 2026-12-28: "No, always pick a
  side"), and in place of any estimate. A game proven to settle neither way
  says "Could go either way". A game that isn't proven yet keeps its estimated
  pick, so no week is empty, and is marked as an estimate wherever the page
  has proven sides too.

## BEAR-002: A pick says how much it helps

- Priority: must
- Why: a 3-point swing and a 0.03-point swing are different kinds of
  important, and fans want to know which games to really care about.
- Accept: each pick says why in words, with no percentage until a tap. A
  proven pick has none at all: its **Why it matters** says what is proven, with
  a link to how we pick a side. An estimated pick's shows the change in the Bears' Super Bowl odds
  (and playoff odds) between the two results, signed for the team picked.
  There is one list, with nothing to choose what it is ranked by
  ([decision 0025](decisions/0025-a-scenario-for-every-magic-number.md)).
  The Bears' own game comes first, then the proven picks by how much they
  help, those that only move a tiebreaker under their own heading. Then come the
  estimated picks: games that count toward a magic number (BEAR-024), then the
  rest by the size of that change. The Bears' own odds are behind one
  closed line, "Our estimates"
  ([decision 0024](decisions/0024-rules-first-then-ratings-then-odds.md)).

## BEAR-003: Every game explains how it reaches the Bears

- Priority: must
- Why: Jim, 2026-11-26: the odds change alone isn't enough; the app is meant
  to sort out the tiebreaker, head-to-head, strength-of-schedule and
  seeding effects for its users.
- Accept: every game says in a sentence how it helps. Every estimated game, picks and "doesn't matter" alike, lists each channel
  through which it can affect the Bears (division race, wild-card race,
  seeding, head-to-head, division and conference record, common games,
  strength of victory, strength of schedule, likely playoff and Super Bowl
  opponents), with the direction and rough size of each one that is open.

## BEAR-004: Conflicting effects are named and netted

- Priority: must
- Why: Saints at Bengals shows that one result can help through one channel
  and hurt through another; a fan needs to see both and the balance.
- Accept: on an estimated game, when channels pull opposite ways, the explanation names each side,
  which team each favors and its size, then the net and which side wins.

## BEAR-005: "Doesn't matter" is earned and explained

- Priority: must
- Why: Jim, 2026-11-26: each "doesn't matter" should still say how the game
  touches the Bears, or why it can't.
- Accept: a proven game is "doesn't matter" only when no result can change the
  Bears' seed, and says so. An estimated one is only when its net swing on the
  Bears' Super Bowl odds is confidently under 0.05 points. Its explanation is
  specific to that game: it says which channels are closed and why (for
  example "neither team is on the Bears' schedule" or "both teams are
  eliminated") and how small the open ones are. No two games share the same
  explanation unless their situations are the same.

## BEAR-006: Tiebreaker claims are exact

- Priority: should
- Why: a wrong tiebreaker claim is worse than none, and fans check them.
- Accept: a tiebreaker named in an explanation is the step of the NFL
  procedure that actually separates the Bears from that team in the
  simulations where the game changed the Bears' seed, and the share of
  those simulations is shown.

## BEAR-007: Estimates use the best available odds, and no game shows them

- Priority: should
- Why: Jim, 2026-11-26: the model leaned too heavily on Elo. Jim,
  2026-12-27: "I just want the verifiable results in the app."
- Accept: games with a betting line use it; only games without one use Elo.
  That feeds the picks until they are proven, and stays out of sight: no
  page names a favorite, a betting line or a game's chance of winning, open
  or closed ([decision 0028](decisions/0028-only-what-can-be-checked.md)).

## BEAR-008: The page says how fresh it is

- Priority: must
- Why: the guide is rebuilt from a data file that can lag the games.
- Accept: the page shows when it was generated and the latest game included.

## BEAR-010: Fans can say when a verdict looks wrong

- Priority: should
- Why: the "doesn't matter" line and the explanations were set by
  judgment, and fans are the ones who can tell (Jim, 2026-11-26;
  [plans/2026-11-fan-feedback.md](plans/2026-11-fan-feedback.md)).
- Accept: every game of this week's guide, on every team's
  guide, has a "Disagree? Tell us why" button (Jim, 2026-12-08: keep it
  short) whose form names the game and the verdict shown, shows
  exactly what is sent, to Bear Down's own origin, and sends only on Send, with the fan's
  reason; it is offered under Do Not Track and Global Privacy Control,
  since the fan sends it on purpose (Jim, 2026-12-05: "So maybe rather
  than votes just specific feedback"). The counts reach the repo weekly
  as files, without the reasons' text, and the summary shows each A/B
  arm's results.

## BEAR-011: Playoff weeks get a guide

- Priority: should
- Why: decision 0008 left the playoffs out of v1; a fan still wants to know
  whom to cheer for while the Bears are alive in January.
- Accept: in a playoff week every game left in the round appears with a
  verdict on the Bears' Super Bowl odds, explained through the Bears'
  bracket or the Super Bowl opponent rather than regular-season
  tiebreakers; the page names the round; and once the Bears are out it says there is nothing left to
  root for.

## BEAR-012: A fan can pick any team

- Priority: should
- Why: Jim, 2026-11-28: "We should also make it so that you can pick any
  team in the bear_down app and get recommendations"
  ([decision 0011](decisions/0011-any-team.md)).
- Accept: the page offers all 32 teams; picking one shows that team's
  guide, built nightly like the Bears', with BEAR-001 to BEAR-008 holding
  for it and every explanation naming that team, never the Bears unless
  they play in the game. The choice is kept in the link. A visit
  without one opens on the team the fan starred, or else the Bears (Jim,
  2026-12-05: "Lets make sure it always defaults to bears", then "Put a
  star on a team and it will always load that team").
  The page then reads as that team's page: its colors (decision 0012),
  and its fans' rallying cry as the heading and the tab title, such as
  "Who Dey" for the Bengals (Jim, 2026-12-06; decision 0014, sources in
  [team-cries.md](team-cries.md)).

## BEAR-013: The cheapest way to watch every game

- Priority: should
- Why: Jim, 2026-12-05: "calculates the minimum cost to watch all of your
  teams games at home. With games being on different stations and
  streaming etc..., we should calculate the minimum cost to watch them all
  via minimal subscriptions"
  ([plan](plans/2026-12-cheapest-way-to-watch.md)).
- Accept: for the team picked, and for the fan's choice of in market or
  out of market (with the team's home TV market described beside the
  choice; Jim, 2026-12-05: "I don't want users putting in their
  address"), the page shows the least total cost to
  watch every remaining regular-season game at home, with the plan that
  reaches it (what to subscribe to, from when, and when to cancel) and the
  outlet for each game. The total is the true minimum over the listed
  offers, every price and hand-entered broadcast shows its source and the
  date it was checked. The page asks for nothing beyond that one choice:
  never an address, ZIP code or location. It assumes the fan has no
  antenna (Jim, 2026-12-05: "assume people aren't using antenna"). The estimate also
  shows the expected extra cost of games the league may flex to another
  outlet, from a model fitted on past seasons' flexes, and names each
  game with a real chance of moving to an outlet the plan lacks (Jim,
  2026-12-05). Deals on the services a plan buys (bundles, memberships
  that include one, dated promotions) are shown beside it, each with a
  source, the date checked and its end date when it has one, never folded
  into the total and with no affiliate links or tracking (Jim, 2026-12-06:
  "see if streaming services have promotional deals that would reduce the
  cost and highlight that somehow").

## BEAR-014: A fan can look back at past weeks

- Priority: should
- Why: a fan wants to check what the page said about a week that's been
  played, and how the picks look with today's model
  ([archive plan](plans/2026-11-archive.md)).
- Accept: the week bar (BEAR-025) offers every played regular-season week
  of the current season, for every team (the Bears' only until
  2026-12-13, [decision 0011](decisions/0011-any-team.md)). Picking one
  shows that week's guide, rebuilt from the results known before it, with
  what was certain then for that team (BEAR-024, from the results before the
  week alone; nothing shows for a week before anything was certain or close),
  with a note that says so and a way back to this week; a past week sends
  no votes or telemetry. Schedule shows its final scores, each with whether
  the result was good or bad for the team. The deployed site serves `/archive/index.json`
  naming those weeks and a guide file for each week and team.

## BEAR-015: Live scores say how old they are

- Priority: should
- Why: on game day a fan wants the score without leaving the page, and an
  old score shown as current is worse than none
  ([real-time plan](plans/2026-12-real-time.md), "Trust";
  [decision 0015](decisions/0015-live-data-apart-from-the-simulation.md)).
- Accept: while a game is on, its card shows the score, quarter and clock
  from the live Worker's [`bear-down-live/1`](live-format.md) file, and
  the page says "Live scores updated N seconds ago, from <source>". Past
  30 seconds it says **Delayed**; past 2 minutes it takes live scores down
  and the card goes back to "In progress". A game is final only when the
  source says so, and "Final, being checked" when the second source
  disagrees. When the Worker is paused or has no source the page says so
  or shows only the kickoff clock. While there is a source and a game on
  by the clock has no score, the page says why within 2 seconds: that it is getting the scores, that
  they aren't reaching it (its asks keep failing, or one has had no answer
  for 8 seconds), or that they don't show the game as started, the last two
  with a short code. The page asks for the first score as
  it opens, and at the interval the file names only once it has an
  answer; a first ask that fails is tried again within seconds. A reload shows
  the last scores the tab read at once, under the same age rules, and asks
  again no sooner than the page would have, however often it is reloaded.
  While the file offers push, the page opens one connection instead and
  each new file is sent to it, and it goes back to asking when that
  connection fails. It asks only while the tab is visible and the fan is
  online, and at once when a hidden tab is seen again after its wait has
  run out, with no cookies or identifiers.

## BEAR-016: The odds are calibrated and the record is shown

- Priority: should
- Why: the page asks fans to trust its odds, and trust depends on the
  model being good and on anyone being able to check it. Before this, the
  only trust signal was "from 100,000 simulated seasons", and past weeks
  were rebuilt with today's model, so nobody could check what was
  actually published
  ([prediction model plan](plans/2026-12-prediction-model.md), finding 5).
- Accept: every build the live site publishes during a season is kept as
  published (every team's playoff and Super Bowl odds and each game's win
  chance, with the model version) in Bear Down's own database, one entry
  per build that can't be changed afterward
  ([decision 0016](decisions/0016-track-record-in-bear-downs-own-database.md)). The page's
  **How it works** page shows that record scored against
  what happened (each game on the last chance shown before it, season
  odds on the first build of each week; a Brier score beside always
  saying how often it happens, and "when we said 60 to 70%, it happened
  N%" by range), says when there are too few results to judge, shows the
  same scores for 2005 to 2025 from the backtest, and says in plain words
  what the model uses (the betting line, then Elo ratings from results)
  and can't see (injuries, rest and weather beyond the line), and why a
  70% call still misses three times in ten. The footer's simulated-seasons
  line links to it. The odds stay calibrated: the backtest's calibration
  slope for playoff odds stays between 0.85 and 1.15 and its Brier score
  under 0.131 and the base rate's (`season_odds_do_not_get_worse`).
  A past week in the archive, rebuilt with today's model, also shows what
  the page published that week when the record holds it: the team's season
  odds, with the model version that made them.

## BEAR-017: A pick that rests on an assumption says so

- Priority: should
- Why: a pick is clear when its swing beats the simulation's noise, which
  says nothing about whether the model is right, and a firm "root for"
  that flips under a reasonable change of assumptions costs trust
  ([prediction model plan](plans/2026-12-prediction-model.md), finding 4;
  [decision 0017](decisions/0017-second-opinions-on-each-pick.md)).
- Accept: every guide measures each game again under the second opinions
  in decision 0017 and writes, for every swing clear of noise, the ones it
  doesn't hold under (`flips_under` in [rooting.json](rooting-json.md)).
  A pick is firm only when that list is empty; otherwise the page shows
  "Probably the <team>" instead of "Root for the <team>", and its first
  reason names the assumption it depends on. A game whose direction
  differs between settings is never labeled firm.

## BEAR-018: The week ahead in one place

- Priority: should
- Why: Jim, 2026-12-06: "a fan needing no other site than ours to be a
  fan"; he chose all four sections of
  [decision 0018](decisions/0018-what-a-fan-needs-beyond-the-guide.md)
  on 2026-12-13, the week ahead among them.
- Accept: the menu's Schedule (`/schedule`) shows every game of
  the picked week (BEAR-025) in kickoff order and grouped by day. A finished game
  shows its final score and whether the result was good or bad for the
  fan's team by our verdict before the week began, collapsed, opening
  onto that verdict in the past tense (Jim, 2026-12-14). A game still to
  come shows its kickoff time, who shows it (with
  where that comes from: the date we checked it and a link, or the Sunday
  afternoon rule), and who to root for or why nobody, as Picks has
  it, the team's own game marked. A game that counts toward a magic number
  (BEAR-024) takes the side that helps. No percentage shows until a
  finished game is opened, and the section says the numbers are on Picks
  ([decision 0024](decisions/0024-rules-first-then-ratings-then-odds.md)). A
  game on now shows its live score, quarter and clock, or "In progress"
  without a fresh score; one that is over but not yet in the guide shows
  the live final, or "Played", and "Played, updating soon" in place of a
  pick. The section names its sources and build time and says when the
  guide is more than 26 hours old. It reads only `rooting.json` and the
  live scores the page already has, so the guide's first paint doesn't
  grow.

## BEAR-019: The full standings in one place

- Priority: should
- Why: a fan checks the standings every week, and needing another site for
  them is what decision 0018 closes ("a fan needing no other site than ours
  to be a fan", Jim, 2026-12-06).
- Accept: the site serves `/standings`, a static page written at build
  time and linked from the guide, with all eight divisions and both
  conferences' playoff seeding from `bear_down_core::standings`, a
  sentence for each tie naming the tiebreaker that decided it, and a
  mark beside every team: clinched No. 1 seed, clinched division, clinched
  playoff spot, in the hunt or eliminated, each only when it is certain
  from results and tiebreakers, and the magic numbers of the teams in
  front (BEAR-024). It names its source and when it was built and
  the next kickoff it should include, never fails the build when the
  games file can't be read (it says so instead), links nothing off the
  site and needs no script, and adds nothing to the guide's first paint
  ([decision 0018](decisions/0018-what-a-fan-needs-beyond-the-guide.md)).
  A final shows on it once the odds have it, without a deploy
  ([how](rooting-json.md#between-deploys)).

## BEAR-020: This week's injury reports in one place

- Priority: should
- Why: who is hurt is the other thing a fan checks every week, and needing
  another site for it is what decision 0018 closes ("a fan needing no
  other site than ours to be a fan", Jim, 2026-12-06).
- Accept: the site serves `/injuries`, a static page written at build
  time from nflverse's `injuries` release, and `/injuries.json`, the small
  file of our own it is written from
  ([injuries-json.md](injuries-json.md)). The page has one closed
  section per game of the current week with both teams' reports (player,
  position, injury, last practice and game status), and the menu links
  to it opened on the chosen team's game, the others closed. Before a week's first report it shows
  the previous week's and says so. It names nflverse and its license,
  when nflverse last updated the file and when the page was built, says
  that pregame inactives aren't in it, and says "Not updated since" when
  the file is more than three days old in season. It never fails the
  build when a file can't be read (it says so instead). Each morning in
  season it shows nflverse's new reports without a deploy
  ([how](injuries-json.md#every-morning)). It keeps no player
  ids or headshot links, links nothing off the site, reads with script off
  and adds only a link to the guide's first paint
  ([decision 0018](decisions/0018-what-a-fan-needs-beyond-the-guide.md)).

## BEAR-021: Team and player stats without another site

- Priority: should
- Why: how the team and its players are doing is part of a fan's week,
  and needing another site for it is what decision 0018 closes ("a fan
  needing no other site than ours to be a fan", Jim, 2026-12-06).
- Accept: the site serves `/stats` (the league's leaders and every team)
  and `/stats/<team>` for every team, static pages written at build time
  from the nflverse `stats_team` and `stats_player` releases, with
  `stats.json` (`bear-down-stats/1`, [docs/stats-json.md](stats-json.md))
  beside them. A team's page shows its season against the league with a
  rank for each stat, its last game beside its opponent's, and its leaders
  in passing, rushing, receiving, tackles, sacks and interceptions. The
  guide links to its team's page. The pages name nflverse and its license,
  when the file was updated and the site built, and say when nflverse is
  two or more days behind a played game; stat corrections reach the next
  build. A missing file never fails the build (every page says so
  instead), no headshot link or fantasy column is kept, the pages link
  nothing off the site and need no script, and the guide's first paint
  doesn't grow
  ([decision 0018](decisions/0018-what-a-fan-needs-beyond-the-guide.md)).

## BEAR-022: One menu on every page

- Priority: must
- Why: Jim, 2026-12-20: "The bear down page is getting really busy and
  confusing. We have 5 different pages linked without a menu and our
  algorithm knowledge just smacked at the bottom of the first page. It's
  hard to find things"
  ([decision 0021](decisions/0021-one-menu-and-a-place-for-everything.md)).
- Accept: every page of the site carries the same menu, with the same
  nine places in the same order and words (Picks, Threats, Schedule,
  Watch, Standings, Matchups, Injuries, Stats, How it works), and marks
  the one being read. Picks, Threats, Schedule, Watch and How it works
  change in place inside the app, each with its own address (`/threats`,
  `/schedule`, `/watch`, `/how-it-works`) that can be shared and
  that the browser's Back button follows; the standings, injuries and
  stats pages, the help page and the money page are static pages that
  carry the same menu and masthead in the app's look (its fonts, colors,
  team colors on a team's stats page, and the fan's light or dark
  choice) and read with script off. The menu keeps the fan's team
  (its Stats and Injuries open on that team). Nothing the menu reaches
  is also linked from the rooting guide, the in-market choice sits on
  the watch plan instead of the masthead, and what the model uses, what
  it can't see and its record are on How it works, not under the games.
  On a phone the menu stays on one line and scrolls inside itself, each
  link at least 44 px tall, and the page never scrolls sideways.

## BEAR-023: A win gets a celebration

- Priority: should
- Why: the guide is for fans, and a fan who just watched their team win
  wants that moment marked and to see where it leaves them, before the
  next week's games. Jim chose it as a should on 2026-12-22.
- Accept: only when the team's most recent game with a final score
  (regular season or playoffs) was a win, the guide's `banner`
  ([rooting-json.md](rooting-json.md)) has a headline with the score in
  the team's words ("Bears win! Chicago 39, Lions 35.", or "Super Bowl
  champions!" for that game) and at most two notes, the first that apply
  in this order: the next playoff round, a goal clinched since just before
  that week ("In the playoffs."), how many of its own wins clinch
  the next goal ("2 wins away from the NFC North."), the division race (champions, alone in first
  or tied for it), a winning streak of three or more, and the record. All
  come from results, never from odds
  ([decision 0024](decisions/0024-rules-first-then-ratings-then-odds.md)). After a loss, a tie or
  before any game there is no banner. It works the same for any team a
  fan picks. The header shows it for three days after the game unless
  the team plays that day, the prerendered page shows the same header
  the app does, and past weeks show none.

## BEAR-024: What is certain comes before any odds

- Priority: must
- Why: Jim, 2026-12-25: "we should have a magic number listed (sometimes
  versus two opponents)" for "anything that can be clinched", and
  "Everything on the site should first do a deterministic check based on
  guaranteed known rules and tie breakers"
  ([decision 0024](decisions/0024-rules-first-then-ratings-then-odds.md)).
- Accept: above any odds, one row says whether the team has clinched a
  playoff spot or its division, with the worst seed it can still finish on,
  can't reach the playoffs, or what it still needs. From its last four
  games a row follows for each better seed it can still finish on, from the
  least to the most, named for how it gets there ("Wild card (5 seed)", "Win
  division (2 seed)", "Win conference (1 seed)"). Each row is one short line
  (Jim, 2026-12-27: "one line then an accordion for ALL the details"): its
  name, the shortest way there ("Win 1 or Vikings lose 1") and its magic
  number, with a link to what that is. A second line says when the first
  leaves other ways out (Jim, the same day: "The summary shouldn't exclude
  stuff"). Every seed some
  finish has is listed, even when two take the same (Jim, 2026-12-26: "If a
  scenario exists for those they should be listed"), and a seed no finish
  has is not. When the line doesn't say it all, one tap opens the rest:
  every way to clinch, each proven (Jim, 2026-12-27: "we really should
  express the full possibility set") and with why it is enough. Ways after
  which strength of victory can still go either way are listed apart, as
  ways that could, with both teams' strength of victory now and the lowest
  and highest it can end on with that way's results in. When a real finish
  has the two exactly level on it, and never because that is likely, the way
  says which finishes do, with both teams' strength of schedule now and who
  wins that when every such finish agrees (Jim, 2026-12-27: "Maybe include
  the scenarios where it could go level and current SoS values when it's
  possible"). The page says that
  ways needing a tie game aren't listed. A row whose number one game takes 3
  off says why there ("Beat Lions" with "Counts for all 3: a win, a Lions
  loss and the tiebreaker"). With more than 12 ways a row keeps the short
  way and, from the last three games, the results that clinch it this week. It comes from results, the games left and the NFL's tiebreakers
  alone, and is never wrong: strength of victory and of schedule are
  worked out exactly while games are left, and what rests on points or a
  search cut short counts as open. A game this
  week that counts toward a magic number says so and has a team to root
  for, the one that helps even where the odds take the other side. Where the
  calculator has settled the game (BEAR-001), its answer goes first, and may be
  the other side or none. The side
  comes from working the numbers out again after a home win, an away win and
  a tie; a tie that does as much is said so. When goals disagree, the side
  is Jim's order in decision 0025, and a note names the other one. A game
  that can only move strength of victory, where that can decide a goal, has a
  side too, after the games that count, and says it is a tiebreaker. Once a playoff spot is clinched, the playoff odds
  are gone.

## BEAR-025: One picked week for every page

- Priority: must
- Why: Jim, 2026-12-28: "a key feature is missing for bear down..future
  week's schedules. We should probably just have a week picked that gets
  used by every page and shows the status of that week including future
  week's. I wanted to know what games mattered next week given the current
  state despite this week not being over."
- Accept: Picks, Schedule, Watch, Standings, Injuries and Stats carry the
  same one-row week bar in the same spot, with every regular-season week of the season: the played ones,
  the one being played, marked "(now)", and those still to come. It says
  how far the picked week has come ("Starts Dec 31", "14 of 16
  played", "Final"). The picked week is in the address of every page
  (`/schedule?week=2026-17`, `/standings/2026-17`), stays when the fan changes page or team, opens from a
  link, and the browser's Back button returns to the one before. A week
  still to come shows its whole schedule and which games matter from the
  results so far, with the games before it that aren't played yet counted
  as open, and says so. What the rules prove of its games (BEAR-024) holds
  over every way those earlier games can end. It has no live scores and
  takes no feedback. Watch keeps its plan for every game left and names the
  team's own game in the picked week. The deployed site serves
  `/ahead/index.json` naming the weeks to come and a guide file for each
  week and team. Standings, Injuries and Stats have a static page for every
  regular-season week, which the bar's arrows link with script off. A
  played week's shows the standings as they stood after it, only that
  week's last injury reports, and that week's games: a team's own beside
  its opponent's with its season up to then, or every game on the league's
  page. For a week still to come, Standings and Stats show the latest and
  say so in one line, and Injuries says the reports aren't out until the
  week's first one is; no page shows one week's data as another's.

## BEAR-026: The people who run Bear Down have a page in the app

- Priority: must
- Why: Jim, 2026-12-14: one app per product, with the admin's features inside
  it ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md),
  [decision 0029](decisions/0029-the-admin-page-is-its-own-bundle.md)).
- Accept: `/admin` shows a **Sign in** button and never signs anyone in by
  itself. An admin sees what is wrong with the live service first, each thing
  with its fix, then People and access, and Flags. Anyone else sees none of it.
  No fan's page links to it, no search engine or sitemap lists it, and the
  fans' pages load no sign-in code and make no call to `account.jimhillr.com`
  or `/v1/flags`. The sign-in is in memory only, so a reload ends it.

## BEAR-027: Who a team can still meet in the playoffs

- Priority: should
- Why: Jim, 2026-12-28: "someone asks if it's possible to play a certain
  team in the playoffs. So for example bears might want to play Seattle. So
  a person picks Seattle on the bears page and it tells them what scenarios
  exist to make that happen. Lets just limit this to 4 weeks until end of
  season for now. Make it a new tab."
- Accept: **Matchups** is in the menu, and the site serves `/matchups`
  (every team) and `/matchups/<team>`, static pages written at build time.
  With four weeks of the regular season left or fewer, a team's page lists
  every other team and says whether the two can still meet, in which
  rounds (the wild card round, the divisional round and the conference
  championship in its own conference; the Super Bowl alone in the other),
  and every pair of seeds found that leads to a game. Each pair says what
  the playoff games before the round have to do, and shows one way the
  regular season ends on those seeds: what both teams do, and the results
  elsewhere that this way needs. It says there are often more ways. A way
  is shown only after the standings rules played it out, "can't" is said
  only with a proof (a team is out, no seeds the two can still end on lead
  there, or every way the games left can go was played), and anything else
  is "not known". No odds, ratings or simulation of likelihood is read
  ([decision 0028](decisions/0028-only-what-can-be-checked.md)), and no
  game left is taken to end in a tie. Before four weeks are left the pages
  say when they open, after the regular season they point to Standings,
  and a missing games file never fails the build. The pages link nothing
  off the site and need no script.

## BEAR-028: Every game links to its play by play

- Priority: should
- Why: Jim, 2026-12-29: "add a link for each game to a live play by play",
  the home team's website if it has one, otherwise NFL.com; "for any game
  involving the team selected, send to the selected teams website even if
  they are away."
- Accept: every game on Picks and Schedule, before, during and after it,
  has a **Play by play** link: to the picked team's site for its own games,
  home or away, and to the home team's for the rest. Where we have not seen
  the address of a club's page this season, and in the playoffs, it goes to
  the game's page on NFL.com. A screen reader hears which game each link is
  for. We only link: no code of ours reads those sites
  ([decision 0015](decisions/0015-live-data-apart-from-the-simulation.md)).

## BEAR-029: The best free way to listen to every game

- Priority: should
- Why: Jim, 2026-12-29: "We should also add a link to the best possible way
  to listen for free. Radio whatnot. Include that into the watch tab somehow
  too so that folks can evaluate if they just want to watch or listen."
- Accept: **Watch** sets listening beside the plan: $0.00 and how many of
  the games left a fan can hear for free, next to what the plan costs and
  shows, following the in-market or out-of-market choice. Under each game a
  line links to the best free way to hear it and says what it works on: in
  market, the team's own station; out of market, Westwood One for a national
  game, or on a Sunday afternoon a team's stream that is open to everyone on
  a computer (the fan's team's first). A game with neither says it has no
  free stream out of market and is not counted, and the page says what NFL+,
  which has every game's radio call, costs, with a dated source. A game
  without a time isn't counted out of market until the league sets one. Only free, legal sources
  are called free, every link goes to the station's or team's own page, and
  none is an affiliate link or tracked. On Picks and Schedule each game
  that isn't over has the same link beside its play by play, with its limit in
  its words ("Listen free on a computer"). The stations are in
  [core/src/listen.rs](../core/src/listen.rs), with the day they were checked
  on the page.

## BEAR-030: A team's biggest threats in one list

- Priority: should
- Why: Jim, 2026-12-29: "A list of biggest threats would actually be a
  cool thing to have in the site for users to provide feedback on as
  well!" and "there are threats to wildcard, threats to division and
  threats to #1 seed. I think we can reconcile this all into one list"
  ([the plan](plans/2026-12-biggest-threats.md)). He saw pictures of the
  list on 2026-12-30 and chose a page of its own.
- Accept: **Threats** is in the menu, second, and the site serves
  `/threats`, a place of the app with the Bears' list prerendered, for
  any team as `?team=`. The list is the team's rivals in its conference,
  the biggest threat first: a row is the rival, its total in points of
  title chance to one decimal (what its wins from here on would cost the
  team, `bear_down_clinch::swing::rows`), a bar in three parts (the
  1 seed, the division, a wild card) drawn to the list's biggest row,
  and the rival's game of the week with the pick Schedule shows for it
  while the game is still to come. A tap on a row opens one sentence
  about it and the three parts to two decimals, with this week's game's
  share. Rows under 0.05 points are counted in one line and not listed,
  and a rival the team itself plays this week says that game is on
  Picks. Above the first number the place says the list is an estimate
  and not a proof, in the words of `swing::BASIS`
  ([decision 0028](decisions/0028-only-what-can-be-checked.md)'s one
  exception, approved with the plan), and below it that a pick is a side
  in a game and the list is why. No side and no clinching answer rests
  on the list, it names no betting line, and it links nothing off the
  site. Under the list, "Disagree? Tell us why" opens the shared feedback
  form, which asks which rival is too high or too low and sends, only on
  Send, the team, the week and the order shown as codes with what the
  fan wrote (topic `threats`, no id). The deploy writes each team's rows
  to `/threats/<team>.json` with six weeks of the regular season left or
  fewer; before that the place says after which week the list opens,
  after the regular season that no rival has a game left, and a games
  file that can't be read never fails the build. The app's list reads
  the same as the prerendered one, fits a phone without scrolling
  sideways, and passes axe.
