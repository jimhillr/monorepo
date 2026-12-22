# Fixtures

- `sunday-in-progress.json`: a made-up Sunday afternoon in our own
  `bear-down-live/1` format, served by the `fixture` seat.
- `balldontlie-games.json`: the same Sunday as BALLDONTLIE's NFL Games
  endpoint would answer it, written by hand from the example reply and
  field list in [its docs](https://nfl.balldontlie.io/) on 2026-12-12 (the
  `status_state` values are the docs' list; the `status` text such as
  "Halftime" is our guess). It is not a recorded reply: the Worker keeps real ones for one game
  day ([issue](../../issues/live-recorded-reply-fixture.md)), which
  replace it.
