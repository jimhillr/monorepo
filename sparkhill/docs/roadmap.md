# Sparkhill roadmap

Started 2026-12-05 with the tracing accuracy work Jim asked for that day.
It follows
[decision 0022](../../standards/docs/decisions/0022-project-metadata-and-product-docs.md):
each item links the issues or epic that do the work, and the epic notes
are in [`../issues/README.md`](../issues/README.md). Blue Eel's mission and
the rest of its roadmap are still to be written.

## Product roadmap

### Now

- **Blue Eel at parity with the live app**, the "Blue Eel parity" epic.
- **Know how good the tracing check is.** Done: the
  [tracing scorecard](tracing-scorecard.md) scores today's check on
  made-up tracings, from [the tracing accuracy plan](plans/2026-12-tracing-accuracy.md).

### Next

- **A check that judges stroke order, direction and shape**, and forgives
  a letter drawn off-centre, a little small or with a wobble. Built and
  scored: the `curves` column of the [scorecard](tracing-scorecard.md)
  gets every settled case right; learners get it once the experts have
  compared the two.
- **Domain experts compare the two checks** on their own tablet (done:
  [how to](user/blue-eel.md#how-to-compare-the-two-checks)) and save
  labelled tracings (built: the experts' part is the human task
  [label-blue-eel-tracings](../../issues/human/label-blue-eel-tracings.md)).

### Later

- **The new check becomes the default**
  ([tracing-default-becomes-curves](../issues/tracing-default-becomes-curves.md)).
- **The experts' call on the hint words and live feedback**
  ([tracing-feedback-says-what-to-fix](../issues/tracing-feedback-says-what-to-fix.md));
  a miss already says what to change with the new check, and live
  feedback already marks ink off the letter or going the wrong way
  (SPRK-012).

## Technical roadmap

### Now

- **The check returns reasons behind one interface.** Done: each check
  is its own module under `tracing/src/tracing_check/` and returns a
  verdict with its reasons and measures.
- **Letters stored as curves, one SVG file each.** Done: `tracing/letters/`,
  with a [contact sheet](letters.svg) for the experts; the `curves` check
  reads them.

### Next

- **The demonstration drawn from the curves**, with the word layout in
  one place. Done: `tracing/src/letters/layout.rs`.

### Later

- **Experiment: the practice screen in Bevy, behind a mode**, for the
  domain experts' feedback, ending in a decision record
  ([bevy-practice-screen-experiment](../issues/bevy-practice-screen-experiment.md)).
  Step 1 done: the letters and checks are in their own crate,
  [`tracing/`](../tracing/README.md). Step 2 done: the practice screen
  in Bevy, [`blue_eel_bevy/`](../blue_eel_bevy/README.md). Step 3 done:
  the `practice-screen` mode's `bevy` choice loads it in the app.
