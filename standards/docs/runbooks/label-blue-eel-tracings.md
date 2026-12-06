# Label Blue Eel tracings with the domain experts

- **Kind:** on demand (when the experts can give an hour; again whenever
  the curves check's tolerances or the letter files change a lot)
- **Status:** open (issues/human/label-blue-eel-tracings.md)
- **Time:** about 60 minutes of an expert's time, 10 minutes of Jim's
- **Cost:** $0. Nothing is uploaded or hosted; the files go into the repo,
  about 2 KB a tracing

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
drawn by real hands on real devices. Blue Eel sends nothing anywhere, so
the files reach the repo only when someone hands them over.

## Before you start

- Jim has answered the plan's question 2 (whose tracings may be committed;
  recommended: adults only, no names) and question 3 (who the experts are).
- A tablet with a recent browser. No account is needed.

## Steps

1. The expert opens
   <https://jimhillr-sparkhill-webapp.pages.dev/letter?modes> on the
   tablet and follows "How to compare the two checks" in the
   [Blue Eel user guide](../../../sparkhill/docs/user/blue-eel.md#how-to-compare-the-two-checks):
   a Student name of their own, **compare** under Check, **Save**.
2. For each letter, the expert traces it about 10 times: some well, and
   some with a deliberate mistake (a stroke backwards, strokes in the
   wrong order, too small, too big, off the lines, a different shape).
3. After each tracing, under the canvas, they pick what it is ("Right",
   or "Wrong:" and why) and press **Save this tracing**. Each press
   downloads one small `.json` file to the tablet.
4. They send the files to Jim (email or a shared folder), and Jim drops
   them into the project chat and asks Claude to add them as a batch.
5. The agent follows "How they get here" in
   [sparkhill/tracing/tracings/README.md](../../../sparkhill/tracing/tracings/README.md):
   it checks no file holds a name, joins them into one `.jsonl` batch,
   rewrites the scorecard and opens a PR.

## Where secrets go

None: the task makes no secret.

## Verify

The [tracing scorecard](../../../sparkhill/docs/tracing-scorecard.md)'s
"Labelled tracings" section lists the batch's tracings with each check's
agreement, instead of "No labelled tracings yet." Tell the thread "done"
so it deletes the issue.

## Undo or rotate

To take a tracing out, delete its line from the batch file in a PR and
rewrite the scorecard. An expert who wants all of theirs removed names
the batch, and its file is deleted.
