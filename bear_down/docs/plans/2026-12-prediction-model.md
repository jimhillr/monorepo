# Plan: a prediction model fans can trust

- Status: proposed (2026-12-05), for Jim's review
- Asked for by Jim, 2026-12-05: "we need to also start ensuring our
  predictions and analytics model is good ... The success of our site
  depends on trust and our model needs to be good."
- Covers: [decision 0003](../decisions/0003-own-monte-carlo-simulator.md)
  (the simulator), [decision 0004](../decisions/0004-elo-win-probabilities.md)
  (win chances), [elo-tuning.md](../elo-tuning.md) and
  [BEAR-007](../requirements.md)

## Summary

The machinery is sound: the standings and tiebreakers match every real
bracket since 2002, the paired simulation measures each game's swing
without bias, and the sign of every swing is right since
[#1155](https://github.com/jimhillr/monorepo/pull/1155). The weak spot is
the numbers fed into it, and nothing has checked them at the level fans
see. A backtest over 2005 to 2025 found three things:

1. **The odds we publish are too sure of themselves.** Teams we gave an
   85% chance of the playoffs made it 77% of the time; teams we gave 7%
   made it 16% of the time. The cause is that every simulated season
   treats today's team ratings as exact and fixed for the rest of the
   year. Letting ratings move inside a simulated season fixes most of it.
2. **The betting line is turned into a win chance that is not sure
   enough.** Favorites we call 77% win 82%. One constant is off.
3. **About one clear pick in thirteen flips** when the simulator's
   assumption in point 1 changes. The page calls a pick clear when it
   beats the simulation's noise, which says nothing about whether the
   model behind it is right.

None of this is tracked by a test or shown to fans. The plan below fixes
the three and then shows fans the track record.

## How the model works today

| Step | What it does | Where |
| --- | --- | --- |
| Data | nflverse `games.csv`: schedule, scores and closing point spreads, downloaded each night | [decision 0006](../decisions/0006-nflverse-data.md), `cli/src/main.rs` |
| Ratings | Elo from every game since 2002: K = 20, home field 30, one third back to the mean each season, margin multiplier | `core/src/elo.rs` |
| One game | The betting line as `Φ(spread / 11.5)` (13.45 when this was written) when the game has one (this week and next); otherwise the Elo chance | `spread_win_probability` in `core/src/sim.rs` |
| Season | 100,000 simulated seasons: play each game left with its chance, seed with the NFL tiebreakers, play the bracket with Elo | `simulate` in `core/src/sim.rs` |
| Swing | Each game this week is forced each way in paired seasons that share every other random draw; the swing is the difference in the team's odds | same |
| Verdict | A pick when the swing is over two standard errors of the simulation and over the 0.05-point line | `Tier`, `GameImpact::root_for` |

## What was checked

### Correct as built

- **Standings and tiebreakers.** `seeds_match_every_real_playoff_bracket`
  replays 2002 to 2025 and gets every seed. Steps after strength of
  schedule fall to a coin flip, which is right for a simulation with no
  scores.
- **Paired swings.** Forcing one game and sharing the other draws gives an
  unbiased difference, and the standard error formula for a paired
  difference of 0/1 outcomes is right. A pair that falls out of step (a
  coin flip uses an extra draw) is booked as chance and averages out.
- **Spread sign.** nflverse's `spread_line` is the home team's expected
  margin, and the code reads it that way (SF at NYG 2002: line -4, the
  49ers were favored).
- **Random numbers.** SplitMix64 with a per-run seed mixed from season,
  week and run. Good enough at this scale, and repeatable.
- **Monte Carlo error.** At 100,000 seasons the noise in a team's playoff
  odds is at most 0.16 points. It is not the problem; the inputs are.

### Finding 1: season odds are overconfident

No test scores the numbers fans actually see. `elo::brier_score` scores
single games one week ahead only. So each week of 2005 to 2025 was
rebuilt with `Schedule::as_of` (results before that week, lines for that
week and the next), simulated, and every team's playoff and Super Bowl
odds compared with what happened: 11,584 team-weeks.

Playoff odds, all weeks, today's model:

| We said | Team-weeks | Made the playoffs |
| --- | --- | --- |
| under 5% (average 1.0%) | 3,269 | 2.3% |
| 5 to 10% | 720 | 15.6% |
| 10 to 20% | 1,005 | 21.7% |
| 40 to 50% | 672 | 42.6% |
| 60 to 70% | 619 | 56.2% |
| 70 to 80% | 614 | 66.9% |
| 80 to 90% | 702 | 76.8% |
| 90 to 95% | 387 | 87.3% |

A calibrated model has a slope of 1.0 when outcomes are regressed on its
odds (in log-odds). Ours is 0.74, and worst early in the season:

| Weeks | Brier score | Log loss | Slope |
| --- | --- | --- | --- |
| 1 to 4 | 0.198 | 0.588 | 0.61 |
| 5 to 8 | 0.150 | 0.459 | 0.74 |
| 9 to 12 | 0.120 | 0.370 | 0.77 |
| 13 to 15 | 0.090 | 0.274 | 0.80 |
| 16 to 18 | 0.048 | 0.148 | 0.95 |
| All | 0.1305 | 0.396 | 0.74 |

(Always guessing the base rate scores 0.239.) Super Bowl odds show the
same shape: slope 0.77, and team-weeks we put at 30 to 50% won it 9% of
the time (88 team-weeks from a handful of teams, so treat that as a
warning, not a measurement).

**Why.** Decision 0003 says "Elo ratings are not updated inside a
simulated season". So a team rated 60 points above average is simulated as
exactly that good in all 17 games. In reality ratings are estimates and
teams change. The single-game data shows it directly: ratings frozen
before week *w*, predicting a game *h* weeks later, 2005 to 2025:

| Weeks ahead | Games | Brier score | Slope | Rating gap worth keeping |
| --- | --- | --- | --- | --- |
| 0 | 5,455 | 0.2194 | 0.95 | 94% |
| 2 | 4,785 | 0.2220 | 0.91 | 91% |
| 4 | 4,140 | 0.2256 | 0.86 | 85% |
| 8 | 2,955 | 0.2324 | 0.76 | 76% |
| 12 | 1,740 | 0.2384 | 0.66 | 67% |

Because a team's error is the same in all its games, it doesn't average
out over a season: it widens the spread of final records, which is
exactly what playoff odds depend on.

**A fix that was tried.** Two changes to a scratch copy of the simulator,
scored on the same 11,584 team-weeks (4,000 seasons each):

| Simulator | Playoff Brier | Log loss | Slope | Super Bowl slope |
| --- | --- | --- | --- | --- |
| Today | 0.1305 | 0.396 | 0.74 | 0.77 |
| Ratings random-walk 20 points a week | 0.1295 | 0.391 | 0.77 | 0.85 |
| Ratings start each season 65 points unsure | 0.1289 | 0.388 | 0.82 | 0.89 |
| "Hot": Elo updates after each simulated game, K = 20 | 0.1283 | 0.387 | 0.82 | 0.85 |
| Hot, K = 20, plus 65 points unsure at the start | 0.1278 | 0.384 | 0.90 | 0.95 |
| Hot, K = 35 | 0.1275 | 0.383 | 0.91 | 0.92 |

With hot K = 20 plus 65 points, the 80 to 90% group makes the playoffs
84% of the time (from 77%) and the 5 to 10% group 8.8% (from 15.6%).
These settings were picked on the same seasons they were scored on, so
the real gain will be a little smaller; the build has to tune on one
block of seasons and check on the next, as elo-tuning.md did.

### Finding 2: the betting line is read too cautiously

Closing lines, every game 2005 to 2025 (5,698), with today's
`Φ(spread / 13.45)`:

| We said the favorite wins | Games | Favorite won |
| --- | --- | --- |
| 60 to 65% | 1,136 | 64.3% |
| 65 to 70% | 1,109 | 71.8% |
| 70 to 75% | 492 | 75.3% |
| 75 to 80% | 478 | 82.3% |
| 80 to 85% | 211 | 85.5% |
| 85 to 90% | 168 | 92.9% |

Slope 1.21: not sure enough. 13.45 is about how far final margins spread
around the line, but margins are not bell-shaped (they bunch at 3 and 7),
so that number turns a line into too flat a chance. Dividing by 11 to 12
instead scores better on both halves of the data, which is the check that
it isn't a fluke:

| Divisor | Brier 2005 to 2018 | Brier 2019 to 2025 | Log loss, all |
| --- | --- | --- | --- |
| 13.45 (today) | 0.21060 | 0.21053 | 0.6101 |
| 12 | 0.21006 | 0.20997 | 0.6085 |
| 11 | 0.21006 | 0.20995 | 0.6084 |

The gain per game is small, but these are the games fans look at this
week, and a 77% that should read 82% is visible. Better still, nflverse's
file already carries each game's moneylines (`home_moneyline`,
`away_moneyline`), which are the market's win chance directly once the
bookmaker's margin is taken out. We don't read those columns yet, so that
wasn't scored. (Scored since: it did not beat a divisor of 11.5, see
[elo-tuning.md](../elo-tuning.md#against-betting-lines).)

Blending Elo into the line made every score worse, so "line when there is
one" (BEAR-007) is right.

### Finding 3: Elo is tuned for a job it no longer does

elo-tuning.md tuned K, home field and the regression on games one week
out. Since the line took over this week and next, Elo is only used for
games two or more weeks ahead and for the playoffs. Tuned for that job it
would likely want a smaller rating gap (the table in finding 1) and maybe
other values. Elo also ignores what the market just told us: a team whose
quarterback is out gets the line for two weeks and then snaps back to its
old rating for the rest of the simulated season. Carrying part of the
gap between line and Elo forward would use information we already
download. Neither was scored here.

In the playoffs Elo is slightly worse than the line (Brier 0.2256 against
0.2216 on 243 games), with no credit for a bye week's rest.

### Finding 4: "clear" means clear of noise, not clear of doubt

A pick is shown when its swing is over two standard errors of the
simulation. Running four teams' guides for four past weeks (232 games)
under today's simulator and the hot one:

- Of 73 Super Bowl picks clear under both, 5 pointed the other way (7%).
- Of 141 playoff picks clear under both, 12 pointed the other way (9%).
- Super Bowl swings were about 2.5 times larger under the hot simulator.
  Part of that is real (a win now also says the team is better than we
  thought, as FiveThirtyEight's forecasts counted it) and is a choice to
  make on purpose.

So a fan can be told "root for the Packers, +0.4%" on the strength of an
assumption, with a noise figure that suggests the answer is settled.

### Finding 5: the page asks for trust without showing why

The page says where each win chance comes from (BEAR-007) and how fresh
it is (BEAR-008). It shows "from 100,000 simulated seasons", which reads
as precision. It has no account of the method's limits, no record of how
past predictions turned out, and Past weeks are "rebuilt with today's
model", so nobody, including us, can check what we actually published.

### Smaller points, no action proposed

- Simulated games never tie. About one real game in 300 does. Too rare to
  move a pick.
- The lines in the file are closing lines. The nightly build sees
  whatever line is posted that night, so a mid-week guide is a little
  worse than the backtest says, and next week's early line worse again.
- The seven-team bracket, re-seeding and neutral Super Bowl are right.

## The plan, ranked

Ranked by how much each buys in trust for its effort. Each is an issue
file in [`../../issues/`](../../issues/).

1. **Commit the backtest.** Done 2026-12-05: `bear_down backtest` writes
   [model-scorecard.md](../model-scorecard.md) with the tables in this
   plan, and tests in `core/src/backtest/` fail if the season odds or
   the line get worse. Nothing else here can be judged, or kept from
   sliding back, without it.
2. **Let team strength vary inside a simulated season.** Done 2026-12-05
   ([decision 0013](../decisions/0013-uncertain-team-strength.md)): each
   simulated season draws every team's true strength 100 Elo points
   around its rating. The playoff slope went from 0.73 to 0.91. It was
   chosen over the hot simulator tried above because it scores the same
   and keeps each swing down to the one game.
3. **Read the line properly.** Done 2026-12-05: the divisor is 11.5
   instead of 13.45, picked on 2005 to 2014 and checked on 2015 to 2025
   (slope 1.03, from 1.21). The moneyline was scored too and did not
   beat it, so we don't read those columns
   ([elo-tuning.md](../elo-tuning.md#against-betting-lines)).
4. **Show the track record and the method on the page.** Done
   2026-12-13 (BEAR-016): the live Worker keeps every live build
   as published in Bear Down's own D1 database
   ([decision 0016](../decisions/0016-track-record-in-bear-downs-own-database.md)),
   the site's build scores it into `record.json`, and the page's "How accurate is this?" section
   shows it beside the 2005 to 2025 backtest with a plain account of what
   the model knows and doesn't ([format](../rooting-json.md#the-record)).
   Follow-ups are issue files: the section in the prerendered page
   (`record-in-prerender`, done 2026-12-21: How it works is its own
   prerendered page, `/how-it-works`), the published odds on past weeks
   (`archive-shows-published-odds`, done 2026-12-21: `archive/published.json`
   and "We said then" on a past week) and a check that no build goes
   unrecorded (done 2026-12-21: `health` in `record.json` and the `cd` eval
   `live-record-keeps-up`; the page's game picks split into a betting-line
   table and an Elo table once 30 Elo-only games are scored, done
   2026-12-21).
5. **Only call a pick firm when it survives a second opinion.** Done
   2026-12-13 ([decision 0017](../decisions/0017-second-opinions-on-each-pick.md),
   [BEAR-017](../requirements.md#bear-017-a-pick-that-rests-on-an-assumption-says-so)):
   every guide runs the week again with Elo alone and with team strength
   drawn 50 and 150 points wide, and a pick that turns around under any
   of them shows as "Probably the ..." with what it depends on.
6. **Retune Elo for the job it does now, and let it learn from lines.**
   Retuning done 2026-12-13
   ([elo-tuning.md](../elo-tuning.md#tuned-for-games-two-or-more-weeks-out)):
   ratings regress halfway between seasons and team strength is drawn 90
   points wide. Learning from lines done 2026-12-14
   ([decision 0020](../decisions/0020-ratings-learn-from-the-betting-lines.md)):
   each build moves ratings three quarters of the way toward this week's
   and next week's lines, for the rest of the season. Playoff odds went
   from Brier 0.1268 to 0.1248.
7. **Playoff games.** Done 2026-12-14
   ([elo-tuning.md](../elo-tuning.md#playoff-games)): a team coming off a
   bye gets 20 Elo points in its divisional-round game, which won on both
   halves of the 243 playoff games (Brier 0.2355 to 0.2349 and 0.2171 to
   0.2161). A smaller rating gap did not. Late-season Super Bowl odds
   looked too sure; checked 2026-12-21, that is mostly noise and no extra
   playoff spread won on both halves
   ([elo-tuning.md](../elo-tuning.md#late-season-super-bowl-odds)).

## Open questions for Jim

- **A requirement for accuracy.** There is none today. Proposed, as a
  must numbered BEAR-015 or later (013 and 014 are taken by the
  cheapest-way-to-watch and Past weeks requirements): "The odds are calibrated: over past seasons, events given X%
  happen close to X% of the time, the backtest proves it on every build,
  and the page shows the record." Adding it changes requirements, so it
  is not in this PR.
- **Should a win count as evidence?** Answered no in
  [decision 0013](../decisions/0013-uncertain-team-strength.md): a swing
  is what changes if the game goes the other way, nothing more.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (one product, 32 team guides a night) | $0 | GitHub Actions minutes: hot simulation adds a rating update per simulated game, an estimated 10 to 20% on the nightly build; the backtest at 4,000 seasons takes about 1 minute per setting on 4 cores, run in CI only when `core` changes | Steps 1 to 5: about 6 to 8 sessions. Steps 6 and 7: 2 to 3 |
| 5x (five sports guides of this shape) | $0 | The same per guide; each needs its own backtest fixture of about 400 KB in the repo | The backtest command is reused; a session or two per sport to tune |
| 100x | $0 while builds fit free Actions minutes for a public repo; past that, backtests move to a weekly run instead of every `core` change | Nightly simulation minutes, as today's archive plan already notes | A standing model actor, about 1 session a week |

## Downsides

- **Tuning to the past.** Every number here was fitted on 21 seasons, and
  the playoff results within a season move together, so the real sample
  is smaller than 11,584. Tune on one block, check on the next, and keep
  settings round.
- **Hot simulation makes swings harder to explain.** Today a pair of
  seasons differs in one game only. With ratings that react, the forced
  result also shifts later games, so some pairs will be booked under a
  new "form" channel. The channel shares must still add up (BEAR-004).
- **Published odds will move** when step 2 lands: long shots up, near
  locks down. Past weeks are rebuilt, so they will move too; the page
  should say so once.
- **A track record can look bad.** A calibrated 70% still misses three
  times in ten. The page has to explain that before it shows a miss.

## How the numbers were made

A scratch Rust harness against `core/fixtures/seasons.csv` (every 2002 to
2025 game), with 2002 to 2004 as warm-up: per-game scores from
`Ratings` and `spread_win_probability`; season scores from
`Schedule::as_of` and `simulate` at 3,000 to 4,000 seasons per week; and
the variants from a patched copy of `sim.rs`. The "today" rows are now reproduced by `bear_down backtest` in
[model-scorecard.md](../model-scorecard.md); the trial fixes and the pick
comparison are not in the repo, so treat their third decimal as soft.
