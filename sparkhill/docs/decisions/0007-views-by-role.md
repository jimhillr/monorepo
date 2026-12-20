# 0007. Blue Eel shows one view per role, navigated from the left

- Status: Accepted (Jim approved the design as drawn, 2026-12-15)
- Changed by: [decision 0008](0008-journeys-by-actor.md) (2026-12-20):
  one sign-in in place of the Sign in view's two buttons, and each
  role's home and left bar order (its item 9)
- Decided by: Jim
- Date: 2026-12-15
- Builds on: [decision 0006](0006-guardian-learner-expert-rights.md)
  (the roles: admin, expert, educator, guardian, learner; item 4's timed
  learner session; item 13's guardian mode),
  [decision 0004](0004-learner-setup-links.md) (an expert's setup link
  sets a learner's modes),
  [standards decision 0044](../../../standards/docs/decisions/0044-one-app-per-product.md)
  (one app per product, pages gated by the Worker's checks)

## Context

Jim, 2026-12-15: "Overall, the blue eel app is getting a lot of content
in that right side bar. I think we need to rethink how it's overall
design is. The functionality is great but too much is in that sidebar.
Can we think about how navigation works to different views and have
different views based on the actor context that is currently selected.
Probably should also always show the actor type the user is logged in
with. We can leverage the left bar more for navigation. A learner
session can be a lot more simple since the guardian or educator should
be setting up the setting prior to starting the learner session."

Today the left menu holds only Letters, Words, Capitals and Privacy,
and the right **Settings** panel holds everything else: the Student,
Sequence and Technique fields, seven experts' modes, sharing with an
expert, and the Guardian sign-in. The management pages are moving into
Blue Eel at `/experts` (thread "Merge Blue Eel management into one
app"), which would make one more thing to find.

## Decision

1. **One actor context at a time, always shown.** The header's right
   side shows a chip with who is using Blue Eel and as what: **Guest**
   on *This device* when nobody is signed in, or the person's name under
   **Admin**, **Expert**, **Educator**, **Guardian** or **Learner**. A
   signed-in adult who holds more than one role (Jim is admin, expert
   and guardian) picks one from the chip's menu; the app remembers the
   last one for that account on that device. The chip's menu also has
   Sign out.
2. **The left bar is the navigation, and it lists only the current
   role's views.** It is a fixed rail on screens 900 px and wider and
   the drawer behind the menu button on narrower ones, with the same
   items. Each view has its own address, so Back and links work.

   | Role | Views in the left bar |
   | --- | --- |
   | Guest | Letters, Words, Capitals, Practice settings; Sign in; Privacy |
   | Guardian | Start a session, My learners, Sharing, Data; Privacy, Sign out |
   | Educator | Start a session, My learners, Programs; Privacy, Sign out (when educators ship, decision 0006 phase 3) |
   | Expert | Learners shared with me, Tracings, Feedback, Letters, Contact sheets, Setup links, Practice lab; Privacy, Sign out |
   | Admin | Experts, then every expert view; Privacy, Sign out |
   | Learner | No left bar (item 4) |

   The server still decides: a view the role can't use is not listed,
   and the Worker refuses its calls anyway (decision 0044).
3. **The right Settings panel goes.** What it held moves to views:
   - Student, Sequence and Technique become **Practice settings** for a
     guest, and the **Start a session** form for a guardian or educator.
   - The experts' modes (tracing check, live feedback, lettering
     version, aligned letters, letters font, look, practice screen)
     move to the expert's **Practice lab**, where an expert tries them
     and makes a setup link. They stop showing to everyone (they were
     shown to all on Jim's 2026-12-06 ask, so his expert could find
     them; she now has her own view). A learner still gets them through
     an expert's setup link (decision 0004), and the guardian's session
     form shows which expert setup is applied.
   - Sharing with an expert becomes the guardian's **Sharing** view.
   - The Guardian sign-in becomes **Sign in** in the left bar and the
     chip.
4. **A guardian or educator sets the session up before it starts.**
   **Start a session** picks the learner (their picture), what to
   practice (Letters, Words or Capitals), the sequence, the technique and
   the length (10, 20, 30 or 60 minutes, at most 60 as item 4 already
   caps it), then **Start**.
5. **A learner session is only practice.** No left bar, no settings and
   no level menu: the header shows the learner's picture and name under
   **Learner**, the time left and a **Grown-up** button (a fresh sign-in,
   as item 4 says); the page shows the practice screen, progress dots and
   **Next**. When the time runs out the session ends as it does today.
6. **Guests keep practicing without an account.** Nothing about a guest
   leaves the device (decision 0004), and the guest view is today's app
   with Practice settings moved from the right panel into the left bar.

## Mockups

Drawn in plain HTML for this decision; colors and type are Blue Eel's
today. The built pages follow the design system where Blue Eel has it on.

Guardian, Start a session (tablet, 1280 wide):

![Guardian view with the left bar and the session form](0007/guardian.png)

Learner session:

![Learner session with only the practice screen, timer and Grown-up button](0007/learner.png)

Expert, Learners shared with me:

![Expert view with the experts' pages in the left bar](0007/expert.png)

Admin, Experts:

![Admin view with Experts above the expert views](0007/admin.png)

Guest on a phone, menu open:

![Guest on a phone with the drawer open](0007/phone.png)

## Options considered

- **Views per role in a left bar (chosen).** Each role sees only its
  own pages; matches Jim's ask.
- **Keep one Settings panel, split into tabs.** Less work, but the panel
  still holds every role's controls, and a learner can still open it.
- **Top tabs instead of a left bar.** Fits phones less well with seven
  expert views, and Jim asked for the left bar.

## Cost at scale

No new service, Worker route, storage or vendor: the views reuse the
Worker calls that exist. The role picker keeps the last role in the
device's storage (a word, no personal data).

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | none touched | about 3 threads to build (shell and guest, guardian and learner, expert and admin) |
| 5x projects | $0 | none touched | same, once |
| 100x projects | $0 | none touched | same, once |

## Downsides

- Experts' modes are no longer one tap away for everyone, so an
  experiment a guest could try alone now needs an expert's setup link.
- A person with several roles must switch to see another role's pages.
- The settings panel's e2e tests and the user guide are rewritten with
  the views.

## Follow-up

The build runs as the `blue-eel-views-*` issue files in `sparkhill/issues/`,
one at a time, after the management merge into `/experts` lands:
the shell (chip, left bar, guest views), then guardian and learner, then
expert and admin.
