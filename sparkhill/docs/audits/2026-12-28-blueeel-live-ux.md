# Blue Eel live UX audit, 2026-12-28

- Actor: blueeel
- Audit: live-ux
- Target: sparkhill

## Since last look

Better. All six findings of the [2026-12-19 run](2026-12-19-blueeel-live-ux.md)
are fixed on the live site: setup links fit the screen, nobody reads
"Standard's practice", `llms.txt` is current, the expert views have
landmarks and headings, touch targets are 44 px with a skip link, and
there is one sign-in.

Guardian, teacher, class, sharing and admin screens are new since then.
Their main paths all work from start to end. The problems are at the
edges: what happens after a grown-up unlocks a session, when a child
presses Back, and when someone types something unexpected.

## Scope

The live front end at `blue-eel.jimhillr.com`, commit `41ec3570`. Nothing
under `sparkhill/`, `design_system/`, `auth_sdk/`, `access/` or
`feedback/` changed between it and `main` at `0aa604d`, so every finding
holds on `main`.

Calls to `api.blue-eel.jimhillr.com` were answered by the real Worker
running locally, and sign-in by the repo's test tenant, so no real
account or data was touched. Walked in Chromium on a Pixel 5 size and at
1280 px:

- a guardian: set up, session, tracing, unlock, sharing, data, a second
  guardian's invitation;
- a teacher: set up, program, school, class, a class learner's three
  pictures and practice;
- an expert: ask to join, agreement, every view;
- an admin: every view, including Personas.

Then again at 320, 360 and 375 px, with odd input, with locked addresses,
and with the time running out. axe ran on every screen. No page error,
one `h1` on every page, and no sideways scroll at 393 px or 1280 px.

## Findings

1. **Grown-up signs the adult in only halfway.** After it, Your account
   says "Sign in first", and its button loops back to the home page (tried
   twice). Add a role and the home page offer a free account to someone
   who just signed in. Both the guardian and the teacher hit it. Fixed the same day by [pull request 2361](https://github.com/jimhillr/monorepo/pull/2361).
2. **Back during a session strands the learner.** Three presses open three
   grown-ups' pages, none with a way back to the letters. Fixed with this report's pull request: a learner's Back now opens their practice.
3. **A long nickname makes practice slide sideways, and the time left is
   hard to read.** "Christopher" needs 388 px on a 360 px phone. The time
   left has 3.9 to 1 contrast and needs 4.5; it was the only serious axe
   result, on every learner session screen. To-do:
   [header fits and reads](../../issues/blue-eel-learner-header-fits-and-reads.md).
4. **A child who taps the wrong pictures reads an error meant for
   programmers.** To-do:
   [a learner's words](../../issues/blue-eel-wrong-pictures-in-a-learners-words.md).
5. **A sequence Blue Eel can't use is dropped without a word.** "3, é"
   started the whole course at b. To-do:
   [say what was left out](../../issues/blue-eel-sequence-says-what-it-left-out.md).
6. **A mistyped birth year reads like a refusal.** "84" and "2084" both
   gave it. To-do:
   [say to check the year](../../issues/blue-eel-mistyped-birth-year-says-so.md).
7. **My class hides the daily job.** About 5,600 px on a phone with three
   learners, with practice below the programs. To-do:
   [practice first](../../issues/blue-eel-my-class-starts-with-practice.md).
8. **A second guardian's invitation doesn't name the learner**, and has no
   copy button. To-do:
   [name the learner](../../issues/blue-eel-invitation-names-the-learner.md).
9. **Personas' buttons look like plain text** (admins and testers only).
   To-do:
   [look like buttons](../../issues/blue-eel-personas-buttons-look-like-buttons.md).

## Smaller notes

- First setup is about 6,700 px on a phone, because the full notice sits
  between the birth year and Agree and continue. Teachers get theirs
  folded. Changing it needs care, since the notice is what they agree to.
- A teacher signs in again before each next learner. The user guide says
  so; whether it should stay is a question for Jim.
- "Click start when you are ready to begin." is shown on touch screens.
- My learners keeps showing Set up your family until Go to My learners is
  pressed.
- Help is one page of about 53,000 px on a phone, and shows a guardian
  the experts' guide too.
- Two regions on Sharing have the same name (axe, moderate).
- Dates read "2026-12-28" on Data and "Dec 28, 2026" elsewhere.
- Long names break in the middle of a word on class picture cards.
- The admin view is called Experts in the bar and "People and access" on
  the page.

## Already tracked

- Two looks:
  [design system by default](../../issues/blue-eel-design-system-default.md).
- A paused learner's tablet:
  [grown-up on it](../../issues/blue-eel-grown-up-on-a-paused-learners-tablet.md).
- An account that answered as a child:
  [to-do](../../issues/blue-eel-account-that-answered-as-a-child.md).
- The Ask panel:
  [nobody can reach it](../../issues/blue-eel-ask-panel-nobody-can-reach.md).
- [Pinch zoom](../../issues/blue-eel-pinch-zoom-off-the-writing-area.md),
  [focus on a new page](../../issues/blue-eel-new-page-takes-focus.md) and
  the [landing page's words](../../issues/blue-eel-landing-says-who-it-is-for.md)
  come from the 2026-12-24 runs, harvested together with this one.

## Not checked

- A real phone or tablet, Safari, Firefox and a screen reader.
- The admin's Support and People's feedback lists with anything in them:
  they ask the live Worker, which rightly refused the test sign-in.
- Deleting an account at Auth0, and sending a help request or feedback.
- Speed (the performance run of 2026-12-24 has it), the design system
  look, the native apps and the Bevy screen.
- Spark Hill's own website.
