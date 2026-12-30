# 0008. Blue Eel starts as a visitor's app, and one account grows into each role

- Status: Accepted (Jim asked for the redesign on 2026-12-20 and chose
  "Approve as written" on a decision card the same day)
- Decided by: Jim
- Date: 2026-12-20
- Builds on: [decision 0006](0006-guardian-learner-expert-rights.md)
  (who may do what: guardians own learners, every grant is approved by a
  guardian; none of that changes),
  [decision 0007](0007-views-by-role.md) (one view per role, the chip and
  the left bar; kept, with the changes in item 9),
  [decision 0004](0004-learner-setup-links.md) (setup links),
  [standards decision 0044](../../../standards/docs/decisions/0044-one-app-per-product.md)
  (one app per product),
  [standards decision 0051](../../../standards/docs/decisions/0051-no-automatic-sign-in-redirect.md)
  (a landing page, sign-in only from a click)
- Changes: decision 0007 item 2's Guest and Guardian rows and its Sign in
  view (items 2, 3 and 9 below); decision 0002 item 10's "no access" page
  (item 7); the wording of [SPRK-001](../requirements.md) (item 1,
  reworded in the PR that builds it)

## Context

Jim, 2026-12-20: "Can we have fable due a full refactor of the blue eel
experience since there are several actors it is pretty confusing how
each one is going to interact. It should start with an anonymous user
flow which engages a new user and shows them what the app can do, then
directs them to create account for more critical workflows like educator
guardian or expert. Not exactly how all these flows should work, but
they need to be seamless."

Decisions 0002 to 0007 settled the rules (who owns a learner, who may see
what) and the screens each role gets. Nobody designed the way in. Walking
the app on `main` as each actor finds these breaks:

| Who | What happens today | Why it confuses |
| --- | --- | --- |
| A new visitor | The home page says "Blue Eel", "Writing made simple!" and **Begin** | Nothing says what the app does, who it is for, or that a grown-up can do more with an account |
| Any grown-up | **Sign in** asks them to pick **Guardian sign-in** or **Expert sign-in** before signing in | The role comes from the button pressed, not from the account. A person with two roles signs in twice, and an educator has no button |
| A new guardian | After signing in: an adult question, a notice, an empty My learners page, then Start a session | Four pages with no thread between them, and the practice a child already did as a guest is left behind under another name |
| An expert | Sign in, Expert sign-in, a second sign-in card, then a "no access" page until the admin appoints them | Two looks, two steps, and the wait has no page of its own |
| An educator | Nothing | The role exists only in decisions |
| Two actors meeting | Five different mechanisms: a typed email, a request link, a setup link, an invite code for a second guardian, a claim code for a school learner | Each hand-off looks and works differently |
| Anyone after a reload | The chip silently falls back to **Guest** | The token is kept in memory on purpose, but the app never says the person was signed out |

## The idea

A sentence first: everyone arrives as a visitor and can practice at once;
one account, made when a grown-up wants something only an account can
do, then grows into guardian, educator or expert, and every hand-off
between two actors is the same invitation.

The diagram shows the way from the landing page into each role.

```mermaid
flowchart TD
  accTitle: The way into Blue Eel for each actor
  accDescr: A visitor lands on the home page and can practice as a guest without an account. A grown-up who wants more signs in once. A new account picks guardian, educator or expert on the welcome page, or an invitation link picks it for them. Each role then has a short first-run and a home page. A guardian starts a learner session.
  land["Landing page"]
  guest["Guest practice, on this device"]
  signin["One sign-in"]
  invite["Invitation link"]
  welcome["Welcome: what brings you here?"]
  guardian["Guardian: set up your family"]
  educator["Educator: set up your class"]
  expert["Expert: ask to join"]
  session["Learner session"]
  land -->|"Try a letter"| guest
  land -->|"Create a free account"| signin
  guest -->|"a grown-up wants more"| signin
  invite -->|"says what is asked, then"| signin
  signin -->|"new account"| welcome
  signin -->|"came from an invitation"| guardian
  welcome --> guardian
  welcome --> educator
  welcome --> expert
  guardian -->|"starts"| session
```

## Decision

1. **The home page is a landing page for someone who has never been
   here.** It keeps "Blue Eel" and "Writing made simple!", adds one
   sentence on what the app does and a letter on the guide lines, and
   its main button is **Try a letter** (today's **Begin**: one tap to
   the first letter, no account, as SPRK-001 requires). Under it, **For
   grown-ups** says in one line each what an account adds for parents
   and guardians, educators, and experts, with one **Create a free
   account** button, **Sign in** and **Privacy**. A device that has
   practiced before shows **Carry on** with the level reached instead of
   **Try a letter**. The page is prerendered, public, and makes no
   request that carries anything about the visitor
   ([SPRK-006](../requirements.md)).

2. **Guests practice freely, and are only ever invited, never stopped.**
   Everything a guest has today stays free with no account: the whole
   course, Practice settings, practice links and setup links. The
   invitation to make an account appears only where a grown-up is
   looking and a child is not mid-letter: on the landing page, in the
   left bar under **Grown-ups**, and as one quiet line when a level
   ends. Never over the practice screen, never as a count-down or a
   limit, and never worded to a child
   ([user trust](../../../standards/docs/user-trust.md)).

   | | Without an account | With an account |
   | --- | --- | --- |
   | Practice the whole course | Yes | Yes |
   | Progress kept | On this device, under a typed name | Per learner, under the guardian's learner |
   | Timed learner session that locks the tablet to practice | No | Guardian |
   | Share progress or drawings with someone | No | Guardian approves each one |
   | Make a program for a class | A practice link only | Educator |
   | Review letters and shared practice | No | Expert (appointed) |

3. **One sign-in, and the account says who you are.** `/sign-in` has one
   button, **Sign in**, which opens the jimhillr sign-in page, and a link
   to **Create a free account**, which asks the person's age first
   ([decision 0006](0006-guardian-learner-expert-rights.md) item 2,
   amended 2026-12-30). There is no Guardian or Expert button
   before signing in. After sign-in the app asks the API Worker once who
   this account is, and the answer lists every role the account holds
   and anything waiting for it (an invitation, a request to approve, an
   expert request's state). The chip then offers exactly those roles.
   The sign-in asks Auth0 for the least any role needs; a role's first
   run asks for anything more. This replaced the one-expert-sign-in
   to-do.

4. **A new account is asked one question: what brings you here?**
   `/welcome` shows three choices: **I'm a parent or guardian**, **I
   teach**, **I'm a reading or handwriting expert**, each with one line
   on what happens next, and **Carry on as a guest**. The choice starts
   that role's first run (items 5 to 7). A person adds another role
   later from the chip's **Add a role**, which opens the same page. An
   account that arrives from an invitation (item 8) skips the question:
   the invitation already says why they came.

5. **A guardian's first run is one page with four steps, ending in
   practice.** **Set up your family**: about you (the adult question of
   decision 0006 item 2), what Blue Eel keeps (the notice, item 6
   there), your first learner (a nickname and a picture), start
   practicing. If the device holds guest practice, the third step offers
   **Bring over the practice already on this device**, which moves that
   progress under the new learner. It is a copy on the device; nothing
   is sent, so it needs no new consent. Afterwards the guardian's home
   is **My learners**: each learner's card has **Start**, which opens
   the session form with the last choices filled in, so a usual day is
   two taps. Requests waiting for an answer show at the top of that
   page.

6. **An educator gets value before any family is linked.** **Set up
   your class**: about you (adult, and that they teach), then **Make a
   program** (which letters and words, which technique). The educator
   can **Try it here** at once and **Share it as a link** that any guest
   device opens with no account (the practice link of SPRK-008). Seeing
   a learner's progress needs a family to accept the educator's
   invitation (item 8); the educator's home, **My class**, says so in
   its empty state and gives the invitation to hand out. Classes made
   by a school stay behind their per-user flag
   ([`schools.rs`](../../blue_eel/src/components/schools.rs)).

7. **An expert asks to join and can see where the request stands.**
   **Ask to join** says plainly that Blue Eel appoints its experts, and
   takes a short note on who they are. The request page then shows
   **Waiting**, **Approved** or **Not this time** each time they sign
   in, in the app's own look; it replaces the "no access" page. The
   admin's home lists who is waiting. Once approved, the next sign-in
   shows the expert agreement, then **Learners shared with me**, whose
   empty state gives the expert their invitation to hand to a family.

8. **Every hand-off between two actors is an invitation.** One page,
   `/join`, one shape: a link (also shown as a QR code and a short code
   to type) that opens a public page on Blue Eel saying what kind of
   person is asking for what, exactly what would be shared and what
   never is, and when it ends by itself. **Sign in or create an
   account** leads back to the same invitation, where the person
   accepts or declines.

   | Invitation | From | To | What accepting does |
   | --- | --- | --- | --- |
   | Second guardian | Guardian | Another adult | Joins as a guardian of those learners (built today as a typed code) |
   | Follow a learner | Educator or expert | Guardian | A request the guardian approves per learner (decision 0006 item 5) |
   | Share a learner | Guardian | Educator or expert | The same grant, started by the guardian |
   | Claim a school learner | Educator | Guardian | The learner becomes the guardian's (behind the schools flag) |

   The rules stay decision 0006's: nothing is shared before a guardian
   approves, an expert must be appointed, grants are scoped and expire.
   Before sign-in the page shows only the kind of invitation, never a
   name, a learner or an email, and wrong codes are rate limited. Setup
   links (decision 0004) are not invitations: they set modes on a device
   and need no account, and keep working as they do.

9. **Every role has one home, and the app always says what to do next.**
   Signing in lands on the role's home: **My learners** (guardian), **My
   class** (educator), **Learners shared with me** (expert), **Experts**
   (admin; since 2026-12-24 **Inbox**, which says how many wait in each
   inbox and opens it, [standards decision 0055](../../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
   item 8). Each home shows what is waiting first and has an empty state
   that names the next step. Decision 0007's left bar changes to match:
   a guest's **Grown-ups** section links what an account adds and
   **Sign in**; a guardian's bar leads with **My learners**, and **Start
   a session** is reached from a learner's card. Opening a role's page
   signed out shows, on that page, what it is for and a **Sign in**
   button, then returns there after sign-in.

10. **The app is honest about being signed out.** The token stays in
    memory only (decision 0006 item 13), so a reload still signs an
    adult out. The app now says so ("You were signed out when the page
    reloaded") with one **Sign in** button that returns to the page they
    were on. When a learner session ends, the landing page says the
    session is over and a grown-up can start another.

11. **A learner's screens do not change.** A learner never sees a
    sign-in, an invitation or the welcome page. The session of decision
    0007 item 5 stands.

12. **Each journey is walked by a test.** One Playwright journey per
    actor (visitor, guardian, educator, expert, admin), from the landing
    page to that actor's first useful moment, runs with the other e2e
    tests, and the
    [anonymous visitor actor](../../../standards/docs/actors.md) audits
    the landing page. The personas of
    [auth_sdk decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
    let the admin walk each journey on the live app.

## Mockups

Drawn in plain HTML for this decision, in Blue Eel's colors. The built
pages follow the design system where Blue Eel has it on.

The landing page on a phone, first visit:

![Landing page on a phone with Try a letter and what an account adds](0008/landing-phone.png)

The landing page on a tablet, on a device that has practiced before:

![Landing page on a tablet with Carry on with letters](0008/landing-tablet.png)

Welcome, after a new account's first sign-in:

![Welcome page with the three choices](0008/welcome.png)

A guardian's first run, third step:

![Set up your family, adding the first learner and bringing over guest practice](0008/guardian-setup.png)

An invitation, before signing in:

![An invitation page that lists what would be shared](0008/join-phone.png)

## Options considered

| # | Option | Verdict |
| --- | --- | --- |
| 1 | **Visitor first, one sign-in, the account holds the roles, one invitation shape** | **Chosen**: what Jim asked for, and it changes no rule in decision 0006 |
| 2 | Keep a button per role on the sign-in page and add Educator | Rejected: three buttons before sign-in, and the role still follows the button |
| 3 | Ask for an account before any practice | Rejected: breaks SPRK-001, and a child would meet a sign-in page |
| 4 | A guided tour (pop-up steps over the practice screen) | Rejected: it sits between a child and the letter; the first letter is the demonstration |
| 5 | Keep guest practice separate from a guardian's learners | Rejected: a family that tried the app first would start again from b |
| 6 | Keep each hand-off's own mechanism | Rejected: five things to learn, and five public surfaces to guard instead of one |

## Cost at scale

No new vendor, service or database. The API Worker gains one read (who
is this account) in place of two, and `/join` reads one invitation row.
Sign-ins count toward Auth0's 25,000 free monthly active users as they
do today; learners and guests are not Auth0 users.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | none touched | about 5 threads, one per to-do below |
| 5x projects | $0 | none touched | the same, once; the invitation page is a pattern another product could copy |
| 100x projects | $0 | Auth0's 25,000 monthly active users if sign-ups grow with it (as decision 0006 already counts) | the same, once |

## Downsides

- **A new public page.** `/join` answers anyone holding a code. It shows
  only the kind of invitation before sign-in, codes are rate limited and
  expire, and the threat model gains the surface in the PR that builds
  it.
- **The landing page is longer than "Begin".** A child who knows the
  app has one more thing on the screen. The main button stays first and
  the grown-ups' part sits below it.
- **Bringing guest practice over can pick the wrong child's** on a
  shared tablet. The step names what it found and is a choice, off when
  more than one guest name has practice until the guardian picks one.
- **SPRK-001's wording changes** (the button's word and what the home
  page shows), which is a `must` requirement and needs Jim's approval in
  the PR that builds item 1.
- **Work already ordered moves.** The one-expert-sign-in to-do is
  absorbed, and the guardian, educator and expert to-dos each gain a
  first-run step.

## Follow-up

The build runs as the `blue-eel-journeys-*` to-dos in
[`sparkhill/issues/`](../../issues/README.md), in the actor order Jim
set on 2026-12-20:

1. The landing page and guest invitations (items 1, 2 and 10), built
   with the visitor's journey test; its to-do is closed. No Worker
   change, so it ran beside the rest.
2. One sign-in and the welcome page (items 3, 4 and 9, and the reload
   half of 10), built: the app's `account.rs` and the API Worker's
   `account.rs`.
3. The guardian's first run (item 5), built: **Set up your family** on
   My learners (`components/set_up_family.rs`), bringing guest practice
   over (`carry_over.rs`) and **Start** with the last choices, walked by
   `e2e/journey-guardian.spec.ts`.
4. Invitations (item 8), built for the second guardian: Blue Eel's
   `/join` page (`blue_eel/src/pages/join.rs`) and the API Worker's
   `/api/join` (`src/guardians/join.rs`); its to-do is closed. Follow
   and share a learner come with the grants of rights phase 3
   ([`grants.rs`](../../blue_eel_manage_worker/src/grants.rs)), and the
   claim with schools ([`schools.rs`](../../blue_eel_manage_worker/src/schools.rs)).
5. The expert's first run (item 7), built: **Ask to join** with a note
   and the request's state (`blue_eel/src/experts/ask.rs`), the API
   Worker's `asks.rs` (the note, "not this time" and the agreement, with
   the note beside the request on the admin's access page), and the
   expert agreement before any learner's practice, walked by
   `e2e/journey-expert.spec.ts`.

The educator's first run (item 6) was built with programs on 2026-12-22
(`blue_eel/src/components/my_class.rs`), walked by
`e2e/journey-educator.spec.ts`; each to-do adds its actor's journey test
(item 12).
