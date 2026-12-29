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

## Native apps

Jim, 2026-12-24: "let's design and roadmap launching iOS and android apps
for iPads and Android tablets. Also lets include support for windows,
Linux and macos". The design is
[decision 0009](decisions/0009-native-apps.md). The steps are
the to-dos of the epic "Blue Eel native apps" in [`../issues/`](../issues/).

The app is the website's app, with the same pages and the same code (Jim,
2026-12-29). The few differences, and why, are in
[its table](decisions/0009-native-apps.md#what-differs-and-why).

Done: the app opens in its own window on Linux, and every pull request
practices a letter, a word and a capital in it with no network request
([how](../blue_eel/README.md#the-native-app)). Progress and settings are
kept in a file of the app's own.

A sentence first: prove the app on Linux for free, prove it on tablets
before paying a store, release the tablets, then the computers.

```mermaid
flowchart LR
  accTitle: The order Blue Eel's native apps are built in
  accDescr: Phase 1 makes the whole app work on Linux at no cost, accounts included. Phase 2 tries it on an iPad simulator and an Android emulator, and only if it passes does Jim open the store accounts, after which the tablet apps are tested and released. Phase 3 releases Linux, Windows and macOS.
  p1["Phase 1: the app, on Linux"]
  p2["Phase 2: iPad and Android tablet"]
  exit{"Exit test passes?"}
  fees["Jim opens the store accounts"]
  tablets["Tablets in the stores"]
  p3["Phase 3: Linux, Windows, macOS"]
  tauri["Fall back to Tauri"]
  p1 --> p2 --> exit
  exit -->|"yes"| fees --> tablets
  exit -->|"no"| tauri --> p2
  tablets --> p3
```

| Phase | Done when | Costs | Waits on |
| --- | --- | --- | --- |
| 1. The app, on Linux | Everything the website does works in a window: practice with no connection, progress kept in a file, and signing in, a learner session and deleting an account, checked on every pull request | $0 | Jim: approve Blue Eel's native sign-in application at Auth0 |
| 2. iPad and Android tablet | **Exit test:** the app opens, traces and keeps progress on an iPad simulator and an Android tablet emulator. **Release:** both are in their stores | $99 a year, $25 once, only after the exit test | Jim: store accounts, a real iPad and Android tablet, 12 testers for 14 days |
| 3. Computers | Linux download, Microsoft Store and Mac App Store | $0 more | Jim: a Microsoft account |
| 4. After release | Blue Eel's invitation, class and setup links open the app | $0 more | The first release |

The waits outside our control are Apple's and Google's reviews, Google's
14-day test and, if a company is the seller, up to 28 days for its D-U-N-S
number.
