# Try zooming Blue Eel on a phone

- **Kind:** on demand (when a change to zoom or the canvas's touch handling ships)
- **Status:** done on Android on 2027-01-02 (Jim: all three steps worked); an
  iPhone or iPad is still to try ([check-blue-eel-touch-on-iphone](check-blue-eel-touch-on-iphone.md))
- **Time:** about 2 minutes
- **Cost:** $0

## What it's for

People can zoom in on Blue Eel's pages, except on the writing area, where a
finger draws ([SPRK-007](../../../sparkhill/docs/requirements.md)).
[`zoom.spec.ts`](../../../sparkhill/blue_eel/e2e/zoom.spec.ts) pinches and
double taps in Chromium, the engine in Chrome on Android. This is the same
with a real hand on a real phone.

## Why a person

No test reaches a real touch screen. An iPhone matters as well as an
Android phone, because Safari decides what zooms with its own code; the
iPhone check
([check-blue-eel-touch-on-iphone](check-blue-eel-touch-on-iphone.md))
includes these steps.

## Steps

1. On the phone, open <https://blue-eel.jimhillr.com/letter>, press
   **Start**, then **I'm Ready to Try**.
2. **The writing area stays put.** Spread two fingers on it, then double tap
   it, then trace the letter while another finger touches the screen now and
   then. Expect the page to stay the same size.
3. **The words zoom.** Spread two fingers on the blue card above the writing
   area. Expect the page to get bigger.
4. **Nobody gets stuck.** Slide the page until the writing area fills the
   screen, draw a line with one finger, then pinch two fingers together on
   it. Expect the line where the finger went, then the page back to its
   normal size.
5. Say in a thread which steps passed, with the phone and browser.

## If a step fails

Say so in the thread. To turn zoom off again until it is fixed, put
`user-scalable=no,maximum-scale=1` back in the viewport tag of
[index.html](../../../sparkhill/blue_eel/index.html) in a PR.

## When it's done

Update the status above in a PR, and delete the human task that asked for
the try. Keep this runbook for the next change.
