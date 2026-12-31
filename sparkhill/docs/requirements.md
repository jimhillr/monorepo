# Sparkhill requirements

What sparkhill promises its users. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

SPRK-001 to SPRK-018 cover **Blue Eel** (`blue_eel`, deployed by
`blue_eel_manage_worker` to <https://blue-eel.jimhillr.com>), the letter and word
tracing app that helps learners, including children with dyslexia, learn
to write. Jim made it top priority on 2026-11-27, with the goal of parity
with the live app at <https://blue.eel.education>. SPRK-019 to SPRK-023
cover the **Spark Hill website** (`website`, deployed by `cloudflare` to
<https://sparkhill.jimhillr.com>), the public page for Spark Hill's reading
tutoring. An agent drafted those on 2026-12-22 from the site, its README
and its e2e tests. SPRK-024 to SPRK-026 and
SPRK-029 to SPRK-038 are Blue Eel again: its questions for the experts,
their notes on the practice, the page a new expert starts on, deleting an
account, what is new since each expert last looked, how often each tracing
check agrees with them, agents reading what the experts wrote, what a
guardian controls about their learners, what an educator may do with
a child shared with them, how the native app matches the website, how a
grown-up signs in, a guardian's timed learner session, and the
admin's flags and personas.

Drafted by an agent on 2026-11-27 from the web app's README, the "Blue Eel
parity" epic in [issues/README.md](../issues/README.md), the parity PRs
(#709, #762, #767) and the threat model. When these were drafted
cloud sandboxes couldn't load blue.eel.education, so "like the live app"
meant what its page head and public pattern data showed. Sandboxes can
load it since 2026-11-27; the gaps that turned up are in
[issues/README.md](../issues/README.md).

## SPRK-001: A learner can start practising straight away

- Priority: must
- Why: The learner is often a child; the first screen must get them
  tracing with no account, no setup and nothing to read.
- Accept: the home page is a landing page
  ([decision 0008](decisions/0008-journeys-by-actor.md) item 1): it shows
  "Blue Eel", "Writing made simple!", one or two sentences on who the app
  is for and what it does, and a letter on the guide lines, and its first
  button is **Try a letter**, which opens the letter level and shows its first
  letter, b, being written at once, with no other button to press;
  on a device whose learner has practiced it is **Carry on** with the level
  reached instead (SPRK-005). No sign-in or download is needed; what an
  account adds for grown-ups sits below the button and never stands in
  the way. The learner's name is optional, in Practice settings
  (SPRK-010).

## SPRK-002: Every letter is shown being written before the learner tries it

- Priority: must
- Why: Learners copy the stroke order and direction they are shown, so
  the demonstration must draw each letter the way Blue Eel teaches it.
- Accept: every lowercase letter, capital and practice word has a
  demonstration which, with the Tracing technique (the default, see
  SPRK-009), is drawn stroke by stroke, at an even speed, from Blue Eel's
  letter shapes (which began as the live app's own recorded patterns) on
  the four writing guide lines (cap, mean, base and beard), in Blue Eel's
  colours; the letter shapes ship with the app, so a demonstration never
  waits on another site.

## SPRK-003: A tracing is checked fairly

- Priority: must
- Why: A learner who traces the letter right must be told so even with a
  wobbly finger, and one who draws something else must not be, or the
  practice teaches nothing.
- Accept: a tracing that follows the letter's strokes on the right guide
  lines passes ("Great job!") wherever it sits across the canvas, at any
  canvas size and with a shaky hand; another letter, a stroke drawn
  backwards, a missing or extra stroke, or a letter too small or on the
  wrong lines fails ("Try again!"); no letter passes as another; after 3
  misses the next letter comes up and the missed one returns later.

## SPRK-004: Learners move from letters to words to capitals

- Priority: must
- Why: The course builds up from a few easy letters, and a learner should
  only move on once they have them.
- Accept: letters come in Blue Eel's groups, starting b, c, d, f; a new
  group opens only once the open letters are traced right first time 3
  times each; misses alone never end a level; when a level ends with
  Tracing, "Go" starts it again with Pattern, and after Pattern with
  Freeform (SPRK-009); when it ends with Freeform, "Go" opens the next
  one, back with Tracing: letters, then words, then capitals, then the
  congratulations page, whose "Start Over" goes home. When a new group
  opens, up to 8 letters already learned come back with it for review,
  oldest first, and leave again after one tracing right first time; once
  every group is open nothing comes back, so the level ends.

## SPRK-005: Each learner's progress is kept on their device

- Priority: must
- Why: Practice happens a few minutes at a time, often with several
  children sharing one tablet, so each must carry on where they left off.
- Accept: progress is saved after every tracing under the name typed as
  Student in the settings panel, or as this device's practice when blank; a reload or a
  later visit carries on where that learner was; another name starts
  afresh; the settings panel remembers the last name; practising a
  sequence (SPRK-008) keeps its own progress, apart from the whole
  level's.

## SPRK-006: Nothing a learner types or draws leaves their device unless a grown-up shares it

- Priority: must
- Why: The learners are children. One who practices on their own needs no
  account and sends nothing, so there is nothing about them to protect or
  lose. Since grown-ups can sign in
  ([decision 0006](decisions/0006-guardian-learner-expert-rights.md)),
  this also names each thing that does leave the device, so that nothing
  else can.
- Accept: a learner never signs in. For one practicing on their own, the
  name typed as Student, the Sequence, the settings, the progress and the
  tracings stay on the device, and the app asks nothing of any site but
  its own, with no name, progress or tracing in any request. Only these
  leave the device:
  - what a grown-up reads and sends from Help, to the app's own origin
    (SPRK-011);
  - what a grown-up signs in for or opens an invitation for, to Blue Eel's
    API Worker. About a learner, that is only what
    [the learner notice](privacy/learner-notice.toml) lists, such as the
    nickname and picture their guardian picks, never the name typed as
    Student and never practice (SPRK-033);
  - practice a guardian shares (SPRK-017): while a share is live, each
    finished tracing of the course in that guardian's learner session, by
    the learner's ID, never a name;
  - practice with an educator (SPRK-034): while a guardian shares a learner
    with them for it, in a session that educator starts, which
    letter or word each finished tracing was and whether it passed, by the
    learner's ID, never the drawing and never a name;
  - that a page opened, or on a signed-in adult's page that it broke, to
    the app's own origin and never during a learner's session (SPRK-039).

  The security headers let the page connect only to its own origin, the
  API Worker (`api.blue-eel.jimhillr.com`) and the sign-in at
  `account.jimhillr.com`, which only a grown-up signing in uses. Blue Eel
  sets no cookie (the sign-in keeps its own for the grown-up), runs no
  third-party script and uses no outside analytics, not even Cloudflare Web
  Analytics, which could be added as a beacon script (the `infra` stack
  leaves it off).

## SPRK-007: Blue Eel works and installs like an app on a phone or tablet

- Priority: should
- Why: Learners trace with a finger on a tablet or phone, as on the live
  app, and come back to it from the home screen.
- Accept: every page can be pinch-zoomed (WCAG 1.4.4), but a finger on the
  writing area draws and never zooms: at normal size no pinch, stray second
  finger or double tap there does; on a page already zoomed in, one finger
  still draws there and two fingers can zoom back out, so nobody gets stuck
  (Jim, 2026-12-30: "Allow zoom"); it has the live app's title, description and theme colour; it
  links a web app manifest named "Blue Eel", with icons that load, that
  opens in its own window with no browser bars (`display: standalone`);
  it can be added to an iPhone's or Android phone's home screen.

## SPRK-008: A few letters or words can be practised on their own

- Priority: could
- Why: A teacher or parent can focus a session on the letters a learner
  finds hard.
- Accept: a link such as `/letter?practice=b,d`, `/word?practice=hi` or
  `/capital?practice=T` practises only those, in that order, as one group,
  ignoring anything that has no pattern; such a session never changes the
  learner's saved progress. The settings panel's Sequence, such as
  `d, f, fun`, does the same and is kept on the device: its single
  lowercase letters on the letter level, its capitals on the capital
  level and its longer entries on the word level; a level it leaves out
  has its own groups. As a sequence is typed, the form names each entry
  that won't be practiced, and it doesn't go on with a sequence that
  would leave nothing to practice.

## SPRK-009: A learner can practise with less help

- Priority: should
- Why: As on the live app, a learner who can trace a letter moves on to
  writing it from its start and end dots, then from memory, which is how
  they learn to write it alone.
- Accept: a Technique picker in the settings panel, and a link with
  `?tech=Tracing`, `?tech=Pattern` or `?tech=Freeform`, chooses how
  letters are shown: Tracing animates every stroke; Pattern shows only
  each stroke's start and end dots, which stay while the learner draws;
  Freeform shows nothing. After Tracing, as after Pattern, the learner
  draws between the start and end dots, and a small "Hide dots" button
  lets them try the letter freeform instead (the domain expert, Jim
  2026-12-08). Tracing is the default, the choice is kept on the device,
  and a letter written right passes with any technique.

## SPRK-010: The practice levels and settings are where learners and teachers look for them

- Priority: should
- Why: Learners and teachers who know the live app find each level in its
  left menu and set the student, what to practice and how in its settings,
  so Blue Eel keeps them where they are used to
  ([decision 0007](decisions/0007-views-by-role.md)).
- Accept: a left bar lists Letter Practice, Word Practice and Capital
  Practice, marks the one that is open, and lists **Practice settings**.
  On a wide screen it is always there, with no menu button; on a narrow one
  a **Menu** button at the top left opens it as a drawer, which Escape or a
  tap outside closes. Practice settings is a page of its own (`/settings`)
  with Student, Sequence and Technique, which Save keeps on the device and
  which starts the open level again with them. A link to another page moves
  keyboard focus to that page and shows it from its top. It has no Upload
  Practice switch, since nothing leaves the device (SPRK-006). During a
  learner session neither the bar nor the settings are there (SPRK-037).

## SPRK-011: A grown-up can get help, ask for support and send feedback

- Priority: should
- Why: Families and teachers need a way to ask about Blue Eel and to say
  what works, and SPRK-006 rules out collecting an email, a name or any
  tracking to do it (the
  [user feedback plan](../../standards/docs/plans/2026-11-user-feedback.md),
  phase 6).
- Accept: the practice menu has **Help**, **Ask for help** and **Send
  feedback**. Each form sends nothing until Send is pressed and exactly one
  request when it is (FDBK-001); what it sends is the preview it shows
  (FDBK-002): the topic or subject picked, what was typed (emails and phone
  numbers removed), the path of the page it was opened from without its
  query, and the build, and never a learner's name, progress or tracing; it
  goes only to Blue Eel's own origin (FDBK-004), whose Worker keeps it in
  Blue Eel's own database. Ask for help gives a private link
  (`/support/<id>#<secret>`) where the answer appears and the grown-up can
  reply, and lists the links this browser keeps (FDBK-010). The forms
  pass axe, work with the keyboard alone and fit a 360 px wide screen
  (FDBK-008). Only Blue Eel's admin reads what was sent and answers, on
  the Support and People's feedback pages.

## SPRK-012: Blue Eel says what to change

- Priority: should
- Why: "Try again!" tells a learner that a letter was wrong but not what
  to do about it; naming the one thing to change (a stroke backwards, a
  line missing) helps them get it right next time.
- Accept: with the `curves` or `compare` check (the experts' choices of
  the `tracing-check` mode), a missed tracing that gets another try shows
  one short line, at most six words, for its most useful reason in place
  of "Try again!": a missing or extra stroke, then order, direction, where
  a stroke starts, shape, size and place on the lines. The default check
  still says "Try again!" until the domain experts agree on the words.
  With the `live-feedback` mode on (off by default), ink drawn farther
  from the letter than the `curves` check's leash turns orange and thin
  as the learner draws it, and ink drawn the wrong way along the letter
  (every stroke point near the pen heads more than 120 degrees away)
  turns purple and dashed.

## SPRK-013: Blue Eel is quick on a mid-range phone

- Priority: should
- Why: Learners use school tablets and family phones on slow networks,
  and a child who waits on a blank page or a slow answer gives up. A
  requirement with numbers lets the performance budgets hold it
  (PERF-601).
- Accept: on a mid-range phone (Lighthouse's mobile settings: 4x CPU
  slowdown, 1.6 Mbps and 150 ms round trips), the first page's content
  paints within 2.5 s of opening it (largest contentful paint, WEB-303);
  a first visit downloads at most 600 KB of JavaScript and wasm,
  compressed; a tracing is answered within 150 ms of tapping ✓ (300 ms
  on the slow phone); and with live feedback on (SPRK-012), the slow
  phone judges 95% of pen moves on a long word within 4 ms. New budgets
  warn for a week before they fail (PERF-603).

## SPRK-014: A wrong address and the version are shown as on the live app

- Priority: should
- Why: A mistyped or old link should tell a child they took a wrong turn
  and take them home, not show a blank page; and the version at the foot
  of the menu lets a teacher or Jim say which Blue Eel they saw when they
  report a problem.
- Accept: an address the app has no page for shows the live app's
  wrong-page screen ("Sorry, you appear to have turned to the wrong
  page...", "(404)" and a sad face) and its "Go back" goes home, and the
  deployed site answers that address with a 404 status (WEB-106); the foot
  of the practice menu shows the app's version (`v` and three numbers) and
  the copyright line every jimhillr site has
  ([copyright](../../standards/docs/copyright.md)), which the home, Help and
  Privacy pages show at their foot where the menu is closed.

## SPRK-015: Only Blue Eel's admin and its domain experts can use the experts' pages

- Priority: must
- Why: The experts' pages, inside Blue Eel at `/experts`
  ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md)),
  are where Blue Eel's lettering is judged and, later, its defaults set;
  anyone with a jimhillr account can sign in, so signing in must not be
  enough (sparkhill decision 0002: Auth0 says who someone is, Blue Eel's
  own schema says what they may do).
- Accept: the experts' pages show the letters only to someone the API
  Worker has checked holds `tune` on `blue_eel:main` in
  `authz/schema.zed` (the admin, or a domain expert the admin appointed).
  Anyone else signed in sees **Ask to join**, anyone signed out sees what
  the page is for and a way to sign in, and any answer from the server but
  an expert's lets nobody in. Asking to join takes a note of up to 500
  characters on who they are; their page then says **Waiting**, and the
  admin reads the note beside the request and approves or declines it. An
  approved expert accepts the expert agreement before they see anything
  about a learner; a declined one sees **Not this time** for 30 days and
  may ask again. Only the admin appoints or removes anyone. The admin's
  flags and the personas are SPRK-038.

## SPRK-016: Experts see every letter at its lettering version

- Priority: must
- Why: Jim, 2026-12-06: "Every change to curves or lettering should have
  a lettering version on it so we can use that version to provide
  feedback", with visibility for the domain experts.
- Accept: the experts' **Lettering** page shows all 52 letters of each
  lettering version (aligned to the guide lines or not), drawn from the
  same letter files Blue Eel draws, each stroke in writing order and
  direction with its number, start dot and end arrow, beside the same
  letter in the other versions; it names the version it shows and lists
  every version with its date and what changed, and **Contact sheets**
  shows each version's sheet.

## SPRK-017: A guardian chooses which expert sees a learner's practice

- Priority: must
- Why: Jim, 2026-12-13: "every user gives experts permission to see
  their data explicitly in settings somewhere in the main app ... the
  user puts in the expert's email and it gives her access." He chose
  progress and drawings. Learners are children without accounts, so the
  choice is a guardian's, stated plainly and easy to undo (sparkhill
  decision 0002 item 11). Decision 0006 item 5 (rights phase 3) made it
  a grant a signed-in guardian approves; decision 0005's device-keyed
  sharing was retired on 2026-12-22.
- Accept: no expert sees anything about a learner until a guardian,
  signed in, approves a share for that one learner and one appointed
  domain expert past the expert agreement, after reading what sharing
  keeps, and the expert confirms it by uploading the consent form the
  guardian signed (Jim, 2026-12-21). A guardian shares and answers
  under Sharing, in their own account; Blue Eel's settings, under "Share
  with an expert", only say so, and ask for and share nothing. Any other
  email is refused. A share lasts 90 days, and a guardian or the expert ends it at
  once; every request, approval, opening and end is in the learner's
  history. A live share receives only what it carries (progress,
  drawings) of the learner's practice in the guardian's learner
  sessions from when it went live, never earlier. The expert sees the
  nickname and picture the guardian gave the learner, as the consent form
  says, but never the name typed as Student on the device, which stays
  there; and that practice is deleted with the share. Sharing
  stays off (`LEARNER_SHARING`) until Jim turns it on; the lawyer review
  (HUM-EQXE) is pending, not blocking.

## SPRK-029: A grown-up can delete their account and change their mind

- Priority: must
- Why: Jim, 2026-12-23: account and data deletes are one click in the
  app, with no manual process, hidden for 90 days and then erased
  ([risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md)).
- Accept: every signed-in adult has **Delete my account** and **Delete
  only my Blue Eel data** on Your account, linked from the header's menu
  and the privacy page. A deleted account opens nothing but **Keep my
  account** and **Erase now instead** for 90 days; keeping it brings back
  the adult's own things. Every adult, not only a guardian, can save a copy
  of what Blue Eel keeps about them on the same page, and both confirm
  screens offer it first. A learner only they looked after, and a share they
  approved or held are erased at once,
  and the confirm screen says so first. A database restore brings none of
  it back.

## SPRK-033: A guardian controls what Blue Eel keeps about their learners

- Priority: must
- Why: learners are children without accounts, so the adult who looks
  after them holds every right over their data (Jim, 2026-12-13:
  "learners do belong to guardians"). These are the most serious promises
  Blue Eel makes to a family
  ([decision 0006](decisions/0006-guardian-learner-expert-rights.md)).
- Accept: only an adult becomes a guardian: with a verified email, in a
  country [consent.toml](../authz/consent.toml) lists, after reading the
  notice and answering the year of birth, which is never kept. The year is
  asked before the sign-up form, or the first time an account made
  elsewhere is used here. Someone under 18 is turned away for that day,
  with no hint which year passes, and nothing about them is sent or kept.
  A guardian adds at most ten learners, each a nickname and a
  picture, and sees only their own. A learner has at most two guardians;
  the second joins only by the first one's invite, and after five wrong
  codes in an hour even the right one waits. On **Data** a guardian sees
  everything kept about a learner, saves a copy, corrects the nickname and
  picture, pauses the learner, which ends a running session, and deletes
  the learner at once (SPRK-029 is deleting the account). An
  account nobody opens for three years is deleted with the learners only
  that guardian looks after, at least 90 days after an email that really
  went out (Jim, 2026-12-30). Signing in, a learner session the guardian
  starts, or one an educator starts for such a learner, starts the three
  years again. While guardian emails
  are off, or while their email can't be looked up, it is kept. Every change is in a history nobody can
  edit, which holds no nickname and is kept three years. The notice, on
  My learners and the privacy page, says in plain words everything Blue Eel keeps, and a guardian who
  agreed to an older one agrees again before anything new is kept, but
  never to use the rights above. Practice a family did as guests comes
  over to a learner on the device only. The lawyer review (HUM-EQXE) of
  consent and the notice's wording is pending, not blocking.

## SPRK-034: A child is an educator's student only as their parent's own learner, shared by the parent

- Priority: must
- Why: Jim, 2026-12-30: "the flow is always parents make account, parents
  make child profile, parents share profiles with educator", and "blue eel
  is one educator to one student. Each student has an individualized
  program." A child's parent, never a teacher, decides what is kept about
  them and who sees it
  ([decision 0006](decisions/0006-guardian-learner-expert-rights.md)
  item 10).
- Accept: there are no schools and no classes. An educator can't type a
  child in: with a verified email and sharing on for them, they invite one
  family at a time, by a link that works once within 14 days. The guardian
  who opens it reads what the educator will see and do, picks one of their
  own learners and approves; nobody else shares a learner. It is a share
  like any other (SPRK-017): nothing reaches the educator before the signed
  consent form, it ends by itself after the next 31 July, and the guardian
  stops it at any time. A learner can have several educators and an
  educator several learners. Each educator sets a program of their own for
  each learner, which changes neither another educator's nor the family's
  and goes when their share ends; the guardian sees every one of them and
  picks which one a session at home is on. If the share says so, the
  educator starts the learner's timed practice on their own tablet, on
  their program, and sees how they are doing. From that practice only the
  letter or word, whether the try passed and when are kept, for that
  educator: never a drawing. A paused learner starts nothing. The guardian
  keeps every right in SPRK-033, and sees on **Data** that practice and
  each time the educator opened it. Another educator sees and changes
  nothing. Stopping, and deleting the educator's account, end the share and
  what the educator saw, and never delete a learner; a database restore
  brings none of it back. The words before an educator stops say that
  tablets keep their copy until it is cleared there. The history names
  nobody.

## SPRK-035: The native app works like the website

- Priority: must
- Why: Jim, 2026-12-29: "The native app should work exactly like the
  webapp. It should be basically the same code. Only minor changes for
  platform reasons." A family or teacher who knows one knows the other, and
  a fix or a privacy promise reaches both.
- Accept: the app has every page and feature of the website, for learners,
  guardians, educators, experts and the admin, behind the same flags, built
  from the same code. It differs only where
  [decision 0009](decisions/0009-native-apps.md#what-differs-and-why) lists
  a platform reason. Every other Blue Eel requirement holds in it too: a
  learner practicing without an account sends nothing (SPRK-006), and in
  the app that practice, Practice settings, Help and Privacy need no
  connection, from the first time it opens.

## SPRK-036: A grown-up can make an account and sign in

- Priority: must
- Why: Everything a guardian, an educator or an expert does starts with one
  account and one sign-in
  ([decision 0008](decisions/0008-journeys-by-actor.md) items 2 and 3).
  From 2026-12-22 until PR 2000 nobody could sign in to anything, and no
  requirement said they must.
- Accept: **Sign in or create an account** opens the sign-in page at
  `account.jimhillr.com` with its email box, not an error, from the build
  people use, and comes back to the page it was pressed on. Nobody is sent
  there without pressing it
  ([standards decision 0051](../../standards/docs/decisions/0051-no-automatic-sign-in-redirect.md)).
  A new account picks what brings them: a parent or guardian, a teacher, or
  an expert. When a sign-in stops, the page says which of these it was and
  what to do: the account is blocked, the email isn't confirmed yet, the
  sign-in began in another tab, or nothing answered. It never shows words
  written into the address. After a reload the page says the grown-up was
  signed out, with one button back. Signing out leaves nothing of theirs on
  the screen, even with the Back button. A learner never signs in
  (SPRK-006).

## SPRK-037: A guardian hands a shared tablet to a learner for a set time

- Priority: must
- Why: Jim, 2026-12-13: "A guardian should sign in and then approve
  learners access for a set amount of time." The tablet is in a child's
  hands with an adult's account behind it, so the time has to end and the
  adult's pages have to stay shut
  ([decision 0006](decisions/0006-guardian-learner-expert-rights.md)
  item 4, [decision 0007](decisions/0007-views-by-role.md) items 4 and 5).
- Accept: a guardian signs in, picks one of their learners, what to
  practice and how long (15, 30, 45 or 60 minutes), and presses Start. Until
  the time is up the tablet shows only practice, with the learner's
  nickname and picture and the time left: no left bar, no settings and no
  page of the guardian's, not after a reload, with the Back button or by
  typing an address. **Grown-up** asks for a sign-in again, and only one of
  that learner's guardians gets in. When the time is up, or the guardian
  ends it early, the guardian is signed out too, and the tablet's own
  Practice settings are as they were. A learner paused or deleted on another
  device stops practicing on this one within a few minutes; a tablet that
  loses its connection keeps the session to its end. Two learners on one
  tablet each keep their own progress.

## SPRK-038: Only the admin turns features on, and a persona shows only made-up people

- Priority: must
- Why: A flag can open sharing, so whoever sets it decides who reaches a
  child's data. A persona lets the admin see Blue Eel as someone else,
  which must never be a way to see a real family ([auth_sdk decision 0007]
  (../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)).
- Accept: only the admin sees or changes **Flags**; each change names who
  made it and why, in a history. A feature that is off stays off when the
  flags can't be read. Only the admin, and a tester the admin appointed,
  starts a **Persona** (a guardian, a learner, a domain expert or an
  educator), and a banner with **Stop** is on every page while one is on. It
  reads and writes only the sample family and the tester's own sample
  account: never a real person's row, and nobody real sees a sample one. It
  never adds a permission the tester lacks, never gives or changes consent
  or a share, never deletes an account, and never starts while a real
  learner session runs. What a persona left goes with the tester's account.

## SPRK-018: Search engines and agents can read every page

- Priority: should
- Why: Parents and teachers find Blue Eel by searching, and more of them
  ask an agent; a page whose words appear only after its 1 MB wasm runs
  reads as blank to many crawlers (WEB-201). Jim, 2026-12-05: user-facing
  pages are prerendered at build time.
- Accept: the HTML each address answers, before any script runs, holds
  that page's own title and description and its words: the header, and
  the home page's heading and main button (Try a letter), a practice page's Welcome card,
  or the wrong-page screen; the deployed site answers `robots.txt`
  (training crawlers blocked, the sitemap named), `sitemap.xml` and
  `llms.txt` with 200 (WEB-105, WEB-202, WEB-206).

## SPRK-019: A family can see what Spark Hill offers and who teaches

- Priority: must
- Why: The website is how a parent or teacher who hears of Spark Hill
  checks it out before getting in touch: what the tutoring is, who
  teaches it and how it works, on whatever phone or computer they have.
- Accept: <https://sparkhill.jimhillr.com> opens the home page
  (`/en-US/`), titled "Spark Hill - Reading Instruction" with a
  description for search results and link previews; it shows "Everyone
  deserves to read" and the sections What we do, Who we are, How we do it
  and Testimonials, and those words are in the HTML before any script
  runs. It loads with no errors, its images, fonts and stylesheets load,
  the app takes over the page without changing it, and nothing scrolls
  sideways on a phone.

## SPRK-020: A family can get in touch from any page

- Priority: must
- Why: The site has no server and no form, so its one job after
  explaining Spark Hill is to send a family somewhere that takes
  messages; a dead or missing Contact Us loses them.
- Accept: Contact Us shows in the header at desktop and phone widths and
  again at the foot of the home page, and the wrong-page screen links to
  it too. Each goes to Spark Hill's Nextdoor page
  (<https://nextdoor.com/pages/private-reading-tutor-oceanside-ca/>),
  where families can message and read reviews, in a new tab that can't
  reach back into the site.

## SPRK-021: A section link lands on its section

- Priority: should
- Why: The header's What we do, Who we are and How we do it links, and
  shared links such as `/en-US/#how-we-do-it`, should show that section,
  not leave the reader partway down the page.
- Accept: on a desktop, each header link scrolls its section to the top
  of the window, keeps the page styled while it does, and puts the
  section in the address; a link opened directly lands its section at the
  top, even after the app replaces the exported page. On a phone the
  header shows only the name and Contact Us.

## SPRK-022: A wrong address says so and leads home

- Priority: should
- Why: An old or mistyped link should tell the visitor it went wrong and
  take them home, not quietly show the home page, which also tells search
  engines the address is real (WEB-106).
- Accept: an address the site has no page for, at the root or under
  `/en-US/`, answers with status 404 and a page titled "Page not found"
  whose "Go to the home page" link goes home.

## SPRK-023: The website keeps its visitors' browsers safe

- Priority: must
- Why: Visitors are parents, often on their phones; the site must not be
  framed by another site, load scripts from anywhere it didn't choose, or
  ask for the camera, microphone or location it never uses.
- Accept: every page is served over HTTPS with Strict-Transport-Security,
  a Content-Security-Policy that allows only the site's own files (and
  Cloudflare Web Analytics) and no framing (`frame-ancestors 'none'`),
  `X-Content-Type-Options: nosniff`, a Referrer-Policy, a
  Permissions-Policy that turns off camera, microphone, location, payment
  and USB, and `Cross-Origin-Opener-Policy: same-origin`.

## SPRK-024: Blue Eel's experts can answer what Blue Eel asks them

- Priority: should
- Why: Jim, 2026-12-22, on holding the Bevy experiment: "We leave it
  until we get real feedback from our experts." Several to-dos wait on
  the experts (the feedback hints, the letter shapes, the default look),
  and until now nothing told an expert what Blue Eel needed from them
  (expert feedback phase 1, [issues/README.md](../issues/README.md#expert-feedback)).
- Accept: the questions are written in the repo
  (`docs/expert-questions.toml`), each tied to the to-do it unblocks, and
  compiled into the API Worker, so the live app can't add one. Signed in,
  an expert or the admin finds **Questions** in the experts' left
  bar: each open question opens what it is about (the Practice lab set up
  with its choices, or Letters at its version) and takes an answer, a
  choice it offers and at most 1,000 characters, which everyone on the
  experts' pages sees with replies. Only the admin closes a question, with
  an outcome in their own words, and reopens it; a closed one takes no
  new answers. Nobody else reads or writes any of it, answers stay in Blue
  Eel's own database, and every change is in the append-only history.

## SPRK-025: An expert can leave a note on what they just practised

- Priority: should
- Why: most of what the waiting to-dos need from the experts is how
  practice feels (the check, feedback while drawing, the hints, the look),
  and an expert who tried those in the Practice lab had nowhere to say
  what they found (expert feedback phase 2,
  [issues/README.md](../issues/README.md#expert-feedback)).
- Accept: on a practice page opened from the Practice lab with **Save and
  try it**, a signed-in expert or the admin finds **Note on this
  practice**. The box shows everything sent beside their words before it
  is sent: the lab's choices, the lettering version, the letter or course
  word on screen, the screen's width band and touch, pen or mouse. The
  tracing, a learner's name or progress, and a word someone typed are
  never sent, and the button is never there while a learner session is
  open. The note can go as an answer to an open question instead.
  Practice notes are on **Feedback**, which filters by letters and
  practice, with the same replies, states and append-only history as a
  letter note.

## SPRK-026: A new expert sees what Blue Eel needs from them, and how far they have got

- Priority: should
- Why: the experts' pages are eight views, and nothing told a new expert
  where to begin or which three things the waiting to-dos need from them
  (expert feedback phase 3,
  [issues/README.md](../issues/README.md#expert-feedback)).
- Accept: after **I agree**, and at each sign-in until they hide it, an
  expert opens on **Start here**, first in their left bar. It has three
  steps: answer the open questions, look over the letters at the newest
  version and leave notes, and save and upload labeled tracings, about 10
  a letter. Each says **To do**, **Started** or **Done** with a count of
  what this expert sent, the same on every device, and opens the view it
  is about. An expert sees only their own counts, and nobody but an
  expert or the admin gets any. Hiding it is kept on the device, with
  nothing about who hid it, and its address still opens it.

## SPRK-030: Experts and the admin see what is new since they last looked

- Priority: should
- Why: an answer, a reply or an outcome sat unseen until someone happened
  to open the right page (expert feedback phase 3,
  [issues/README.md](../issues/README.md#expert-feedback)).
- Accept: the left bar says how many questions and notes have something new
  since this person last opened **Questions** and **Feedback**, and the
  lists mark what it is. Opening a view clears its count; a reload or a new
  sign-in on any device keeps the marks for that visit. A person's own words
  are never new to them. The admin's pages say how many new answers and
  notes wait. Their **Inbox** counts the answers and notes they haven't
  replied to and the feedback that came in since they last opened it, and a
  daily check says when a question has had no expert's answer for 14 days
  or an expert has waited 7 days for the admin. That check's address is
  public, and answers only yes or no. Nobody sees another person's counts, only an expert past the
  agreement and the admin get any, and nothing leaves the app: no email and
  no push. Blue Eel keeps when each person last opened each view, and
  deletes it when the admin removes them as an expert.

## SPRK-031: Experts and the admin see how often each tracing check agrees with the experts

- Priority: should
- Why: experts label tracings right or wrong so the new check can be judged
  against today's, but the uploads changed no number, so the default check
  couldn't be decided from them
  ([issues/README.md](../issues/README.md#expert-feedback)).
- Accept: **Tracings** counts every uploaded tracing, by letter and
  lettering version: how many are labeled right and wrong and, for each
  check, how many it agrees with, its wrong passes and its wrong misses. An
  upload counts at once. It says which letters have enough: 10 tracings,
  some right and some wrong. Only an expert past the agreement and the admin
  get the counts, which never hold a recording, a file or who sent one. When
  a check changes, the tracings are scored again by the new one.

## SPRK-032: An agent reads the experts' feedback only when the admin lets it, and never learns who wrote it

- Priority: must
- Why: what the experts say has to reach the to-dos that wait on it
  (expert feedback phase 4, [issues/README.md](../issues/README.md#expert-feedback)),
  and Blue Eel's data stays in Blue Eel (Jim, 2026-12-15).
- Accept: an agent asks and gets a link; signed in, the admin sees on
  **Agent access** why it asks and exactly what it would read, and
  approves, denies or ends it. Approved, the agent reads the notes on
  letters and practice, the answers with their question's id, and closed
  questions' outcomes for one hour, and can change nothing. Each expert is
  a label such as `expert-1` and the admin is `admin`: no name, email or
  account ID, nothing about a learner and no uploaded tracing is in any
  answer. Nobody but the admin opens the page. The experts' guide, the
  privacy page and the expert agreement say so.

## SPRK-039: Blue Eel counts its use without following anyone, and never counts a learner's session

- Priority: must
- Why: we need to know how many people use Blue Eel, to estimate its cost,
  and when a grown-up's page breaks, but children use it (Jim, 2026-12-30:
  "we should err on the side of caution for children";
  [decision 0010](decisions/0010-count-use-without-tracking.md)).
- Accept: a page that opens, signed in or not, sends one yes or no to its
  own origin: whether it starts a visit. The server keeps two numbers a
  day, visitors and visits, and no address, ID or browser name. While an
  adult is signed in and no learner's session is running, a page that
  breaks sends its name, the line of code and the version, never what the
  error said; the server refuses anything else, and keeps counts for 90
  days. During a learner's session, paused ones included, neither is sent.
  Do Not Track, Global Privacy Control and **Don't count this browser** on
  the privacy page stop both. The native app sends neither. How many
  signed-in adults used Blue Eel in 30 days is counted only once the
  learner notice says so. Only the admin sees the numbers, on **Usage**,
  and the privacy page says all of this.
