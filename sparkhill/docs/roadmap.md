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
- **Domain experts compare the two checks** on their own tablet and save
  labelled tracings
  ([tracing-check-mode-on-device](../issues/tracing-check-mode-on-device.md),
  [labelled-tracings-and-save-button](../issues/labelled-tracings-and-save-button.md)).

### Later

- **The new check becomes the default**
  ([tracing-default-becomes-curves](../issues/tracing-default-becomes-curves.md)).
- **Feedback that says what to fix**, after Done and while drawing
  ([tracing-feedback-says-what-to-fix](../issues/tracing-feedback-says-what-to-fix.md)).

## Technical roadmap

### Now

- **The check returns reasons behind one interface.** Done: each check
  is its own module under `webapp/src/tracing_check/` and returns a
  verdict with its reasons and measures.
- **Letters stored as curves, one SVG file each.** Done: `webapp/letters/`,
  with a [contact sheet](letters.svg) for the experts; the `curves` check
  reads them.

### Next

- **The demonstration drawn from the curves**, with the word layout in
  one place
  ([demonstration-drawn-from-curves](../issues/demonstration-drawn-from-curves.md)).

### Later

- **Experiment: the practice screen in Bevy, behind a mode**, for the
  domain experts' feedback, ending in a decision record
  ([bevy-practice-screen-experiment](../issues/bevy-practice-screen-experiment.md)).
