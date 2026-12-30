# sparkhill_tracing

Blue Eel's letters and tracing checks, with no user interface in them, so
the web app ([`../blue_eel`](../blue_eel/README.md)) and the Bevy experiment
([issue](../issues/bevy-practice-screen-experiment.md)) judge a tracing
the same way. It is phase 10, step 1, of the
[tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md).

Why it's named: it holds what Blue Eel knows about tracing a letter, and
nothing about how a page looks.

## What's in it

- `letters/` (v0, traced): the 52 letters as cubic Bézier curves, one SVG file per
  letter (`lower-a.svg` to `upper-z.svg`), one `<path>` per stroke in
  writing order, running the way the stroke is drawn, in line units (cap
  line y = 0, base line y = 100, leftmost ink x = 0) with only `M` and `C`
  commands. The [contact sheet](../docs/letters.svg) shows all 52 on their
  guide lines with each stroke's start, number and direction. To correct a
  letter, edit its file: the tests in `src/letters/tests.rs` hold the
  format, and `UPDATE_LETTER_SHEET=1 cargo test letter_sheet` redraws the
  contact sheets. The rigid set is made from these files, so regenerate it
  too, and give each set that changed a new lettering version (below). The
  web app builds its letters fonts from the same files
  (`../blue_eel/src/font.rs`): after a change, rebuild them with
  `UPDATE_LETTERS_FONT=1 cargo test letters_font` in `../blue_eel`.
- `rigid-letters/` (v1, rigid): the same 52 letters made rigid (Jim, 2026-12-06; called
  `ideal` until 2026-12-08, when the domain expert found it too rigid): each
  stroke keeps its start, end and direction, straight parts become exact
  lines, round parts arcs of perfect circles (ovals for the round
  capitals O, C and Q, which a circle would squash) and other curves
  smooth ones. Generated from `letters/` and the hand list
  [`rigid-letters/shapes.txt`](rigid-letters/shapes.txt), which says
  which part of each stroke is which, so a regenerated set never drifts:
  `UPDATE_RIGID_LETTERS=1 cargo test rigid_letters`. Its
  [contact sheet](../docs/letters-rigid.svg) is beside the traced one.
- `ideal-letters/` (v2, ideal): the same 52 letters drawn like a plain computer
  font's (Jim, 2026-12-08, from the domain expert's first feedback):
  each stroke starts, ends and runs as the traced one does, but is drawn
  on the guide lines from lines and squarish ovals, the same bowl wherever
  letters share one, and strokes that go back over themselves (d's stem)
  lie on one line. Drawn from the hand list
  [`ideal-letters/design.txt`](ideal-letters/design.txt), not from the
  traced ink: `UPDATE_IDEAL_LETTERS=1 cargo test ideal_letters`. Tests hold
  each stroke's start and end within 17 units of the traced letter's
  (aligned to the lines) and every loop turning the same way. Its
  [contact sheet](../docs/letters-ideal.svg).
- The `letters` mode (`v0`, `v1` or `v2`, `src/letters/set.rs`)
  picks the set the demonstration, the `curves` check and the font use.
- Aligned letters (`src/letters/aligned.rs`, Jim 2026-12-08, from the
  domain expert): the `aligned` mode stretches each letter of either set
  up and down onto the guide lines (small letters' tops on the mean line,
  tall letters and capitals to the cap line, tails to the beard line),
  keeping every stroke's order and direction. Each letter's map of
  heights is found from its shape, so there is no hand list; its
  [contact sheet](../docs/letters-aligned.svg) is the traced set aligned.
  The demonstration and the `curves` check use it; the letters font
  doesn't yet.
- Lettering versions (Jim, 2026-12-08: "a version so we can just keep
  iteration forever"): each set of letters is a numbered version with a
  name, `v0` (traced, `letters/`), `v1` (rigid, `rigid-letters/`) and `v2`
  (ideal, `ideal-letters/`), listed in `src/letters/set.rs`. The `letters`
  mode's picker shows them as "v0 (traced)", "v1 (rigid)" and the newest
  as "v2 (latest)". A version experts have seen never changes: its
  folder's `lettering.json` records the hash of its files and a test fails
  when they differ. The app shows the version, such as `v2 (ideal)`,
  wherever an expert gives feedback: Settings, the compare strip, saved
  tracings, the contact sheets and the fonts.

- `src/letters/`: reads the files; `layout.rs` lays out a letter or word
  for the demonstration (15 units between letters, points evenly spaced).
- `src/patterns.json` and `src/patterns.rs`: the live app's hand-recorded
  patterns, which today's `points` check reads. `build.rs` packs them for
  the app, which made its download about 20 KB smaller.
- `src/tracing_check/`: the `points` and `curves` checks behind one
  `TracingCheck` trait, their reasons and measures, the hint a miss shows
  (`hints.rs`), and `judge`, which applies the `tracing-check` mode
  (`src/check_mode.rs`).
- `src/labelled.rs` and `tracings/`: the experts' labelled tracings
  ([README](tracings/README.md)).
- `src/agreement.rs`: whether each check passes a labelled tracing, which
  the API Worker keeps for each upload with `CHECKS`, the version of the
  checks. Its test says when to raise that.
- `src/modes.rs`: every mode Blue Eel declares (`DECLARED`), and
  `src/setup_link.rs`: the learner setup links the management app writes
  and Blue Eel reads
  ([decision 0004](../docs/decisions/0004-learner-setup-links.md)).
- `src/tracing_scorecard/` (tests only): scores each check (the `curves`
  check once per letter set, on copies of that set's own letters) on
  made-up tracings and the labelled ones, and fails when
  [`../docs/tracing-scorecard.md`](../docs/tracing-scorecard.md) is out of
  date. Rewrite it with
  `UPDATE_TRACING_SCORECARD=1 cargo test tracing_scorecard`.
## Adding a lettering version

To try new shapes, add the next version rather than editing one:

1. Make its folder, such as `v3-letters/`, with the 52 letter files (by
   hand, or with a generator under `src/letters/` as `rigid/` and
   `ideal/` are), and a `lettering.json` with `"version": "v3"`, its
   name, the date, what changed in words an expert reads, and
   `"files": ""`.
2. Add a variant to `LetterSet`, its name in `LetterSet::name`, a choice
   `("v3", ...)` to `LETTER_SET`, its `lettering.json` to `LETTERINGS`
   (`src/letters/set.rs`), its folder in `folder` (`src/letters/mod.rs`)
   and `letter_files!("v3-letters")` in `src/letters/files.rs`. The
   compiler points at every match that needs it.
3. Run `UPDATE_LETTERING=1 cargo test lettering`, then add its contact
   sheet (`src/letters/sheet.rs`) and scorecard columns, as drawn and
   aligned (`src/tracing_scorecard/mod.rs`), and rewrite them
   (`UPDATE_LETTER_SHEET=1`, `UPDATE_TRACING_SCORECARD=1`).
4. In `../blue_eel`, give it two font families, as drawn and aligned
   (`letters_font_family` in `src/modes.rs`), two font files
   (`src/font.rs`) and two `@font-face` rules (`public/assets/app.css`), and run `UPDATE_LETTERS_FONT=1 cargo test
   letters_font`.

The new version becomes "latest" in the picker; learners stay on `v0`
until an expert picks another for them.

## Building and testing

`cargo test` here, or `mise run ci` (see [CONTRIBUTING.md](CONTRIBUTING.md)).
A change here also runs the web app's checks.
