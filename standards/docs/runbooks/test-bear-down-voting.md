# Test Bear Down fan feedback by hand

- **Kind:** on demand (after a change to fan feedback, or when feedback
  seems missing)
- **Status:** done 2026-12-19 (HUM-HZP3): Jim sent feedback on the Bills guide with Do Not Track on, and the export counted it ([run](https://github.com/jimhillr/monorepo/actions/runs/50552353739))
- **Time:** about 10 minutes
- **Cost:** $0 (a few requests to Bear Down's own Worker and rows in its
  database)

## What it's for

Under every game, Bear Down offers **Disagree? Tell us why** (BEAR-010;
the label was "I disagree with your assessment and would like to say why"
until 2026-12-08). It replaced the Yes / No / Confusing
votes on 2026-12-05. The automated tests don't reach the live service, so
nothing proves a real fan's feedback leaves a real browser and is counted.
This walk does, in the browsers Jim actually uses.

The button shows on every team's guide for this week, also when the
browser sends **Do Not Track** or **Global Privacy Control**, since the fan
sends feedback on purpose, and it is kept under them too (until
2026-12-08 it was dropped, which Jim's first check found). It is hidden, by design, only on a **past
week** (the Past weeks picker).

## Why a person

It checks what a fan sees in Jim's own browsers and privacy settings.
The automated tests run in one clean Chromium with no privacy settings
and never send real feedback, and Bear Down's Worker drops everything
an agent or a test sends (`jimhillr-evals` user agent, or the
`x-jimhillr-synthetic` header), so an agent can't send one that counts.

## Before you start

- Any browser: Chrome on Android, or Brave, Chrome or Firefox on the
  computer. Do Not Track and Global Privacy Control can stay on; the
  button should show either way. The button is near the bottom of each
  game card; scroll past "Why it matters".
- The change you are testing is deployed: open
  <https://bear-down.jimhillr.com/version.json> and check its
  `commit` is on `main` at or after that change.

## Steps

1. Open <https://bear-down.jimhillr.com/>. If the team picker
   doesn't say Chicago Bears, pick it.
2. Under the first game, find **Disagree? Tell us why**. There is no
   note saying feedback is off.
3. Optional, to see it leave: open the browser's developer tools, Network
   tab, before you tap. Tapping the button and reading the form send
   nothing.
4. Tap the button. The form names the game and the verdict shown and says
   what **Send** sends and where. **Send** stays greyed out until you type
   a reason. Tap **Cancel**: the form closes and nothing is sent.
5. Open it again, type a short reason and tap **Send**. The game says
   **Thanks for telling us why. It was sent.** In the Network tab, one
   `POST` to `bear-down.jimhillr.com/api/feedback` answers `202`, and its
   body has your reason as `note`.
6. Pick another team in **Your team**, say the Kansas City Chiefs. The
   button is there too. Send a reason on one game too.
7. Open **Past weeks** (Bears only) and pick an earlier week: no button,
   as designed.

## Where secrets go

None. This task makes no secret.

## Verify

- The page said **Thanks for telling us why. It was sent.** after each
  Send, and the network answer was `202` (step 5). A `400` means the
  Worker refused the event: tell a thread, with the response text.
- An agent can't read it back: no route shows stored feedback, and
  [the to-do for a weekly summary](../../../bear_down/issues/user-feedback-phase-7-arm-summary.md)
  will bring its counts into the repo. The weekly export this page used to
  point at was retired on 2026-12-29.
- Then tell any thread "done" so it deletes the issue.

## Undo or rotate

Nothing to undo. Your feedback counts in this week's numbers like any
fan's, and Bear Down deletes it 2 years after it was sent.
