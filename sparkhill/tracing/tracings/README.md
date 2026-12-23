# Labelled tracings

Tracings the domain experts drew in Blue Eel and labelled right or wrong,
so the [tracing scorecard](../../docs/tracing-scorecard.md) can say how
often each check agrees with them. The tracing accuracy plan's design
section 5 says why ([plan](../../docs/plans/2026-12-tracing-accuracy.md)).

## Whose tracings may be added

Only adults' tracings, with no names: the experts' own and other adults'
who agreed to it (Jim, 2026-12-06: "Adults only, no names", the plan's
question 2). No child's tracing is added. The app
never sends a tracing by itself: an expert uploads the ones they choose,
and those stay in Blue Eel's database.

## How they get here

1. An expert opens Blue Eel with `?modes`, picks **compare** under Check in
   Settings, and after each tracing picks a label and presses **Save this
   tracing** ([user guide](../../docs/user/blue-eel.md#how-to-compare-the-two-checks)).
   Each press downloads one `blue-eel-<letters>-<label>-<time>.json` file.
2. The expert uploads the files on the experts' **Tracings**
   page, which keeps only files in exactly this format, with no other
   field ([user guide](../../docs/user/experts.md#how-to-upload-labeled-tracings)).
   Uploaded tracings stay in Blue Eel's database and are not copied here
   (Jim, 2026-12-15: "I don't think we need the tracing data in the
   repo"). So the
   scorecard doesn't count them yet; the to-do is
   [uploaded tracings reach the scorecard](../../issues/blue-eel-uploaded-tracings-reach-the-scorecard.md),
   and the runbook for the experts' hour is
   [label-blue-eel-tracings](../../../standards/docs/runbooks/label-blue-eel-tracings.md).
   This folder only grows when someone hands files to an agent in the
   project on purpose.
3. For files handed over that way, the agent checks each file holds no name and joins them into one new
   file here, `<yyyy-mm-dd>-<expert's initials or "batch">.jsonl`, one
   tracing per line, then rewrites the scorecard
   (`UPDATE_TRACING_SCORECARD=1 cargo test tracing_scorecard`).

## Format

One JSON object per line (format 1, `src/labelled.rs`):

| Field | What it is |
| --- | --- |
| `format` | `1` |
| `expression` | The letter or word traced |
| `technique` | `Tracing`, `Pattern` or `Freeform` |
| `label` | `right` or `wrong` |
| `reason` | On a wrong one: `order`, `direction`, `shape`, `size`, `lines` or `other` |
| `recording` | The canvas recording: `boundary` (its guide lines in pixels) and `path` (points with `x`, `y`, `t` in ms from the start, and `type` `start` or `end` at each stroke's ends) |
| `app` | The commit the app was built from, or `dev` |
| `lettering` | The lettering version of the letters the app showed and judged by, such as `v0 (traced)` or `v2 (ideal)` (`traced 1.0` and `ideal 1.0` in files saved before 2026-12-08, the latter now `v1 (rigid)`) (missing from files saved before lettering versions) |

There is no name, Student, device or time of day in a file. About 2 KB a
tracing, so 5,000 tracings is 10 MB; past that, keep a sample per letter
and reason (the plan's Cost at scale).
