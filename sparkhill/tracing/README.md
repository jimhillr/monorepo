# sparkhill_tracing

Blue Eel's letters and tracing checks, with no user interface in them, so
the web app ([`../blue_eel`](../blue_eel/README.md)) and the Bevy experiment
([issue](../issues/bevy-practice-screen-experiment.md)) judge a tracing
the same way. It is phase 10, step 1, of the
[tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md).

Why it's named: it holds what Blue Eel knows about tracing a letter, and
nothing about how a page looks.

## What's in it

- `letters/`: the 52 letters as cubic Bézier curves, one SVG file per
  letter (`lower-a.svg` to `upper-z.svg`), one `<path>` per stroke in
  writing order, running the way the stroke is drawn, in line units (cap
  line y = 0, base line y = 100, leftmost ink x = 0) with only `M` and `C`
  commands. The [contact sheet](../docs/letters.svg) shows all 52 on their
  guide lines with each stroke's start, number and direction. To correct a
  letter, edit its file: the tests in `src/letters/tests.rs` hold the
  format, and `UPDATE_LETTER_SHEET=1 cargo test letter_sheet` redraws the
  contact sheet. The web app builds its letters font from the same files
  (`../blue_eel/src/font.rs`): after a change, rebuild it with
  `UPDATE_LETTERS_FONT=1 cargo test letters_font` in `../blue_eel`.
- `src/letters/`: reads the files; `layout.rs` lays out a letter or word
  for the demonstration (15 units between letters, points evenly spaced).
- `src/patterns.json` and `src/patterns.rs`: the live app's hand-recorded
  patterns, which today's `points` check reads.
- `src/tracing_check/`: the `points` and `curves` checks behind one
  `TracingCheck` trait, their reasons and measures, the hint a miss shows
  (`hints.rs`), and `judge`, which applies the `tracing-check` mode
  (`src/check_mode.rs`).
- `src/labelled.rs` and `tracings/`: the experts' labelled tracings
  ([README](tracings/README.md)).
- `src/tracing_scorecard/` (tests only): scores each check on made-up
  tracings and the labelled ones, and fails when
  [`../docs/tracing-scorecard.md`](../docs/tracing-scorecard.md) is out of
  date. Rewrite it with
  `UPDATE_TRACING_SCORECARD=1 cargo test tracing_scorecard`.

## Building and testing

`cargo test` here, or `mise run ci` (see [CONTRIBUTING.md](CONTRIBUTING.md)).
A change here also runs the web app's checks.
