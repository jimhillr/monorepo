- Actor: bear_down
- Audit: requirements-reality
- Target: bear_down

# Bear Down: requirements against reality (2026-12-24)

Charter: "Make Bear Down useful to a fan of any team, every week of the
season." Read against the fan's next two weekends first.

## Since last look

Better. All six findings of
[2026-12-05](2026-12-05-bear_down-requirements-reality.md) are fixed: the
team guide eval reads minified JSON, production checks open real guides and
past weeks, the page's swings are checked and signed, NFC North mode and
"every game once" have evals, and the banner is BEAR-023. There are now 23
requirements (12 then), each with at least one eval. What is wrong now is
mostly at the edges of the season: moved games, teams that are out, teams
that are in, and results between deploys.

## Scope

- [requirements.md](../requirements.md) and [evals.toml](../../evals.toml)
  against `main` at `ccbfa5d`, and the live site at `fb55ec3` (deployed
  2026-12-24 08:17 UTC).
- The 32 live guides: records, game lists, pick direction, and each game's
  two outcomes averaged back to the published odds.
- A rebuild from the same `games.csv`: the odds of the three teams compared
  (Bears, Seahawks, Patriots) match the live ones exactly.
- A replay with made-up finals for Christmas, week 16 and week 17, and the
  live pages in Chromium on a phone with the clock moved. Nothing was sent.
- Weeks 16 to 18 against Wikipedia's season and team pages.
- [PR 2122](https://github.com/jimhillr/monorepo/pull/2122) (load evals)
  is open and overlaps none of this.

**No wrong pick was found for this weekend.** Playoff odds add up to 14
teams and Super Bowl odds to 1, every pick points the way its swing does,
and every guide has the week's 16 games once.

## Findings

1. **Four week 17 games show the wrong day or time (BEAR-013, 018).** The
   league moved them on 2026-12-22 and nflverse still has the old slots.
   The Chiefs' and Chargers' plans start Peacock the day after their game.
   Live on Watch now; on Picks and Schedule from Tuesday.
   Fixed in
   [PR 2139](https://github.com/jimhillr/monorepo/pull/2139), so it has no to-do.
2. **Christmas finals have one path to the site.** It is the odds
   Container, which hasn't carried a final yet. The fallback has no window
   until 00:05 UTC on Sunday.
   [christmas-finals-have-one-path](../../issues/christmas-finals-have-one-path.md)
3. **The Cowboys are "In the hunt" on Standings and eliminated on Picks
   (BEAR-019).** They are out on wins and losses alone; the elimination
   check is too cautious.
   Fixed in [PR 2141](https://github.com/jimhillr/monorepo/pull/2141), so it has no to-do.
4. **"The Lions (11-3) are an rival of the Bears" (BEAR-003).** The
   sentence lost its division; 11 of 32 guides show it.
   Fixed in [PR 2141](https://github.com/jimhillr/monorepo/pull/2141), so it has no to-do.
5. **Schedule shows a game that is on or over as still to come
   (BEAR-018)** until the odds catch up.
   Fixed in [PR 2141](https://github.com/jimhillr/monorepo/pull/2141), so it has no to-do.
6. **Week 18 kickoffs are placeholders shown as fact (BEAR-013).**
   Fixed in
   [PR 2139](https://github.com/jimhillr/monorepo/pull/2139), so it has no to-do.
7. **A win banner can outlast its three days (BEAR-023).** It counts from
   the league's latest game, not the team's.
   [win-banner-counts-from-the-teams-own-game](../../issues/win-banner-counts-from-the-teams-own-game.md)
8. **A team's own game isn't always a pick (BEAR-001).** Clinched teams
   keep a playoff tab where nothing matters, and Schedule tells a fan
   whose team is out that its own game doesn't matter.
   [settled-goals-and-teams-that-are-out](../../issues/settled-goals-and-teams-that-are-out.md)
9. **Standings can trail Picks after a final (BEAR-019),** and its live
   eval passes on an old page.
   [standings-follow-the-odds-service](../../issues/standings-follow-the-odds-service.md)
10. **Live estimates, the seeding if scores hold, "What if" and the
    cheaper plans have no requirement.**
    [requirements-for-the-live-estimates](../../issues/requirements-for-the-live-estimates.md)

## Smaller notes

- Texans, Raiders, Jets and Buccaneers are also "In the hunt" on Standings
  and "eliminated" on Picks. Forcing their best case (they win out, their
  rivals lose out) still gave 0 of 20,000 seasons, so Picks looks right.
  Standings counts only wins and losses and says so.
- The Bears' plan gives Lions at Bears a 1 in 20 chance of moving to Sunday
  night. That slot has already been given to Broncos at Patriots.
- `live-stats-are-fresh` checks that the stats were read, not `behind`, so
  it would pass while nflverse trails. `behind` is null today.
- "Doesn't matter" and "Too close to call" can differ between two visits
  for the same small game: the A/B arms draw the line in different places,
  as designed.

## Already tracked

- "100%" for odds just under certain, which the last live-ux audit noted.
- Moving feedback to Bear Down's own service:
  done in [PR 2137](https://github.com/jimhillr/monorepo/pull/2137).
- Measuring the Container's first finals:
  [odds-compute-container-seat](../../issues/odds-compute-container-seat.md).

## Not checked

- Live scores in a real game: none was on, and Turnstile is blocked in the
  audit sandbox.
- The project's own test suite, and eval results from recent runs.
- The simulator's numbers against a second implementation.
- A replay of the playoff rounds (BEAR-011 has tests on the 2020 season).
- The league's own site for the moved games: Wikipedia is the source.
