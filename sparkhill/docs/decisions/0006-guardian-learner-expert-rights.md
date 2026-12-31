# 0006. Guardians own learners: consent, grants and data rights

- Status: Proposed (Jim chose "Approve with recommendations" on a
  decision card, 2026-12-13: a lawyer reviews consent, the United States
  opens first, Cloudflare Email Sending at phase 4, and decision 0005's
  sharing stays off until guardian grants; accepted when its PR lands)
- Amended: 2026-12-13, item 4: no device pairing, keys or locks; a
  guardian signs in on the tablet and starts a timed learner session
  (Jim chose "Guardian signs in on the tablet" on a decision card, then
  described the session)
- Amended: 2026-12-14, item 11: the lawyer review is pending, not
  blocking. Jim: "We can deploy without lawyer review. Just ensure we
  keep lawyer review in the human issues." Guardian sign-up opened in
  the United States at level 0; levels 1 and 2 still need verifiable
  parental consent methods in `consent.toml`
- Amended: 2026-12-14, items 4, 5 and 6 and a new item 13: one app.
  Learners and guardians should only ever use the main Blue Eel app;
  Jim: "I'm increasingly certain we can likely only have one app
  with all the functionality guarded by our authz." So My learners,
  grant approvals (item 5) and the Data page (item 7) live in Blue
  Eel's guardian mode, not the management app
  ([standards decision 0044](../../../standards/docs/decisions/0044-one-app-per-product.md))
- Amended: 2026-12-14, item 4: how strong the guardian's sign-in is.
  Jim chose "Keep MFA, 60-minute cap" on a decision card: a learner
  session signs in for the management API's audience, so the tenant's
  MFA Action asks the guardian for a second factor at every session
  start and every unlock, and a session lasts at most 60 minutes (the
  API's tokens last an hour with no refresh token). Longer sessions or
  a separate learner API without guardian MFA can be decided later if
  guardians find it slow
- Amended: 2026-12-15, item 4: Auth0 Free includes no second factor, so
  the guardian signs in with a passkey, or the password plus the
  60-minute cap until they have made one
  (`infra/src/stacks/auth0_passkeys.rs`; auth_sdk decision 0001)
- Amended: 2026-12-24, item 2: an adult who confirmed one role isn't
  asked their year of birth again for the other. Asked twice, one
  mistyped digit locked a guardian out of seeing, saving, pausing and
  deleting their own learners' data. A first answer under 18 still blocks
  the account for good, a mistyped one included
- Amended: 2026-12-26, item 2: accounts blocked before that rule while
  adding a second role get back the roles their history confirms
  (`blue_eel_manage_worker/migrations/0029_blue_eel_confirmed_roles_kept.sql`),
  one line in the history each. A first answer under 18 stays blocked
- Amended: 2026-12-30, items 2 and 5: the admin is a person in the app,
  no longer a sealed grant in the repo
  ([auth_sdk decision 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)).
  Blue Eel's admins must still be adults who accepted its agreement.
- Amended: 2026-12-30, item 2: the age question comes at sign-up, and
  someone under 18 is turned away. Jim: "Can we instead ask for age at
  sign up? And just deny sign up if they are under age?" Until then a
  first answer under 18 blocked the account for good, and Blue Eel kept a
  row and a history line about a child to do it. Now it keeps nothing, and
  `blue_eel_manage_worker/migrations/0035_blue_eel_forget_turned_away.sql`
  deleted what it had kept
- Amended: 2026-12-23, item 7: an adult's **Delete my account** has 90
  days to undo it
  ([risk decision 0004](../../../risk/docs/decisions/0004-self-serve-data-deletion.md)),
  for educators and experts too. A learner or a share the
  adult alone held is still erased at once, because a child's data has no
  undo window (PRIV-305). Deleting only what Blue Eel keeps stays at once
- Amended: 2026-12-30, items 2, 5, 8 and 10: Blue Eel has no schools
  and no classes. Every learner is a parent's own, shared one at a time
  with one educator, who sets a program for that learner alone. Replaces
  the school accounts of rights phase 6, which are deleted
- Decided by: Jim
- Date: 2026-12-13
- Builds on: [decision 0002](0002-blue-eel-accounts-and-roles.md)
  (five actors; adults in Auth0; learners never hold an account),
  [decision 0004](0004-learner-setup-links.md) (modes by setup link),
  decision 0005 (a grown-up shares a learner with an expert by email,
  [PR 1543](https://github.com/jimhillr/monorepo/pull/1543), proposed),
  [auth_sdk decision 0002](../../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md)
  (one access pattern: sealed admin, appointed levels, user-made
  relationships in the product's own data),
  [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  as amended 2026-12-13 (Blue Eel's own D1 database through `product_db`),
  [design_system decision 0001](../../../design_system/docs/decisions/0001-privacy-and-consent.md)
  (privacy and consent)
- Changes: decision 0002 items 4, 5 and 11 (made precise below) and
  decision 0005 items 2, 3 and 8 (a device's tick box becomes a request a
  guardian approves)
- Plan: [guardian, learner and expert rights](../plans/2026-12-guardian-learner-expert-rights.md)

## Context

Jim, 2026-12-13: "Why don't learners have accounts? We need to build out
the entire guardian to learner to expert permission, approval and data
rights design?" Then: "So learners do belong to guardians, so the guardian should be able
to have multiple learners under them and then those learners can also be
assigned to experts and to educators."

**Why learners have no accounts.** Jim chose it on 2026-12-08: "parents
have an account to ensure we don't need to have underaged students hold
accounts". Decision 0002 item 4 made a learner a profile that a
guardian creates (option 4, learner accounts, was rejected as "accounts
for children"), and [SPRK-006](../requirements.md) kept every learner
device-only until a consent review. Nothing for guardians is built yet,
so today a learner is only data in one browser.

The reasons still hold, and this decision keeps them:

- An account for a child means collecting the child's own contact
  details (an email or phone for sign-in and recovery). Under COPPA that
  is personal information needing a parent's verified consent anyway,
  and children can't recover a lost password or passkey on their own.
- A profile the guardian owns puts every right (create, share, export,
  delete) with the adult the law gives them to.
- Learners are not Auth0 users, so they don't count toward Auth0's
  25,000 free monthly active users.

What decision 0002 left open, and this decision settles: how a
guardian's consent is verified, what each consent covers, how an expert
or educator gets access and loses it, how long anything is kept, and
how a guardian sees, exports and deletes it. Decision 0005 (in PR 1543)
lets anyone holding a device tick a box and share a child's drawings with
an appointed expert. A tick box is not one of the FTC's methods for
verifiable parental consent, so this decision moves that approval to a
signed-in, verified guardian.

## The model

A sentence first: the guardian is the root of every learner right, the
admin is the root of every expert right, and an expert or educator
reaches a learner only through a grant the guardian approved.

```mermaid
flowchart LR
  accTitle: Who can reach a learner in Blue Eel
  accDescr: The admin appoints experts. A guardian owns learners, signs in on the tablet to pick one, and approves grants to experts and educators. A grant gives one scope for a set time.
  admin["Admin"]
  expert["Domain expert"]
  guardian["Guardian (verified adult)"]
  coguardian["Second guardian"]
  learner["Learner profile (no account)"]
  tablet["Blue Eel, guardian signed in"]
  educator["Educator"]
  grant["Grant: scope + expiry"]
  admin -->|"appoints"| expert
  guardian -->|"creates and owns"| learner
  guardian -->|"invites"| coguardian
  guardian -->|"signs in on"| tablet
  tablet -->|"practices as"| learner
  guardian -->|"approves"| grant
  grant -->|"lets see"| learner
  expert -->|"holds"| grant
  educator -->|"holds"| grant
```

## Decision

1. **Learners stay profiles, never accounts, and belong to guardians.**
   A guardian can have any number of learners, and each learner can be
   assigned to several experts and educators, each through its own
   grant (item 5), up to 5 of each (decision 0005 caps experts at 5).
   A learner is a row a guardian owns: a nickname (the app suggests not
   using a full name), an avatar and their programs. No email, phone,
   password, birth date or Auth0 user. Learners may be children, so Blue
   Eel treats every learner as a child under 13 and never asks a
   learner's age. An adult who wants to practise is their own guardian
   and creates a learner for themselves. A learner reaches their profile only
   while one of their guardians is signed in to Blue Eel on the tablet
   (item 4), by tapping their avatar. Handing a
   profile over to a learner who grows up is a later decision.

2. **Every role but learner is an adult, and says so before acting.**
   Jim, 2026-12-13: "Admin (just me), experts, educators, guardians, and
   learners (who may be underage). Besides learners all other roles must
   be adults." Each adult signs in with a jimhillr account (the shared
   Auth0 pool, decision 0027) with a verified email (the claim from
   PR 1518); the management Worker refuses any adult action without it.
   Adulthood is checked by role, as strongly as the role's reach:

   | Role | How adulthood is attested or checked |
   | --- | --- |
   | Admin | Jim is the first. Any other was an expert who accepted the expert agreement (item 11), which states they are 18 or over; the app refuses anyone else |
   | Domain expert | The admin vets the person before appointing them, and they accept the expert agreement (item 11), which states they are 18 or over |
   | Educator | Confirms 18 or over and that they teach, on first use |
   | Guardian | Confirms 18 or over and that they are the learner's parent or legal guardian, on first use; the verified parental consent method for their level (item 3) is the check, and a stronger method (a card or ID check) proves adulthood too if the legal review requires it |

   The confirmation is a neutral question (year of birth, with no hint
   which answer passes). Only "adult confirmed" and the time go in the
   history (item 9), never the year. The year is asked once (amended
   2026-12-24): adding the other role later asks only for the notice, and
   a later answer never takes a confirmed role away. A guardian may invite
   one more guardian with equal rights; either can do anything, and the
   other gets a notice of every grant and delete.

   **When it is asked (amended 2026-12-30).** Before sign-up: **Create a
   free account** asks it before the form that takes an email. An account
   made in another jimhillr app, or by the sign-in page's own link, is
   asked it the first time it is used in Blue Eel, before any role.

   **Someone too young is turned away, and nothing is kept about them.**
   The answer is checked in the browser, so it never leaves the device.
   The browser remembers only that it said no, for one day, so that going
   back and typing another year doesn't work at once (the FTC's advice for
   a neutral age question). The words are the same for every such answer.
   Someone who turns 18 this year may still be 17, so they are turned away
   too. The API Worker checks the year again when a role is confirmed and
   writes nothing when it says no. Someone who already has a jimhillr
   account is shown where to delete it. The cost: a grown-up on the same
   browser waits up to a day to make a new account; one who already has a
   role isn't asked.

3. **Consent comes in three levels, set per learner and per scope.**
   Each level needs the one before it.

   | Level | What happens | Who sees learner data | Consent needed |
   | --- | --- | --- | --- |
   | 0. Device only | Today's Blue Eel: progress in `localStorage`, nothing sent (SPRK-006) | Nobody but the device | None |
   | 1. Family | Progress (and drawings, if the guardian picks them) kept in Blue Eel's D1 so the guardian sees it from any device | The learner's guardians only | Verified parental consent for collection with no disclosure (candidate: the FTC's "email plus") |
   | 2. Share | A grant to an expert or educator | The guardians and each grantee, for that grant's scope and time | Verified parental consent for disclosure (method set by the legal review, item 11) |

   Which consent method each level needs is one public file,
   `sparkhill/authz/consent.toml`, which the legal review sets. The
   Worker reads it and refuses a write when the guardian's recorded
   consent doesn't meet it. A stronger method later means a file change
   and re-consent, not new code.

   **Amended 2026-12-21: level 2 is a signed consent form.** Jim: "Let's
   verify consent via a consent form. So the app should merely inform
   the expert or the educator that a guardian is wanting to share, the
   expert or educator then does a process outside of the app and returns
   to the app to approve that consent has been given." So a guardian's
   approval makes a grant wait; the expert or educator gets the guardian
   to sign [the form](../privacy/consent-form.txt) and uploads it, and
   only that makes the grant live and the learner level 2. Jim chose
   that Blue Eel keeps the uploaded form (with the grant, unsealed since
   [secrets decision 0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md)),
   since Blue Eel, not the expert, answers for the consent. `consent.toml`
   opens level 2 by `signed-form` while the lawyer review is pending
   (`open_while_review_pending` on the level); the form meets level 1
   too, which stays closed. Built in rights phase 3's consent form step
   (`blue_eel_manage_worker/src/grants/forms.rs`).

4. **No devices in the access model: a guardian signs in on the tablet.**
   Jim, 2026-12-13: "I don't think we need anything related to device
   in our auth model." So nothing is paired, locked or keyed to a device,
   and the Worker keeps no device rows. Jim, 2026-12-13: "A guardian
   should sign in and then approve learners access for a set amount of
   time in which that session is approved for that amount of time. Any
   guardian specific features are disabled (maybe we have a button for
   renabling guardian features gated on reentering a password), for the
   time allotted at which time the whole session would end and log out
   automatically." So:

   - **A guardian starts a learner session.** They sign in to Blue Eel on
     the tablet with their own jimhillr account, pick which of their
     learners is practicing and for how long (a set of lengths up to an
     hour, 2026-12-14 amendment), and the learner taps their picture.
   - **Guardian features are off for that time.** While the session
     runs, Blue Eel shows only practice for that learner: no other
     learners, no settings that change consent, sharing or data, and
     no guardian mode (item 13). A **Guardian** button turns them
     back on only after the guardian signs in again (Auth0 asks for the
     password or passkey afresh; Blue Eel never stores one).
   - **It ends by itself.** When the time is up, the session ends and
     Blue Eel signs the guardian out; the token lasts no longer than the
     session. The guardian can end it sooner.
   - **Every call is the guardian's.** Blue Eel calls the Worker with
     the session's token and the learner's ID, so every read and write
     is checked against a guardian who owns the learner and their
     consent level, and pausing or removing the learner ends the session
     at once: the Worker refuses its next call. The tablet ends it too when
     a call is refused, and asks every three minutes. After a reload it has
     no token to ask with, so it goes on until the time is up, with nothing
     kept.
 Without a signed-in guardian, Blue Eel works as today, device
   only (level 0). Decision 0005's device key went the same way when its
   Share panel became a request (phase 3, 2026-12-22), which was
   taken out on 2026-12-30 (item 5).

5. **Every grant is approved by a guardian, scoped and expires.** A grant
   is a row: learner, grantee `sub`, kind (`expert` or `educator`),
   scopes, approved by, approved at, expires at.

   - **Scopes:** `progress` (which letters and words, tries, passes,
     when), `drawings` (the newest 3 per letter or word, as decision
     0005 item 4), `programs` (educators only: set which letters, words
     and modes). A grant may hold any mix.
   - **Who can receive:** experts the admin appointed (decision 0005
     item 3 stays: any other email is refused), and educators who have a
     jimhillr account with a verified email. An admin
     never receives one, and an expert who becomes an admin loses theirs.
   - **How it starts:** either side asks. A guardian types the person's
     email in Blue Eel's guardian mode (item 13), or an expert or educator gives the
     guardian a request link. (Until 2026-12-30 decision 0005's Share
     panel could also ask, during a learner session. A guardian had no way
     to reach it since decision 0008, and shares directly in fewer steps.)
     The guardian sees the request
     with the plain list of what that grant shares and approves or
     declines it. Nothing is shared before approval, and a request
     nobody answers is dropped after 14 days.
   - **Expiry:** an expert grant lasts 90 days, an educator grant until
     the next 31 July (the end of a US school year), and no grant more
     than 12 months. The guardian gets an email 14 days before, and
     renews with one tap; otherwise it ends.
   - **Revoking:** the guardian (or a second guardian), the grantee
     themselves, or the admin removing an expert ends a grant at once.
     Data shared only for that grant (an expert's kept drawings) is
     deleted in the same batch; the guardian's own copy stays.

   The schema, without arrows as auth_sdk decision 0001 requires:

   ```zed
   definition learner {
     relation guardian: user
     relation progress_viewer: user
     relation drawing_viewer: user
     relation program_setter: user

     permission manage = guardian
     permission approve_grant = guardian
     permission view_progress = guardian + progress_viewer
     permission view_drawings = guardian + drawing_viewer
     permission assign_program = guardian + program_setter
   }
   ```

   The Worker writes the `*_viewer` and `program_setter` relations from
   live, unexpired grants only, and an expert's relation also needs
   `tune` on `blue_eel:main` at the time of the check, so removing an
   expert ends every grant they hold.

6. **One versioned notice says what is shared.** Decision 0002 item 11's
   plain list becomes a versioned file per level and scope,
   `sparkhill/docs/privacy/learner-notice.toml`, that Blue Eel's guardian mode,
   its privacy page and its user guide all render. Every consent
   and every grant stores the notice version it was given under. A
   changed notice asks guardians again before anything new is sent
   ([standards 0057](../../../standards/docs/decisions/0057-everyone-on-the-newest-agreement.md),
   built 2026-12-24), and
   an e2e test checks the notice names every field the Worker stores.

7. **Guardians have every data right in the app, no request needed.**

   | Right | What the guardian does | What happens |
   | --- | --- | --- |
   | See | Open the learner's Data page | Everything kept about the learner, every grant and request, and the history (item 9), including each time a grantee looked |
   | Export | Tap Export | A zip with the learner's data as JSON and the drawings as SVG, built by the Worker from the learner's rows; the same for the whole account, which every adult can save on Your account, educators and experts too |
   | Correct | Edit the nickname or avatar | Changed at once |
   | Stop | Lower the consent level or pause | Nothing more is sent; kept data stays until deleted |
   | Delete a learner | Tap Delete | Every row about the learner is deleted in one D1 batch, every grant ends, grantees lose access at once |
   | Delete the account | Tap Delete my account on Your account | Every learner only this guardian owns is deleted as above, at once; shared learners stay with the other guardian; the adult's own rows are hidden for 90 days, then erased |
   | Delete only Blue Eel's data | Tap Delete only my Blue Eel data | The same, all of it at once; the jimhillr account stays for the other apps |

   D1 Time Travel can restore the database to any point in the last 30
   days, and the backups in the [backup plan](../../../reliability/docs/decisions/0003-backups-and-disaster-recovery.md)
   keep copies for their own retention. The notice says so in plain
   words, and a restore from either replays the deletes recorded since
   (item 9) before the Worker serves again.

8. **Nothing is kept for ever.**

   | Data | Kept for |
   | --- | --- |
   | Progress counts | While the guardian's account is active |
   | Drawings | The newest 3 per letter or word, each for at most 12 months |
   | Grants | Until they expire or are revoked (at most 12 months) |
   | Unanswered requests | 14 days |
   | A guardian's account and learners | Until they delete them, or three years after anybody opened the account, once emailed (amended 2026-12-30) |
   | An educator's program for a learner, and practice they started (item 10) | While the grant to the educator lasts |
   | History (item 9) | 3 years, as the record of each consent, then deleted |
   | The experts' logs: access, flags, and changes to notes, answers and tracings (added 2026-12-30) | 3 years, then deleted |

   A daily cron on the management Worker (declared in its
   `wrangler.toml`, so it is in the repo) does the deleting through
   `product_db`, within the daily row budget.
   Built 2026-12-22 (rights phase 4) in the API Worker's
   `src/retention.rs`: "signed in" is any guardian call, recorded at most
   once a day; the 24-month delete is the guardian's own account delete;
   and an hourly cron sends the guardian emails through Cloudflare Email
   Service. Drawings are kept only on the device, where Blue Eel keeps
   none yet.
   Amended 2026-12-26: "signed in" is any sign-in, whatever page it opens
   (`/api/me`), and the 24-month delete waits until a warning was really
   sent at least 92 days before. While guardian emails are off, or for a
   guardian with no email on file, nothing is deleted for inactivity.
   Amended 2026-12-27: nothing is deleted for inactivity at all. Asked
   whether Blue Eel should keep its promise to delete accounts after 24
   months without a sign-in, Jim chose "Remove it for now". The warning and
   the delete are out of the code, not only switched off, so turning
   guardian emails on later deletes nobody. So an account and a learner
   stayed until a person deleted them, and this item's
   heading held only for the other rows.
   Amended 2026-12-30: an account nobody opens for three years is deleted.
   Asked what should happen to one, Jim chose "Delete after 3 unopened
   years": its adults are emailed first, and any visit starts the time
   again. It holds for the accounts that look after learners. How it works:
   - **Opened** means the guardian signed in, started a learner session or
     used My learners, or an educator started a session for a learner only
     that guardian looks after. The time starts no earlier than the day the
     rule went live, so the first emails go out in autumn 2029 and the first
     account goes around the start of 2030.
   - **The email** goes about three months before. It counts only once it
     was accepted for sending. One that failed is tried again, and the
     guardian always gets at least 92 days from the one that went out. While
     guardian emails are off (they are; Jim, 2026-12-22), nobody is deleted:
     [the to-do](../../issues/blue-eel-guardian-emails-on.md).
   - **What goes** is what **Delete only my Blue Eel data** deletes, at once
     and with no undo: the account's part in Blue Eel and every learner only
     that guardian looks after. A learner with another guardian stays with
     them. The jimhillr account stays, because other products use it.
   - **Who is left alone:** a guardian with no email on file, somebody the
     admin appointed (until the admin removes them), and a guardian whose
     co-guardian deleted their own account and can still undo it. An
     educator who looks after no learner keeps their account; only the row
     with their last sign-in and email goes.
   The lawyer is still asked whether three years is right (item 11).

9. **Every change and every look is in an append-only history.** One
   table, `blue_eel_learner_history`, with triggers that refuse updates
   and deletes except the 3-year expiry: learner created and deleted,
   consent given, changed and withdrawn (with the notice version and the
   consent method), grant requested,
   approved, declined, renewed, expired and revoked, export, and every
   time a grantee opened the learner. It stores the learner's ID, `sub`s
   and event names, never an email, a nickname or data. The guardian
   reads their learners' history on the Data page; the admin reads
   counts only, never which learner.

10. **One learner is shared with one educator at a time.** Amended
    2026-12-30. Jim: "all children should somehow flow through their
    parents accounts in the end. [...] So the flow is always parents make
    account, parents make child profile, parents share profiles with
    educator/school/expert. Schools should not be making profiles or
    accounts on behalf of kids. For now we shouldnt even need the concept
    of schools, just educators (a teacher)." Then, the same day: "We don't
    need a concept of a class. For now blue eel is one educator to one
    student. Each student has an individualized program. No need for the
    concept of classes." And: "A student can have many educators and a
    educator can have many students."
    - **It is an ordinary educator grant** (item 5), one for each learner
      and educator: `progress`, `programs` and the new `sessions`, and
      drawings only if the guardian picks them. An educator's invitation
      is for one family, works once, and never asks for drawings. The
      grant waits for the signed consent form as every share does, ends
      after the next 31 July, and the guardian stops it at any time.
    - **Each educator sets a program of their own for the learner.** It is
      kept by the grant and goes with it, so two educators of one learner
      never overwrite each other's, nor the one the family set. The
      guardian sees all of them and picks which one a session at home is
      on. An educator sees only their own.
    - **`sessions` is practice on the educator's tablet.** The educator
      starts the learner's timed session as a guardian does (item 4), on
      their own program. Blue Eel keeps only which letter or word, whether
      it passed and when, for that educator's grant, and never a drawing.
      The guardian sees the same counts and each time the educator opened
      them, and a guardian's pause stops it.
    - **An educator never adds or deletes a learner.** Stopping, or
      deleting the educator's account, ends the shares and leaves every
      learner with their family.
    - **It opens with sharing**: the `learner_sharing` flag on for the
      educator and for the parent. The `school_accounts` flag is gone.

    Until 2026-12-30 there was a second way in, built 2026-12-23 behind
    the `school_accounts` flag: a teacher acting for a school typed
    learners into a class on the school's consent, and a guardian could
    claim one with a code. Jim chose to delete everything it kept: schools,
    their classes and every child nobody claimed go when migration
    [`0032`](../../blue_eel_manage_worker/migrations/0032_blue_eel_one_to_one.sql)
    runs, and a child a guardian claimed stays with them. The cost is that
    a teacher of thirty invites each family, starts each learner's practice
    and sets each program one by one, and can't start with a child whose
    parent does nothing: such a child practices as a guest, and nothing
    about them is kept. What is gained is one kind of consent, the
    parent's, so the question of whether a school may consent for a child
    no longer has to be answered.

11. **A lawyer reviews it; the review is pending, not blocking.**
    Guardian sign-up, learner sync and every grant ship off behind modes.
    Amended 2026-12-14 (Jim: "We can deploy without lawyer review. Just
    ensure we keep lawyer review in the human issues."): guardian
    sign-up opens in the United States at level 0 before the review
    answers (`open_while_review_pending` in `consent.toml`), since level
    0 keeps only what an adult types about a learner and practice stays
    on the device. Levels 1 and 2 keep or share a learner's practice,
    which COPPA allows only with verifiable parental consent, so they
    still need a method in `consent.toml` and `reviewed`; when a phase
    that needs them is ready and the review hasn't answered, Jim chooses
    on a card. The legal review human task
    ([HUM task](../../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md))
    stays open and sets `consent.toml`, the notice wording, the
    countries sign-up opens in and the expert
    agreement. It replaces
    decision 0005's narrower review: decision 0005's
    `LEARNER_SHARING` stays off until guardian grants (item 5) land.

12. **Sign-up opens country by country.** The Worker reads the
    request's country (Cloudflare's `CF-IPCountry`) and offers guardian
    sign-up only where `consent.toml` lists the country. Level 0 works
    everywhere, as today. The recommendation is the United States
    first; the EU and UK need a data protection impact assessment, GDPR's
    consent age per country (13 to 16) and the UK Children's Code, and
    may need an EU representative.

13. **Guardians use Blue Eel itself: guardian mode.** Added 2026-12-14
    ([standards decision 0044](../../../standards/docs/decisions/0044-one-app-per-product.md)).
    Learners and guardians only ever use the main Blue Eel app, so every
    guardian page lives there, in **guardian mode**: what a guardian sees
    after signing in to Blue Eel, before a learner session starts.
    - **What it holds:** My learners (the notice, the adult question,
      adding learners, inviting and joining as a second guardian), then
      grant requests and approvals (item 5, phase 3) and each learner's
      Data page (item 7, phase 2). Nothing from phases 2 and 3 is built
      in the management app.
    - **When it shows:** only to a signed-in adult, and never during a
      learner session (item 4); the **Guardian** button's fresh sign-in
      is the way back in.
    - **What guards it:** the management Worker (Blue Eel's API Worker
      from here on) checks the guardian's token and ownership on every
      call, from Blue Eel's origin as for sessions. The guardian's token
      stays in memory only, never in the device's storage, so a learner
      on the same tablet never holds it.
    - **The management app's My learners page** stays until guardian mode
      is switched on, then goes. Experts and the admin move in after
      that, and `manage.blue-eel` retires (decision 0044 item 7). Done
      2026-12-15: the page is gone and the experts' pages are Blue
      Eel's `/experts`; retiring the host is left.

## A grant's life

```mermaid
stateDiagram-v2
  accTitle: The life of one grant
  accDescr: A grant starts as a request. A guardian approves or declines it. An approved grant can be renewed, and ends when it expires or someone revokes it, which deletes what it shared.
  [*] --> Requested
  Requested --> Active: "guardian approves"
  Requested --> Declined: "guardian declines"
  Requested --> Dropped: "14 days, no answer"
  Active --> Active: "guardian renews"
  Active --> Ended: "expires"
  Active --> Ended: "guardian, grantee or admin revokes"
  Ended --> [*]
  Declined --> [*]
  Dropped --> [*]
```

## Options considered

| # | Option | Money now | Verdict |
| --- | --- | --- | --- |
| 1 | **Learner profiles owned by verified guardians; consent levels per scope from a reviewed file; every grant guardian-approved, scoped and expiring; rights in the app** | $0 to build; email sending and the lawyer are priced in the plan | **Recommended** |
| 2 | Learner accounts in Auth0 (username and passkey, no email) | $0 to 25,000 active users | Rejected: children can't recover them, a username is still a child's identifier needing consent, and every learner counts toward Auth0's limit |
| 3 | Keep decision 0005's device tick box as consent | $0 | Rejected: anyone with the device can tick it, and it is not one of the FTC's verifiable consent methods |
| 4 | A consent vendor (a kids' consent and age service) | Per-verification fees (unverified) | Not now: a new vendor that needs Jim's sign-off; it is the candidate if the legal review requires identity checks |
| 5 | Grants without expiry, revoked by hand | $0 | Rejected: access to children's data should end on its own |

## Cost at scale

"Projects" here are guardians who sign up. Learners are not Auth0 users.
Money is from the plan's email and legal lines.

| Scale | Guardians, learners | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 0 (all off), Jim testing | $0 (the lawyer is one-off, in the plan) | None near | This PR, then about 6 sessions for the phases |
| 5x | ~50 guardians, ~100 learners | $0 to $5: guardian emails need a sender (plan question 2) | Auth0's built-in email, 10 a minute and "for testing only"; `product_db`'s 10,000 rows a day | Support by email, minutes a week |
| 100x | ~1,000 guardians, ~2,500 learners | ~$5 (Cloudflare Email Sending on Workers Paid, 3,000 emails a month included) | D1's free 5 GB at ~1 MB a learner sharing drawings: ~2.5 GB; the row budget needs raising | One PR to raise budgets; data-rights requests answered in the app, not by hand |

## Downsides

- **Children's data leaves the device for the first time, by design.**
  Levels 1 and 2 hold drawings and progress tied to a guardian. Mitigated
  by off-by-default modes, the legal review, the notice, expiry and
  deletes, and a threat model update before each phase opens.
- **The legal answers may change the build.** If the review requires an
  identity or card check for level 2, that is a new vendor or Stripe use
  (no live Stripe key yet) and its own decision.
- **Decision 0005's shipped Share panel changes meaning.** Its tick box
  becomes a request, so the PR 1543 work isn't wasted but can't be
  turned on alone. (Amended 2026-12-30: the request is gone too; the
  panel only says where sharing is.)
- **Guardian email depends on a sender we don't have.** Auth0's
  built-in email is for testing only; grant notices and expiry warnings
  need the sender the plan asks Jim to pick.
- **Deletes are not instant everywhere.** Time Travel and backups keep a
  restorable copy for their windows; the notice says so and restores
  replay deletes.
- **Custody disputes and a lost guardian account** are support cases,
  not app features: two guardians have equal rights, and an account
  recovered through Auth0 keeps its learners.

## Follow-up

- [Plan](../plans/2026-12-guardian-learner-expert-rights.md) phases, each
  an issue file in `sparkhill/issues/` under the epic "Blue Eel learner
  rights".
- Human task:
  [review guardian consent with a lawyer](../../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md).
- PR 1543's thread is told that turning `LEARNER_SHARING` on now waits
  for guardian grants (item 11).
