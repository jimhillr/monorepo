# Try Blue Eel with a pen on a tablet

- **Kind:** on demand (when a change to the canvas's pen or touch handling ships)
- **Status:** open (issues/human/try-blue-eel-with-a-pen.md)
- **Time:** about 5 minutes on each tablet
- **Cost:** $0

## What it's for

A learner can trace with a tablet's pen while a hand rests on the screen
([SPRK-007](../../../sparkhill/docs/requirements.md),
[sparkhill decision 0009](../../../sparkhill/docs/decisions/0009-native-apps.md)
item 5). The canvas ([canvas.js](../../../sparkhill/blue_eel/src/canvas.js))
follows two rules:

- where a pen lands it takes the stroke, and a finger's or palm's unfinished
  mark is wiped;
- no finger or palm draws until the pen has been away ten seconds.

[`pen.spec.ts`](../../../sparkhill/blue_eel/e2e/pen.spec.ts) tests both with
made-up pen events. This checks that real pens send the same ones.

## Why a person

Nothing free sends a real pen's touches to Safari or to Chrome on Android,
and a simulator has no palm to rest.

## Before you start

- An iPad with an Apple Pencil, and an Android tablet with its own pen (such
  as a Galaxy Tab with an S Pen). One of them is still worth trying. A
  rubber-tipped pen doesn't count: a tablet takes it for a finger.
- On the iPad, leave **Settings > Apple Pencil > Scribble** on, as most
  people have it.

## Steps

Do these on each tablet, in Safari on the iPad and Chrome on Android.

1. Open <https://blue-eel.jimhillr.com/letter?practice=i>, press **Start**
   with a finger, then **I'm Ready to Try**.
2. **Hand first.** Rest the side of your hand on the writing area, then trace
   the `i` and its dot with the pen. Press **Done**. Expect "Great job!" and
   no mark where the hand was.
3. **Hand during.** On the next try, lift and rest your hand between the
   stroke and the dot. Expect the same.
4. **Quick strokes.** Draw five short lines with the pen as fast as you can.
   Expect all five, whole.
5. **A finger again.** Keep the pen away from the screen for ten seconds, then
   draw with a finger. Expect a line.
6. **The tablet's own pen gestures.** Trace near the edges of the writing
   area. Expect ink, and no handwriting box, menu or screenshot. A swipe in
   from the screen's bottom corner is the tablet's own and can't be turned
   off from a web page.

## Where secrets go

None.

## Verify

Say in a thread which steps passed, with the tablet, its pen and the system's
version. A step that failed becomes an issue file in `sparkhill/issues/`.

## Undo or rotate

Nothing to undo. When both tablets pass, delete
`issues/human/try-blue-eel-with-a-pen.md` in a PR, and keep this runbook for
the next change.
