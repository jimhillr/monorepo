# Check Blue Eel tracing by touch on an iPhone or iPad

- **Kind:** on demand (when a change to the canvas's touch handling ships)
- **Status:** open (issues/human/check-blue-eel-touch-on-iphone.md)
- **Time:** about 5 minutes
- **Cost:** $0

## What it's for

Learners trace with a finger, and children often rest a hand on the screen
(SPRK-007). The canvas ([canvas.js](../../../sparkhill/blue_eel/src/canvas.js)) draws with
one finger and ignores a palm by two rules:

- a touch Safari reports as broad (`Touch.radiusX` or `radiusY` over 40 CSS
  px) never draws;
- a touch that landed first and has not moved is replaced by a later touch
  that moves or taps first, and the first touch's mark is wiped.

[`touch.spec.ts`](../../../sparkhill/blue_eel/e2e/touch.spec.ts) tests both in Chromium. This check is the same on
Safari, on real Apple hardware.

## Why a person

Nothing free drives Safari on a real iPhone or iPad, and a simulator has no
palm to rest.

## Steps

1. On the iPhone or iPad, open <https://blue-eel.jimhillr.com/letter>,
   press Start, and wait for "I'm Ready to Try".
2. **Palm first.** Rest the side of your hand on the lower part of the
   canvas, then trace the letter with a finger of the same hand. Press
   Done. Expect "Great job!" and no dot or line where the hand rested.
3. **Palm during.** Press "I'm Ready to Try" again, start a stroke with a
   finger, then rest your hand. Expect the same.
4. **Dot.** Practise an `i` (Settings, sequence `i`) with the hand resting
   first, and tap the dot. Expect the dot where the finger tapped.
5. **Zoom.** Do the steps of
   [Try zooming Blue Eel on a phone](try-blue-eel-zoom-on-a-phone.md) on the
   same device: Safari decides what zooms with its own code.
6. Say in a thread which steps passed, with the device and iOS version. A
   step that drew where the hand rested becomes an issue file in
   `sparkhill/issues/`.

## When it's done

Delete `issues/human/check-blue-eel-touch-on-iphone.md` in a PR. Keep this
runbook for the next change to the touch handling.
