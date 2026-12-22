# Try Blue Eel's Bevy practice screen on the experts' own devices

- **Kind:** one-time
- **Status:** open (issues/human/try-blue-eel-bevy-on-expert-devices.md)
- **Time:** about 15 minutes per device
- **Cost:** $0 (the Bevy files are static files on Blue Eel's Cloudflare
  Pages project; about 2.5 MB is downloaded the first time on each device)

## What it's for

Blue Eel's practice screen can be drawn by the web page's canvas or by
the Bevy game engine, set by the `practice-screen` mode
([bevy-practice-screen-experiment](../../../sparkhill/issues/bevy-practice-screen-experiment.md)).
The measures in a container
([blue_eel_bevy README](../../../sparkhill/blue_eel_bevy/README.md#measures))
say Bevy is 4.2 times the first-visit budget and slower to start; Jim
chose on 2026-12-22 to wait for the experts' notes from their own devices
before the decision record (step 5). Until then the mode, the crate and
their CI stay.

## Why a person

The question is how writing on each screen feels, on the phones and
tablets learners really use. The container has no GPU, no Safari or
Firefox and no real phone, and agents can't draw with a finger.

## Before you start

- An expert account on Blue Eel (the admin gives access: "How to give
  experts access" in [the experts' guide](../../../sparkhill/docs/user/experts.md)).
- The device on Wi-Fi or mobile data the learner would use.

## Steps

1. On the device, sign in at <https://blue-eel.jimhillr.com> and open
   **Practice lab** in the left bar.
2. Set **Practice screen** to **bevy** and press **Save and try it**.
   Press **Start** and note roughly how many seconds the letter takes to
   appear. If the usual screen appears instead, the device can't run
   Bevy: note that and skip to step 4.
3. Trace three or four letters, with a finger and, if you use one, a
   stylus.
4. Back in **Practice lab**, set **Practice screen** to **canvas**, save,
   and trace the same letters.
5. Send Jim, in a Claude project thread, for each device: model, browser
   and OS version, the seconds to start, whether it fell back, and which
   screen felt better to write on and why. No learner names or tracings.

## Where secrets go

None.

## Verify

A thread has the notes for at least one phone and one tablet. An agent
then writes the decision record (step 5 of the issue) from them and the
measures.

## Undo or rotate

Set **Practice screen** back to **canvas** in the Practice lab on each
device used.
