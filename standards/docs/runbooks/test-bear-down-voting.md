# Test Bear Down voting by hand

- **Kind:** on demand (after a change to voting, or when votes seem missing)
- **Status:** open (issues/human/test-bear-down-voting.md)
- **Time:** about 10 minutes, plus waiting for the weekly export to see the counts
- **Cost:** $0 (a few events against the telemetry Worker's free 100,000
  requests a day and Analytics Engine's free data points)

## What it's for

Bear Down asks fans "Does this verdict look right?" under every game
(BEAR-010). The automated tests stub the telemetry Worker, so nothing
proves a real fan's vote leaves a real browser and is counted. This walk
does, in the browsers Jim actually uses.

The vote buttons are hidden, by design, when:

- the browser sends **Do Not Track** or **Global Privacy Control** (Brave
  and DuckDuckGo send GPC by default; Firefox does with "Tell websites
  not to sell or share my data" on). The page then says voting is off and
  why, above the list of games.
- the page shows a **past week** (the Past weeks picker).
- until 2026-12-05, any team other than the Bears. Since then every team's
  guide has votes.

## Why a person

It checks what a fan sees in Jim's own browsers and privacy settings.
The automated tests run in one clean Chromium with no privacy settings
and never send a real vote, and the telemetry Worker drops every event an
agent or a test sends (`jimhillr-evals` user agent, or the
`x-jimhillr-synthetic` header), so an agent can't cast one that counts.

## Before you start

- A browser with Do Not Track and Global Privacy Control both off. Jim's two
  setups (2026-12-05):
  - **Chrome on Android:** votes should show with default settings. Check
    Chrome, three-dot menu, Settings, Privacy and security, **Do Not Track**
    is off. Votes are near the bottom of each game card; scroll past
    "Why it matters".
  - **Brave on the computer:** Brave sends Global Privacy Control on every
    site, so the page shows the "voting is off" note instead of buttons.
    That is the expected result there: check the note appears (step 2),
    then do the vote steps in Chrome or Firefox on the computer, or on the
    phone.
  - In Firefox, untick "Tell websites not to sell or share my data" and
    "Send websites a Do Not Track request" under Settings, Privacy &
    Security.
- Not a private window if that browser turns GPC on in private windows.
- The change you are testing is deployed: open
  <https://jimhillr-bear-down.pages.dev/version.json> and check its
  `commit` is on `main` at or after that change.

## Steps

1. Open <https://jimhillr-bear-down.pages.dev/>. If the team picker
   doesn't say Chicago Bears, pick it.
2. Under the first game, find **Does this verdict look right?** with
   **Yes**, **No** and **Confusing**. If instead a note says voting is off
   because of Do Not Track or Global Privacy Control, fix the setting
   (Before you start) and reload.
3. Optional, to see the vote leave: open the browser's developer tools,
   Network tab, before you tap.
4. Tap **Yes**, **No** or **Confusing** on one game. The buttons turn into
   **Thanks!** and a note box. Type a short note and tap **Send**, or
   leave it. In the Network tab, a `POST` to
   `jimhillr-telemetry.jim-hill-r.workers.dev/event` answers `202`.
5. Reload the page. That game now says **Thanks for your vote.** (this
   browser remembers it), and the other games still ask.
6. Pick another team in **Your team**, say the Kansas City Chiefs. The
   vote buttons are there too. Vote on one game; its `POST` body ends
   with `"team":"KC"`.
7. Open **Past weeks** (Bears only) and pick an earlier week: no vote
   buttons, as designed.

## Where secrets go

None. This task makes no secret.

## Verify

- The page said **Thanks!** after each vote, and the network answer was
  `202` (step 4). A `400` means the Worker refused the event: tell a
  thread, with the response text.
- The counts reach the repo on the next weekly export (Tuesdays 14:00 UTC),
  or sooner if you run
  [Telemetry feedback export](https://github.com/jimhillr/monorepo/actions/workflows/telemetry-feedback-export.yml)
  with **Run workflow**. Then open
  [`bear_down/` on the `feedback-data` branch](https://github.com/jimhillr/monorepo/tree/feedback-data/bear_down):
  this week's `<season>-week-<nn>.md` counts your Bears vote under its A/B
  arm and both votes under **By team**. Your note's text is never
  published there, only that a note was sent.
- Then tell any thread "done" so it deletes the issue.

## Undo or rotate

Nothing to undo. Your votes count in this week's numbers like any fan's.
To vote again on the same game, clear the site's data in the browser
(`bear_down.vote.*` keys in local storage).
