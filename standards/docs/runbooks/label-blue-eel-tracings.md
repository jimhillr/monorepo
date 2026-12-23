# Label Blue Eel tracings with the domain experts

- **Kind:** on demand (when the experts can give an hour; again whenever
  the curves check's tolerances or the letter files change a lot)
- **Status:** open (issues/human/label-blue-eel-tracings.md)
- **Time:** about 60 minutes of an expert's time, 5 minutes of Jim's
- **Cost:** $0. The files go into Blue Eel's own database, about 2 KB a
  tracing, inside its daily write budget

## What it's for

Blue Eel has two tracing checks: today's `points` check and the new
`curves` check, which also judges stroke order and direction. Their
tolerances were set on made-up tracings. The experts' labelled tracings
show how often each check agrees with a person who knows how a letter
should be written, which sets the tolerances and decides whether the new
check becomes the default
([tracing accuracy plan](../../../sparkhill/docs/plans/2026-12-tracing-accuracy.md),
design section 5).

## Why a person

Only a person can say whether a tracing is right, and the tracings must be
drawn by real hands on real devices. Saving a tracing only puts a file on
the tablet, so the expert also has to upload it.

## Before you start

- Only adults trace, and no name goes in a file (Jim, 2026-12-06, the
  plan's question 2). Jim has said who the experts are (question 3).
- The expert has joined Blue Eel: they asked, Jim approved them under
  **Experts**, and they accepted the agreement
  ([Asking to join](../../../sparkhill/docs/user/experts.md#asking-to-join)).
- A tablet with a recent browser.

## Steps

1. The expert opens <https://blue-eel.jimhillr.com> on the tablet and
   signs in. Blue Eel opens on **Start here** (if they hid it:
   <https://blue-eel.jimhillr.com/start-here>).
2. Under **Save and upload labeled tracings** they select **Open the
   Practice lab**, which opens with **compare** picked under Check, then
   **Save and try it**.
3. For each letter, the expert traces it about 10 times: some well, and
   some with a deliberate mistake (a stroke backwards, strokes in the
   wrong order, too small, too big, off the lines, a different shape).
4. After each tracing, under the canvas, they pick what it is ("Right",
   or "Wrong:" and why) and press **Save this tracing**. Each press
   downloads one small `.json` file to the tablet.
5. They open **Tracings** in the left bar, select **Choose tracing
   files** and pick up to 20 files at a time, until all are uploaded
   ([How to upload labeled tracings](../../../sparkhill/docs/user/experts.md#how-to-upload-labeled-tracings)).
   Nobody emails a file. **Start here** then says how many letters have
   10 or more of theirs.

## How the scorecard gets them

By themselves. Uploaded tracings stay in Blue Eel's database (Jim,
2026-12-15: "I don't think we need the tracing data in the repo"), and
both checks score each one there as it is uploaded. **Tracings** shows the
counts to Jim and the experts, for each letter and lettering version:
[How to read the scorecard](../../../sparkhill/docs/user/experts.md#how-to-read-the-scorecard).
When a check changes, the same tracings are scored again.

The [published scorecard](../../../sparkhill/docs/tracing-scorecard.md)
covers made-up tracings and files handed to an agent on purpose, never the
uploads.

## Where secrets go

None: the task makes no secret.

## Verify

**Tracings**, in Blue Eel's left bar for Jim and the experts, lists what
was uploaded with each letter, label and lettering version, and above the
list says how many of the 52 letters have enough. Tell the
thread "done" once each expert's **Start here** says **Done** beside the
tracings, or Jim decides there are enough, so it deletes the issue.

## Undo or rotate

Nothing in the app deletes an uploaded tracing yet. An expert who wants
theirs removed tells Jim, and an agent adds that in a PR; nobody edits
the live database by hand.
