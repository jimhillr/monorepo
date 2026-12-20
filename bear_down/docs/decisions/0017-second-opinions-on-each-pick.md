# 0017. A pick is firm only when second opinions agree

- Status: Proposed
- Date: 2026-12-13
- Adds to: [0002](0002-optimize-super-bowl-odds.md) (what a pick is) and
  [0013](0013-uncertain-team-strength.md) (how wide team strength is drawn)
- Plan: [2026-12-prediction-model.md](../plans/2026-12-prediction-model.md),
  finding 4 and step 5
- Requirement: [BEAR-017](../requirements.md#bear-017-a-pick-that-rests-on-an-assumption-says-so)

## Context

A pick is shown when its swing is more than two standard errors of the
simulation. That says the answer is clear of the simulation's noise, not
that the model behind it is right. On 232 past games, 7% of clear Super
Bowl picks and 9% of clear playoff picks pointed the other way under the
"hot" simulator the plan tried (finding 4). So the page could say "Root
for the Packers" with confidence it hadn't earned.

## Decision

- Every guide, live and archived, simulates the week again under four **second
  opinions**, each with a fifth of the seasons (20,000 for a nightly
  build) and the same seed (`bear_down_core::robust`):
  - `elo_only`: every game played with Elo win chances, no betting lines.
  - `steadier_teams`: true strength drawn 50 Elo points around the
    ratings, half of decision 0013's 100.
  - `shakier_teams`: drawn 150 points around them.
  - `hot` (added 2026-12-19): decision 0013's hot simulator. Each
    simulated regular-season result moves the two teams' drawn strengths
    for the rest of that season by K = 20 times its surprise (the result
    minus the chance it was played with), the K the ratings themselves
    learn with (`EloParams::hot_k`, `robust::HOT_K`).
- A second opinion **turns a pick around** when its swing points the
  other way by more than its own standard error. Its sign alone isn't
  enough: with a fifth of the seasons a small swing's sign is often
  noise, and on the past weeks below the sign alone would have called 48
  of 314 Super Bowl picks leans, mostly from noise.
- A pick that any second opinion turns around is a **lean**. The page
  says "Probably the Packers" in an outlined pill instead of "Root for the
  Packers", and its first reason names what it depends on ("A lean, not a
  firm pick: the answer changes if teams are further from their ratings
  than we assume"). `rooting.json` records `firm` and `flips_under` for
  each swing ([format](../rooting-json.md)).
- Leans are still picks: they keep their place in the ranking, their
  swing and their reasons. The second opinions inform the label, never
  the number.
- The hot opinion asks something the other three don't. As decision 0013
  says, under it forcing a result also changes the two teams' strength
  for the rest of the season, so its swing mixes what the game changes
  in the standings with what the result tells us about the teams. That
  is why it is a second opinion and never the guide's own number, and
  its lean line says so in a fan's words: "the answer changes if this
  result also says how good the teams really are."

## What it does to past weeks

Four teams' guides (Bears, Chiefs, Packers, Eagles) for weeks 6, 10, 13
and 16 of 2022 to 2025, 100,000 seasons each, the second opinions at
20,000. First measured 2026-12-13 with three opinions:

| Goal | Picks | Leans | `elo_only` | `steadier_teams` | `shakier_teams` |
| --- | --- | --- | --- | --- | --- |
| Super Bowl | 314 | 10 (3.2%) | 2 | 5 | 3 |
| Playoffs | 394 | 4 (1.0%) | 2 | 1 | 1 |

Most leans are small Super Bowl swings, under 0.1 points. The biggest
was 2023 week 16, Saints at Rams, for the Packers: with the betting
line a Saints win helped their playoff odds by 2.0 points, and on Elo
alone a Rams win helped by 0.1 points. On the 2026 week 14 guides, 1 of 232 picks across
all 32 teams is a lean.

Measured again 2026-12-19 on today's model (market ratings of decision
0020 and the bye rest), with `hot` added. A pick can lean under more
than one opinion, so the columns add up to more than the leans:

| Goal | Picks | Leans | `elo_only` | `steadier_teams` | `shakier_teams` | `hot` | Only `hot` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Super Bowl | 323 | 23 (7.1%) | 2 | 5 | 6 | 13 | 10 |
| Playoffs | 396 | 16 (4.0%) | 3 | 0 | 2 | 11 | 11 |

Without `hot` the same weeks have 13 Super Bowl leans (4.0%) and 5
playoff leans (1.3%). The 21 leans only `hot` makes are more than noise
by the rule above: each points the other way by more than its own
standard error, 14 of them by more than 1.5 and 11 by more than 2.5. The
biggest is 2024 week 6, Lions at Cowboys: in the standings a Lions win
helped the Bears' and Packers' Super Bowl chances by about 0.6 points,
but read as news that Detroit is better than rated it cost them 0.35 to
0.5 points, since the Lions are a division rival they still play twice.
That is the kind of pick a fan should hear is a lean. Scratch harness and the full
lists: `/mnt/project-files/bear_down/pick-robustness-2026-12/`
(`harness-hot-main.rs`, `leans-16-weeks-hot.txt`).

## Consequences

- Each week's guides take about 55% longer to simulate with three
  opinions: 30 s to 47 s for all 32 teams on 4 cores. `hot` costs about
  as much as each of the others, a fifth of the guide's own run, so four
  take about 75% longer, roughly 54 s (on the four-team harness above
  the four opinions took 432 s against 423 s for the guides). A full
  nightly rebuild of the archive (about 6 minutes before) grows by about
  the same share, to roughly 10 minutes;
  a game-day rebuild keeps the past weeks (`--archive-keep`) and pays only
  for the live week and the week a final completes.
- A fan sees a few picks a week marked as leans, mostly the smallest:
  about one in 14 Super Bowl picks and one in 25 playoff picks on the
  past weeks, up from one in 25 and one in 80 without `hot`.
- The page and the plain HTML in `index.html` both say "Probably"; older
  guides, with no `flips_under`, show every pick as firm.
- Feedback still records the team picked as the verdict, lean or not.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (32 team guides a night, plus game-day rebuilds) | $0 | GitHub Actions minutes, free for this public repo: about 4 minutes more on a nightly full rebuild with four opinions (1 more for `hot`), under a minute on a game-day rebuild | Done |
| 5x (five guides of this shape) | $0 | The same 75% on each guide's live simulation | A session per sport to pick its second opinions |
| 100x | $0 while builds fit free Actions minutes | Nightly simulation time, as the archive plan notes; second opinions can drop to a tenth of the seasons | None beyond choosing settings |

## Downsides

- **A lean is only as good as the settings.** Four settings near the
  model's own; a factor none of them moves (injuries beyond the line,
  rest, weather) can still flip a pick labeled firm.
- **Tiny swings stay noisy.** Requiring evidence keeps noise from making
  leans, but a real flip on a swing smaller than the second opinion's
  noise goes unseen; those picks are already "small" edges in their
  reasons.
- **One more thing to explain.** The user guide says what "Probably"
  means.
