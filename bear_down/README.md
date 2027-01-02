# bear_down

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/bear_down.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

A small static website that tells a Chicago Bears fan which NFL games to root
for each week to give the Bears the best chance of winning the Super Bowl.
A fan of any other team can pick theirs and get the same guide for it
([decision 0011](docs/decisions/0011-any-team.md)).

Every game on the week's slate is ranked by how much its result moves the
Bears' Super Bowl odds, with the team to root for and the size of the swing
(for example "+1.8% Super Bowl odds").

There is no backend. A Rust simulator runs at build time, the site is
redeployed on each change to Bear Down and weekly on Sunday morning, and
checked every 10 minutes while games finish on game days ([real-time plan](docs/plans/2026-12-real-time.md)), and
Cloudflare serves the result as static files.

The name comes from "Bear Down, Chicago Bears", the team's fight song.

How to use the site is in the [user guide](docs/user/README.md).

## Status

Early development. `core` parses the nflverse schedule and results
(`bear_down_core::Schedule`) and builds Elo ratings and single-game win
probabilities from them (`bear_down_core::Ratings`), with parameters
tuned against past seasons ([docs/elo-tuning.md](docs/elo-tuning.md)).
`bear_down stale --live <rooting.json>` says whether a guide is out of date
(its inputs key, a hash of the schedule, the model and the simulator's
source, differs from the key they make now; decision 0019), which the
game-day workflow asks before each rebuild. `bear_down backtest` scores the whole model against 2005 to 2025 and writes
[docs/model-scorecard.md](docs/model-scorecard.md). It also computes
standings, division winners and playoff seeds with the NFL tiebreakers from
decision 0005 (`bear_down_core::Standings`), checked against every real
playoff field since 2002. `bear_down_core::simulate` plays out the rest of
the season and the playoffs (100,000 times for a weekly build, about half a
second in a release build) and gives every team's playoff and Super Bowl
odds, plus each of this week's games' swing on the Bears' playoff and Super
Bowl odds. The `bear_down` CLI downloads
the nflverse schedule, runs the simulation and writes `rooting.json`
([format](docs/rooting-json.md)), and with `--teams-dir` every other
team's guide as `teams/<team>.json` for the page's team picker, all 32 from
one simulation (`bear_down_core::simulate_each`: the seasons are shared and
only what is read from them differs by team).
In a playoff week it measures that round's games instead, on the team's
Super Bowl odds.
`bear_down --week <n> [--season <year>]` rebuilds a past week's guide from
the results before it, and `--archive <dir>` rebuilds every past week of the
season into `<dir>` with its `index.json`, for the
[archive](docs/plans/2026-11-archive.md); with `--teams-dir` it also writes
every other team's past weeks into `<dir>/teams/<team>/`, from the same
simulation of each week, and `--archive-keep` keeps the weeks already in
`<dir>` and rebuilds only the missing ones. What was certain before each past
week is worked out again every time, kept weeks included. The deploy builds it into the
bundled site's `archive/` (`web/dist/public/archive/`).
`bear_down matchups --site <dir>` writes the Matchups pages: who each team
can still meet in the playoffs, in which round and on which seeds, from
results and tiebreakers alone (BEAR-027). Once the seeds are set the pages
follow the playoff bracket instead, after each game.
`bear_down ahead --dir <dir>` writes the same for every week still to come,
from the results so far (BEAR-025); the deploy builds it into `ahead/`.
`bear_down threats --site <dir>` writes each team's biggest threats to
`<dir>/threats/<team>.json` (BEAR-030), with six weeks of the regular
season left or fewer; `--team CHI` prints one team's rows.
The decisions are recorded in [docs/decisions](docs/decisions/README.md) and
the remaining work to build v1 is listed in [issues/](issues/).

## Layout

| Crate | Package | Does |
| --- | --- | --- |
| `core/` | `bear_down_core` | Data parsing, Elo, standings, simulation and rooting analysis. No I/O. |
| `clinch/` | `bear_down_clinch` | What is guaranteed: clinching answers and magic numbers, each with a certificate a small checker verifies ([README](clinch/README.md)). Depends only on `core/`. |
| `clinch_truth/` | `bear_down_clinch_truth` | Holds what `clinch/` publishes against every way a last week can go ([README](clinch_truth/README.md)). Never ships. |
| `whole_sum/` | `bear_down_whole_sum` | A trial: a team's seed chances over a whole season, summed in parts many workers can share ([the plan](docs/plans/2026-12-whole-season-in-parts.md)). Never ships. |
| `cli/` | `bear_down_cli` (binary `bear_down`) | Downloads the data, runs the simulation, writes `rooting.json`. |
| `admin/` | `bear_down_admin` | The admin's page, `/admin`: a bundle of its own, so fans load no sign-in code ([README](admin/README.md)). |
| `web/` | `bear_down_web` | The Dioxus page that renders `rooting.json`. Its `design/` folder holds the "Chicago Bears" theme for the [design system](../design_system/README.md): `theme.toml` is the source, `theme.css` is generated from it and linked as a file. |

## Theme

The web page uses the shared design system. Its own "Chicago Bears" theme in
[web/design/theme.toml](web/design/theme.toml) extends the standard stadium theme
with Bears navy and orange, in light, dark and accessible mode, and the
page's appearance picker also offers the six standard themes. After
changing `theme.toml`, run `mise run render` in `design_system` to
regenerate `theme.css`; `design_system`'s CI fails until you do, and also
fails if any color pair misses its WCAG contrast minimum.
