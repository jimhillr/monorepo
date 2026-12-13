# 0004. Learners' modes are set by setup links, not by signing learners in

- Status: Accepted (Jim, 2026-12-06: approved the
  [management app plan](../plans/2026-12-blue-eel-management-app.md) in
  PR 1237 and chose "Yes to all defaults", which included question 2,
  "Modes by setup link ... as sparkhill decision 0002". Decision 0002
  became Blue Eel's accounts and roles, so this is recorded as 0004.)
- Decided by: Jim
- Date: 2026-12-06 (recorded 2026-12-13)
- Departs from: [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  item 7, which sets a mode for a signed-in user by their Auth0 `sub`
- Builds on: [sparkhill decision 0002](0002-blue-eel-accounts-and-roles.md)
  (learners never sign in), [SPRK-006](../requirements.md) (nothing a
  learner types or draws leaves their device), plan design section 5

## Context

Blue Eel's domain experts try new behavior on one learner at a time
through modes: the tracing check, live feedback, the font, the lettering
version, aligned letters and the look. Decision 0018 looks a mode up for
a signed-in user. Blue Eel's learners never sign in, so there is nobody
to look up, and fetching modes from a server would send a request about
a learner. Until now an expert had to open the settings panel on each
learner's tablet and pick every mode by hand.

## Decision

1. The management app's **Learner setup** page offers every mode Blue
   Eel declares (`sparkhill_tracing::modes::DECLARED`) and writes a link
   and a QR code:
   `https://blue-eel.jimhillr.com/#setup=v1;tracing-check=curves;live-feedback=on;...`.
2. The choices ride in the fragment, after `#`, which browsers never send
   to any server, Blue Eel's own included.
3. Opened on a learner's tablet, Blue Eel asks which learner (the names
   already on the device, or a new one) and saves the choices for them in
   `localStorage`, exactly where its settings panel saves modes
   (`blue_eel/src/modes.rs`). "Not now" saves nothing. Either way the
   fragment is taken off the address.
4. One crate writes and reads the link
   (`sparkhill_tracing::setup_link`), so the two apps can't drift. Only
   declared modes and choices are written or read; anything else in a
   link is ignored, and a link whose version isn't `v1` is not read.
5. The QR code is drawn in the management app with the `qrcodegen`
   crate, so no QR service sees a link.
6. The settings panel's "For domain experts" group stays (Jim said the
   expert controls may stay visible) until the experts use links.

## Options considered

| Option | Cost | Why not |
| --- | --- | --- |
| Setup link in the fragment (chosen) | $0 | |
| Sign learners in (decision 0018 as written) | Auth0 users per learner; MAU cost grows with learners | Decision 0002 keeps children out of accounts |
| Modes fetched from the management app's Worker by a device code | One Worker request per launch, free tier | Sends a request about a learner (SPRK-006) |
| Query string (`?setup=`) | $0 | Sent to the server in every request and kept in its logs |

## Downsides

- **Links can be shared.** Anyone with a link can set the modes on their
  own device. That is harmless: modes change only how Blue Eel checks
  and shows letters and never grant anything (decision 0018 item 7).
- **No record of who is on which mode.** The management app doesn't know
  which learners an expert set up. That is the point (nothing about a
  learner leaves the device), and the expert can open the settings panel
  on the tablet to check.
- **A new mode must be added to `DECLARED`,** or links can't set it; a
  test checks each declared mode is well formed, and the settings panel
  and the setup page read the same declarations.

## Cost at scale

"Projects" are products with learners' modes (Blue Eel only today).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1) | $0: no server, no storage, no QR service | None: links are made and read in the browser | This PR (about $3) |
| 5x (5) | $0 | None | About 1 PR per product that copies the pattern |
| 100x (100) | $0 | None; the links never touch a server | Same; the link crate could move to a shared library then |

## Follow-up

- Once the experts use links, the settings panel's expert group can go
  behind `?modes` again (plan section 5).
