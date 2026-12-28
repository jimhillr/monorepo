# Fixtures

- `sunday-in-progress.json`: a made-up Sunday afternoon in our own
  `bear-down-live/1` format, served by the `fixture` seat.
- `balldontlie-games.json`: the same Sunday as BALLDONTLIE's NFL Games
  endpoint would answer it, written by hand from the example reply and
  field list in [its docs](https://nfl.balldontlie.io/). The games, scores
  and times are made up, because the source's terms allow no open copy of its data.
  The `status` texts have the shapes of its real replies on Friday
  2026-12-25, one game for each, as `reply_check` in the Worker's `/infoz` (now `/api/problems`)
  listed them with every digit as `#`
  ([how](../README.md#checking-the-adapter-on-real-games)). No real reply
  has shown a postponed or delayed game or overtime yet: "Postponed" is a
  guess at its text, from the docs' list of `status_state` values.
