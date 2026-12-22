# Fast guide refresh

- Date: 2026-12-22

## What happened

The to-do `fast-guide-refresh` (added 2026-12-06, epic "Real time / Phase
3: Fast guide") asked for a final score in every team's guide within about
5 minutes, from the [real-time plan](../plans/2026-12-real-time.md). On
2026-12-06 one team's guide took 82 seconds on one core and the whole Bear
Down job about 20 minutes. It was done in four steps, and this retro keeps
the to-do's measurements now that its file is gone.

1. **One simulation for all 32 teams** (2026-12-13). The seasons are
   simulated once (`bear_down_core::simulate_each`) and each week's games
   run in parallel, with every guide byte-identical to the old per-team
   runs: on 4 cores the 32 guides went from 6 min 25 s to 20 s. The
   any-team archive then made the whole data build about 6 minutes.
2. **Reuse the release** (2026-12-13). Every deploy from `main` that passes
   its cd evals saves the bundled site (`web/dist`) in the Actions cache,
   and a game-day run restores the latest one when no commit since it
   affects `bear_down` (the release cache in
   [mise-projects.yml](../../../.github/workflows/mise-projects.yml),
   `RELEASE_CACHE` in [cloudflare/mise.toml](../../cloudflare/mise.toml)),
   skips CI and the app bundle, and simulates only the guides and a past
   week a final just completed (`--archive-keep`): 20 s of data on 4 cores,
   40 s when a week completes, still a deploy of the same `main` commit.
3. **Measure the whole path** (2026-12-13, an NFL Sunday). The job was not
   what kept a final off the guide; the start was. GitHub created 1 of the
   10 game-day runs the schedule asked for that day, 8 hours late at 13:26
   UTC, and none in the afternoon games' window; this repository's other
   schedules ran 12 to 16 hours late too. So the check runs every 10
   minutes in game windows, and the odds Container
   ([plan](../plans/2026-12-odds-compute-on-final.md)) starts the
   computation from the live Worker on each final. That day's full deploy
   ([run](https://github.com/jimhillr/monorepo/actions/runs/49176583426)):
   setup and caches 15 s, compiling the CLI in release 53 s, the guides
   21 s, the upload 7 s, cd evals 68 s (21 s of it downloading Playwright's
   browser), so a reused run was about 3 minutes. The whole archive is 14
   minutes on 4 cores (second opinions added about half), which a reused
   run skips except for a week that just completed (about 4 minutes).
   **Step 3b** (2026-12-22): the release keeps the CLI binary in the
   release cache (`web/dist/cli`, never deployed), so a reused run skips
   its compile (about 1 minute), and `bear_down/cloudflare` restores
   `bear_down/web`'s Playwright cache for the smoke tests (about 20 s).
4. **Provisional finals from our own feed** (2026-12-22). A final both
   live sources agree on (`confirmed`) and nflverse's `games.csv` still
   lacks goes from the `Scoreboard` to the `Oddsmaker` with its score; the
   Container simulates with it and answers a provisional computation (the
   game in each guide's `provisional` list, a key nflverse's own file never
   makes). The `Oddsmaker` writes those rows as `provisional` and names them
   in `bear_down_odds_provisional`, never as current, and
   `GET /v1/site/odds/<team>.json`, the page's route, serves them until a
   newer current key arrives. They are never on `/v1/odds/`, which is to be
   `monetized`, because the score came from BALLDONTLIE
   ([decision 0019](../decisions/0019-odds-computed-on-events-served-by-the-api.md)
   point 5). The page says under the guide that it counts a final the
   official results don't have yet. See [live/README.md](../../live/README.md).

## What went well

- Measuring a real Sunday (step 3) found the real gap, the start, before
  more work went into a job that was already fast.
- Steps 1 and 2 kept every guide byte-identical, so the record and the
  archive needed no migration.
- Step 4 reused what was there: the cross-check, the `Oddsmaker`'s retry
  and the append-only odds table already had a `provisional` column.

## What to change

- **Step 4 fires only once a second live source exists.** Production has
  no `SECOND_SOURCE` (ESPN and NFL.com are out by their own terms, decision
  0015), so no final is `confirmed` and the page always gets the current
  guide. A second seat is Jim's call (a paid seat, decision 0015); naming
  it in `SECOND_SOURCE` turns step 4 on with no code change.
- How long nflverse takes to publish a final is still unmeasured. The odds
  Container's to-do
  ([odds-compute-container-seat](../../issues/odds-compute-container-seat.md))
  measures it on the first Sunday with the Container on; that number says
  how much a second source would buy.

## Actions

- [x] One simulation for all 32 teams (step 1)
- [x] Reuse the release on game days (step 2)
- [x] Measure the whole path and check every 10 minutes in game windows
  (step 3, 3b)
- [x] Provisional finals from our own feed, site-only (step 4)
