# Plan: a tracing check that knows the letter's shape, order and direction

- Status: proposed (2026-12-05), for Jim's review
- Asked for by Jim, 2026-12-05: "I think we can do a lot better at ensure
  the shape is exactly right and then measuring that a learner drew it
  correctly. For example a learner can draw it off center and it should
  still pass, so a translation before compare. Also our comparison is
  really hanky by doing point to point compares. I think can likely
  convert the whole process to bezier curves (or similar) which also
  simplifies how we store the letter shapes. From there we can use similar
  algorithms to collision detection in video games to determine if the
  learner is doing it right. ... we should be able to toggle the
  comparison mode via a feature flag in the app so our domain experts can
  test the difference." And, the same day: "We should also roadmap and
  experiment where we build blue eel in bevy and load it behind a feature
  flag to gather feedback for our domain expert."
- Covers: [SPRK-002, SPRK-003 and SPRK-006](../requirements.md),
  `tracing/src/tracing_check/`, `tracing/src/patterns.json`,
  `blue_eel/src/canvas_js.rs` and
  [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  (modes)

## Summary

Blue Eel teaches how a letter is *formed*: which stroke comes first and
which way each one runs. Today's check mostly judges where the ink ended
up. A prototype of today's check, run over all 52 letters, found:

1. **Stroke order is not checked.** All 24 letters with more than one
   stroke pass with their strokes drawn in the reverse order.
2. **Direction is not checked on closed letters.** o and O pass drawn the
   wrong way round, since a loop starts and ends in the same place.
3. **Scrubbing passes.** Drawing each stroke there, back and there again
   passes for all 52 letters.
4. **A right letter drawn a little low fails.** Moved down by a tenth of
   the line height (20 px on a 200 px line), 49 of 52 fail. This is Jim's
   off-centre example. Sideways moves already pass, but only until a
   stray tap or a wide gap between a word's letters, which fail every
   time.
5. **A right letter drawn a little small or large fails.** At 80% or 120%
   size, 45 of 52 fail.
6. **A wobbly hand fails.** With a slow wobble of 5 units (a twentieth of
   the line height), 31 of 52 fail.
7. **The learner is told only "Try again!"**, never what to change.

The plan: store each letter as a few curves in a file a domain expert can
open and correct; judge a tracing as five separate things (strokes and
their order, direction, shape, size, place on the lines) after lining it
up with the letter; put the new check behind a mode with the choices
`points`, `curves` and `compare`, so domain experts can try both on the
same tracing; and score both checks against a set of labelled tracings
before the default changes. In the prototype the new check passes every
case above that should pass and fails every case that should fail, with
no letter passing as another, and takes under 2 ms where today's takes
about 60.

Last, as an experiment, the practice screen is built a second time in
Bevy (the game engine `controlled_chaos` uses) and loaded only for people
whose mode asks for it, so the experts can say whether it feels better
(design section 6).

Everything stays on the device. No tracing, name or mode choice is sent
anywhere (SPRK-006).

## How tracing works today

| Step | What it does | Where |
| --- | --- | --- |
| Letter shapes | 52 hand-recorded letters from the live app: 7,577 points, 174 KB of JSON, each point in the recorder's canvas pixels with that canvas's guide lines | `tracing/src/patterns.json` |
| Demonstration | Scales a letter to the canvas's guide lines, centres it, and draws it one recorded point at a time | `canvas_js.rs` (JavaScript) |
| Recording | Every mouse or touch move is stored as a point, with `start` and `end` marking each stroke | `canvas_js.rs` |
| Same space | Both paths are scaled so cap line to base line is 100 units, and moved so the leftmost ink is at x = 0. The layout of a word is done twice, once in JavaScript for drawing and once in Rust for checking | `normalize`, `combine` in `tracing_check/geometry.rs`; `normalizePattern`, `combinePatterns` in `canvas_js.rs` |
| Size and height | Width and height within 25% of the letter's size; vertical centre within 20 units | `traced_well` |
| Stroke ends | Every stroke start must be within 15% of *some* pattern start, and every end near *some* pattern end, both ways | `stroke_ends`, `near` |
| Shape | Both paths become points 4 units apart. At most 10% of the learner's points may be more than 8 units from every pattern point, and the same the other way | `resample`, `off_share` |

What this gets right: it is simple, tested, and no letter passes as
another (the `no_letter_passes_as_another` test, confirmed by the
prototype).

## What was checked

The numbers come from a prototype that ports `traced_well` line for line
and feeds it changed copies of the letters' own patterns (see
[How the numbers were made](#how-the-numbers-were-made)). A unit is a
hundredth of the distance from the cap line to the base line. "Proposed"
is the prototype of the design below.

| A learner draws the letter... | Should it pass? | Today passes | Proposed passes |
| --- | --- | --- | --- |
| exactly | yes | 52 of 52 | 52 of 52 |
| 60 units to the right | yes | 52 | 52 |
| 10 units low | yes | 3 | 52 |
| 15 units low | experts decide | 0 | 52 |
| 25 units low (a quarter of the line height) | no | 0 | 0 |
| at 80% size | yes | 7 | 52 |
| at 120% size | yes | 7 | 52 |
| at 70% or 135% size | no | 0 | 0 |
| with a stray tap beside it | yes | 0 | 51 |
| with a slow 3-unit wobble | yes | 49 | 52 |
| with a slow 5-unit wobble | yes | 21 | 51 |
| with a slow 8-unit wobble | experts decide | 2 | 44 |
| with every stroke backwards | no | 2 (o, O) | 0 |
| with its strokes in reverse order (24 letters) | no | 24 of 24 | 0 |
| scrubbing each stroke there, back and there again | no | 52 | 0 |
| lifting the pen half way through a stroke | experts decide | 0 | 0 |
| as another letter (2,652 pairs) | no | 0 | 0 |
| as a word with letters 10 units further apart | yes | 0 of 3 words | 3 of 3 |

Why today's check behaves this way:

- **It compares sets of points, not paths.** "Is each of my points near
  any of yours" has no notion of first and last, so order, direction and
  going over the same line twice can't be seen. Stroke ends are compared
  as a set too, so swapping two strokes changes nothing.
- **Position is fixed before comparing, not found.** Height comes straight
  from the guide lines with no slack beyond the 8-unit shape tolerance,
  and sideways position comes from the single leftmost point, so one
  stray dot moves the whole letter. In a word every letter is expected at
  the pattern's spacing.
- **Size is not allowed for.** A letter 20% small has the right shape but
  its ink is nowhere near the pattern's.
- **One tolerance does every job.** The 8 units that forgive a wobble are
  the same 8 units that must tell h from n, so it can't be loosened.
- **Its cost grew with the square of the ink**: about 60 ms for "have"
  with a dense recording in the prototype, against 1.5 ms for the
  proposed check. Since 2026-12-08 its shape check looks only in nearby
  grid cells, so a dense "wings" takes about 5 ms (release, native).

The stored shapes have their own problems. They are one person's
recordings, so each carries that hand's wobble, and the spacing of their
points follows how fast the pen moved: m, G, M, N, Q and R have gaps of
12 to 18 units between points. Nobody can correct a letter without
re-recording it, and a correction is a diff of hundreds of numbers.

## Design

### 1. Letters as curves

Each letter becomes one small SVG file,
`tracing/letters/lower-a.svg`, `upper-a.svg` and so on:

- One `<path>` per stroke, in the order the strokes are written. The
  direction of the path is the direction of the stroke.
- Only "move to" and cubic Bézier commands, in line units: cap line at
  y = 0, base line at y = 100, leftmost ink at x = 0. The guide lines are
  the same for every letter, so the file stores no boundary.
- The file opens in any browser and in any drawing tool, so a domain
  expert can look at a letter, or move a control point, without an
  engineer. A change to one letter is a one-line diff that shows up as a
  picture in review.

A test holds the format: every file parses, uses only those commands,
has at least one stroke, and stays inside the guide lines' range.

The first set is fitted from today's patterns by a one-off Rust command
(least-squares cubic fitting, splitting at corners), so nothing changes
for learners on day one. In the prototype the 7,577 points become 312
curve segments, six a letter on average, and 174 KB becomes about 10 KB.
A fit that held every original point within 1 unit away from corners
drifted up to 2.9 units at sharp corners, which is why the real fitter
must split there. After the fit, the experts review a contact sheet of
all 52 letters and correct the shapes, which is the "exactly right" step.

The demonstration is then drawn from the same curves at an even pen
speed, and the word layout lives once, in Rust. Curve maths (length,
nearest point, even sampling) either comes from the
[kurbo](https://docs.rs/kurbo) crate (pure Rust, from the Linebender
project) or from about 200 lines of our own. Phase 3 picks by measuring
what each adds to the app's download.

### 2. Five judgements instead of one

The `curves` check works on paths, in this order:

1. **Clean up.** Drop a stray tap (a tiny extra stroke) and resample each
   stroke to evenly spaced points along its length, so a fast pen and a
   slow pen give the same path.
2. **Strokes.** The learner's strokes are paired with the letter's in the
   order drawn. The wrong number of strokes is a miss with its own
   reason.
3. **Line up.** Find the move and the one scale that best lay the
   tracing over the letter: each letter of a word is moved on its own
   (by the centre of its ink), and the whole tracing shares one scale.
   The move and the scale are *measured and kept*, not thrown away.
   The dot of an i or j is left out of both, and in step 4 only the
   leash holds it (2026-12-23): it is so far from the rest that a tap in
   place of a small mark changed the letter's size by a third.
4. **Shape, order and direction**, per stroke, with two path distances
   that both walk the two paths from start to end together:
   - the **Fréchet distance**, the shortest leash that lets a person on
     one path and a dog on the other both walk start to end without
     going back. A backwards stroke, a swapped stroke or a scrub needs a
     leash as long as the stroke, so it fails.
   - the **average distance under dynamic time warping**, which forgives
     one bad wobble that the leash alone would punish.
5. **Size and place.** The scale from step 3 must be within a band, and
   the up-and-down move within a tolerance. Sideways moves are free.

Size and place can't simply be ignored. With both switched off, shape
alone can't tell 12 pairs apart: c and C, o and O, s and S, u and U, v
and V, z and Z, and a from q. Height on the guide lines is what makes a
"c" a "c". So a letter drawn off-centre passes sideways without limit,
and up or down within a tolerance the experts set.

Each judgement has its own tolerance and its own reason, so the result
is not one yes or no but, for example, "right shape, second stroke
drawn backwards". That lets a later phase say "Start at the green dot"
instead of "Try again!", once the experts choose the words.

### 3. Where the video game ideas fit

| Idea | What it gives | Use |
| --- | --- | --- |
| Swept capsule (a circle swept along the curve), the "corridor" | Whether a point is within r of the stroke, and how far along the stroke it is | The same test as the Fréchet leash, done point by point. It is how a racing game checks a car passed the checkpoints in order |
| Distance field (a small grid holding the distance to the nearest stroke) | An instant "am I on the line" for every pointer move | Live feedback while the learner draws (phase 8), where the check runs 60 times a second |
| Fréchet and time-warped distances | One number for "same path, same direction" | The verdict after the learner presses Done |
| Point-cloud recognisers (the $1 and $P families) | Which letter it looks like | Not used: they are built to ignore order and direction, which are what Blue Eel teaches |
| A trained model | Could learn tolerances | Not used: it needs many children's tracings, can't explain a miss, and SPRK-006 keeps tracings on the device |

### 4. The mode: `tracing-check`

Decision 0018 calls a feature flag a **mode**: developers declare it in
code, and a non-engineer sets it per user with no git. Blue Eel declares:

| Choice | What the learner gets |
| --- | --- |
| `points` (default) | Today's check, unchanged |
| `curves` | The new check |
| `compare` | Today's check decides, and a panel under the canvas shows both verdicts with each judgement's measure and reason, plus a button to save the tracing (section 5) |

Decision 0018's management app and flags service are not built yet, and
Blue Eel has no sign-in, which per-user modes in the management app need
(decision 0018, phase 5). So the mode arrives in two steps:

1. **Now, on the device.** The settings panel shows a "Check" picker,
   under "For domain experts". At first a `?modes` link showed it; since
   2026-12-06 every device shows it (Jim: "it's okay if they are all just
   exposed for now. I want to make them easy for my domain expert to
   find"). The choice is saved on the device under the Student name, like
   Technique, so "per user" is per learner, the default stays today's
   check, and nothing is sent anywhere.
2. **Later, in Blue Eel's management app**, once decision 0018's service
   and Blue Eel's sign-in decision exist. The app reads the mode through
   one function from the start, so only that function changes.

### 5. Checking against real tracings

The live app's uploaded practice files hold real children's tracings and
are never read ([issues/README.md](../../issues/README.md)). The check is
validated three ways instead:

1. **Made-up tracings.** The table above becomes Rust tests: every letter
   moved, resized, wobbled, reversed, reordered and scrubbed, for each
   mode. These run in CI as SPRK-003 evals.
2. **Labelled tracings from people.** In `compare` mode a "Save this
   tracing" button downloads one small file to the device: the letter,
   the technique, the strokes with times, and the expert's label (right,
   or wrong and why). It holds no name. The expert hands the files to
   Jim, and they are committed as `tracing/tracings/*.jsonl`. Nothing is
   uploaded by the app.
3. **A scorecard.** A Rust command runs every mode over both sets and
   writes `docs/tracing-scorecard.md`: how often each check agrees with
   the labels, wrong passes and wrong misses per letter and per reason.

Tolerances are then set from the labelled set, not by feel. The default
moves from `points` to `curves` only when the scorecard shows no more
wrong passes and fewer wrong misses, the experts agree, and Jim approves
the decision record and the new wording of SPRK-003 (order and direction
become explicit). After that the old check and `patterns.json` are
deleted.

### 6. A Bevy practice screen, as an experiment

Jim asked for Blue Eel built in Bevy behind a mode, for the experts'
feedback. The curve and corridor design above is game geometry already,
so the pairing is natural. The experiment is scoped to answer one
question: **does a game engine make practising feel better, by enough to
pay for what it costs?**

What is built:

- **One shared core.** The letter files, the layout, both checks and the
  verdict move into a crate with no Dioxus in it. The Dioxus app and the
  Bevy build both call it, so the experiment compares two front ends, not
  two checks.
- **Only the practice screen.** A new project, `sparkhill/blue_eel_bevy`,
  draws the guide lines, the demonstration, the learner's ink, the start
  and end dots and the result. The home page, menu, settings panel and
  progress stay in the Dioxus app, which hosts the Bevy canvas and passes
  it the letter, the technique and the mode.
- **A second mode, `practice-screen`**, with the choices `canvas`
  (default) and `bevy`, set the same way as `tracing-check`: on the
  device by link now, in the management app later. The Bevy files are
  fetched, from Blue Eel's own site, only when the mode is `bevy`. A
  learner on the default downloads nothing more, and SPRK-006 holds.
- **What only an engine makes easy**, so the experts have something to
  judge: ink that follows the finger every frame with a smooth, tapered
  line; the corridor lighting up as the learner stays on it; a pen that
  can be replayed beside the learner's own stroke; and a small reward
  animation on a pass.

What it costs, measured before anyone is asked for an opinion:

| | Blue Eel today | A Bevy build |
| --- | --- | --- |
| First download | 353 KB ([perf audit](../audits/2026-11-29-performance-perf-budget.md)) | `controlled_chaos` is 17.5 MB, 4.8 MB compressed ([its audit](../../../controlled_chaos/docs/audits/2026-11-29-controlled_chaos-live-ux.md)), against the web standard's 600 KB. A build with only 2D drawing and input should be smaller; the experiment says how much |
| Accessibility | Buttons and text are real page elements, checked by the axe tests | A Bevy canvas is one opaque picture to a screen reader. Keeping the buttons and feedback text in the Dioxus page around it is what makes this acceptable |
| Devices | Any browser with a 2D canvas | Needs WebGL2; older school tablets may not have it or may run hot. The app must fall back to `canvas` when Bevy can't start |
| Battery | Draws only when something changes | Engines redraw every frame unless told not to; the build uses Bevy's draw-on-change setting |
| Later | Web only | The same Bevy code can become an Android or iPad app |

It is time-boxed to three PRs and ends with a decision record: keep the
canvas, use Bevy for the practice screen, or keep Bevy for a later
native app. The decision uses the measures above and the experts' notes.
Their notes reach Jim directly at first, and through Blue Eel's own
feedback form once it exists
([user-feedback-phase-6-blue-eel](../../issues/user-feedback-phase-6-blue-eel.md)),
never with a tracing or a name attached. If the answer is "keep the
canvas", `blue_eel_bevy` and the mode are deleted.

## Phases

Each is an issue file in [issues/](../../issues/) under the epic
"Tracing accuracy".

| # | Issue | What lands |
| --- | --- | --- |
| 1 | Done: [tracing-scorecard](../tracing-scorecard.md) | The made-up tracings as Rust tests and the scorecard command, run on today's check |
| 2 | Done: `tracing/src/tracing_check/` | The check returns measures and reasons behind one interface; no change for learners |
| 3 | Done: `tracing/letters/`, [contact sheet](../letters.svg) | The 52 SVG letter files, the fitter, the format test and the contact sheet; the `curves` check reads them |
| 4 | Done: `tracing/src/letters/layout.rs` | The demonstration and word layout use the curves |
| 5 | Done: `tracing/src/tracing_check/curves.rs` | The `curves` check, scored beside `points` |
| 6 | Done: `blue_eel/src/modes.rs`, [user guide](../user/blue-eel.md#how-to-compare-the-two-checks) | The mode, the picker (behind a `?modes` link until 2026-12-06) and the `compare` panel |
| 7 | Done: `tracing/src/labelled.rs`, [tracing/tracings/](../../tracing/tracings/README.md); the experts' part is [label-blue-eel-tracings](../../../issues/human/label-blue-eel-tracings.md) | The save button, the tracing file format, the scorecard reading labelled tracings, and the human task for the experts |
| 8 | [tracing-default-becomes-curves](../../issues/tracing-default-becomes-curves.md) | The decision record, SPRK-003's new wording, the default change and the clean-up |
| 9 | Mostly done (SPRK-012): after Done a miss names its reason (`tracing/src/tracing_check/hints.rs`, `curves` and `compare` only until the experts agree on the words), and the `live-feedback` mode marks ink off the letter (orange) and going the wrong way along it (purple, dashed) as it is drawn, fast enough on a long word that it needs no distance field (0.7 ms a pen move on a slow phone, 2026-12-15); the experts' call left in [tracing-feedback-says-what-to-fix](../../issues/tracing-feedback-says-what-to-fix.md) | Feedback that names the reason, and live feedback while drawing |
| 10 | Step 1 done: the shared crate [`tracing/`](../../tracing/README.md); the rest in [bevy-practice-screen-experiment](../../issues/bevy-practice-screen-experiment.md) | The shared core crate, the Bevy practice screen behind the `practice-screen` mode, its measures and the decision record |

Phases 1 to 3 don't depend on each other. Phase 5 needs 2 and 3; phase 6
needs 5; phase 7 needs 6. Phase 10 needs 4 and 6, and is best after 5 so
the experts see the new check in both front ends.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (Blue Eel, 52 letters) | $0. No service, vendor or secret: the check runs in the learner's browser | The app's download: about 160 KB less letter data before compression, plus the curve code (measured in phase 3). CI gains a few seconds of tests. The Bevy build is a second set of files on the same Pages project (20,000 files of up to 25 MiB each; a 17.5 MB wasm fits, with little room), and a Bevy compile adds minutes to CI only when `blue_eel_bevy` changes | About 9 PRs, one a phase, plus 3 for the Bevy experiment |
| 5x (five alphabets or scripts, or five products that trace) | $0 | About 10 KB of letter files per alphabet; the labelled tracings in the repo, about 2 KB each, so 5,000 tracings is 10 MB and would move to a dump file | 1 to 2 PRs per alphabet, mostly the experts' shape review |
| 100x | $0 | Repo size from labelled tracings: keep a sample per letter and reason rather than every file | The check moves to a shared-plane library crate once a second product needs it, about 2 PRs |

## Downsides

- **Stricter on order and direction.** Learners who pass today by drawing
  strokes in another order will be told to try again. That is the point,
  but it is a change the experts should see in `compare` mode first, and
  it changes a must requirement, so Jim reviews it.
- **Tolerances tuned on few tracings.** The prototype's numbers come from
  changed copies of the patterns, not from children. The labelled set
  will be small and drawn mostly by adults. The scorecard says how many
  tracings stand behind each number.
- **The expert's letter is the truth.** Once shapes are curves an expert
  can edit, a slip in one file changes what every learner is taught.
  The format test and a picture diff in review guard it.
- **Two checks live side by side** until phase 8. The mode keeps that
  honest, and the old one is deleted, not kept as a fallback.
- **The Bevy build may cost more than it gives.** It is many times the
  download, hides the writing area from screen readers and may not run
  on old tablets. That is why it is an experiment with an end, loaded
  only by mode, and why it shares the check instead of copying it.
- **A stroke lifted half way** fails both checks. Young children lift
  often. Whether to join two strokes that meet end to start is an
  experts' call, left out until they ask for it.

## Questions for Jim

1. **Where should the mode switch live first?** Answered by Jim,
   2026-12-05: "On the device, by link, now", moving to the management
   app when it exists. The other way was to build decision 0018's flags
   service, a sign-in for Blue Eel and its management app first (about 8
   PRs, $0, and a decision on sign-in beside SPRK-006).
2. **Whose tracings may be saved into this public repo?** Jim,
   2026-12-06: "Adults only, no names": the experts' own and other
   adults', with no names, and no children's.
3. **Who are the domain experts**, so the human task in phase 7 can name
   how tracings reach you?

## How the numbers were made

A scratch prototype, not committed because the repo is Rust only: a
line-for-line port of `traced_well` and of the design above, run over
`patterns.json`. The port agrees with the Rust tests on the cases they
share (every pattern passes itself, no letter passes as another, a
backwards l fails). The wobble is a slow sine wave of the stated size
plus 1 unit of random jitter per point. The proposed check used 48
points a stroke, a leash of 18 units, an average distance of 6 units, a
size band of 75% to 125% and 20 units up or down. These are starting
points, not the tolerances to ship. Phase 1 redoes the table in Rust,
in the repo, where it stays.
