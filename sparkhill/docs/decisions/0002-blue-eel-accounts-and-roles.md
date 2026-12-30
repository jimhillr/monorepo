# 0002. Blue Eel accounts and roles: five actors, adults in Auth0, learners without accounts

- Status: Proposed (Jim's direction in the project thread, 2026-12-08;
  accepted when he approves its PR; his answers to its questions are in it)
- Decided by: Jim
- Date: 2026-12-08
- Builds on: [auth_sdk decision 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)
  (role schemas in the repo, sealed grants), which this narrows for Blue
  Eel; [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (product data in tenant-scoped tables);
  [decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  (modes per user, set from a management app);
  the [management app plan](../plans/2026-12-blue-eel-management-app.md)
  (section 2, "Sign-in and who may use it", which this replaces)

## Context

Jim, 2026-12-08: "Blue eels management app is a product level app domain
experts will need to use, so its auth lives in auth0 since we will have
to give access to regular users. We likely need to design a more robust
auth system for blue eel. There are four actors: domain experts,
Educators, parent/guardians, learners. Domain experts tune the app with
feedback (set what the default feature flags and lettering is),
educators would set up programs for their students such as what letters
to trace and what words to use (currently just the sidebar), parents
have an account to ensure we don't need to have underaged students hold
accounts, then students who can login and do their tracing work. It's
not clear where all of this needs to exist, but any of the first three
might be one person. A parent might sign up and use the app as the
educator. Right now we would only give one person access as a domain
expert."

Then, answering who appoints the expert: "Maybe we have a fifth actor the
admin which would be me and I can provide the domain expert access from
within the management app. My access as owner could be a sealed grant."

The plan so far had one actor (the expert) with an Auth0 role, and
learners who never sign in. Auth0 roles suit a few people Jim appoints;
they don't suit thousands of parents and educators who sign themselves
up and then create learners and programs of their own. Those are
relationships between users and things users make, which auth_sdk
decision 0001 already names as the point where sealed grants in the repo
stop fitting ("a product needs relationships on its own objects at
runtime").

## The five actors

| Actor | Has an Auth0 account? | Can do | How they get it |
| --- | --- | --- | --- |
| Admin (owner) | Yes, with multi-factor sign-in | Everything a domain expert can do, and appoint or remove domain experts from inside the management app | A sealed grant in the repo. Jim only |
| Domain expert | Yes, with multi-factor sign-in | Set Blue Eel's defaults: modes, the default letter set and lettering version; review letters and leave feedback (the management app plan) | The admin appoints them in the management app. One person for now |
| Educator | Yes | Make programs (which letters, which words, which modes) and assign them to their learners | Any adult who signs up |
| Parent or guardian | Yes | Create and remove their own learners; link a learner to an educator; everything an educator can do for their own learners | Any adult who signs up |
| Learner | **No** | Trace the program they were given, on a device an adult set up | A parent or guardian creates them |

One adult account can hold any mix of the adult roles. A parent teaching
their own child needs nothing extra: a guardian can already set
programs for their own learners.

## Decision

1. **Every adult signs in with Auth0; Auth0 says only who they are.**
   The admin, experts, educators and parents use one jimhillr Auth0 sign-in (email
   with a passkey or one-time code; no social sign-in to start).
   Sign-up asks the person to confirm they are an adult. Auth0 holds no
   Blue Eel roles or permissions, as auth_sdk decision 0001 item 1 says.
2. **Who may do what is one public schema in the repo,**
   `sparkhill/authz/schema.zed`, in the SpiceDB subset of auth_sdk
   decision 0001 (no arrows), checked by `auth_sdk::authz`:

   ```zed
   definition user {}

   definition blue_eel {
     relation admin: user
     relation domain_expert: user
     permission appoint = admin
     permission tune = domain_expert + admin
   }

   definition school {
     relation educator: user
     permission create_learner = educator
   }

   definition learner {
     relation guardian: user
     relation educator: user
     relation school: school
     permission manage = guardian
     permission assign_program = guardian + educator
     permission view_progress = guardian + educator
   }

   definition program {
     relation owner: user
     permission edit = owner
   }
   ```

3. **Only the owner is a sealed grant; everything else is product data.**
   Amended 2026-12-30: the admin is product data too. Every admin is a
   row in Blue Eel's own database, as
   [auth_sdk decision 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)
   says for every app. Jim's was made from the sealed grant below, which
   then goes. An admin makes another on the Experts page, only from an
   adult who accepted the expert agreement, and Blue Eel always has one.
   As first decided, the relationships live in two places:
   - `blue_eel:main#admin` is Jim, as one sealed file,
     `sparkhill/authz/grants/admin/owner-1.sealed`, exactly as auth_sdk
     decision 0001 describes: reviewed, in history, and the root every
     other permission hangs from (Jim, 2026-12-08, answering open
     question 1).
   - `blue_eel:main#domain_expert` is written by the admin from the
     management app's Experts page, and removing them takes effect at
     once. Each change is in the append-only history. See item 10 for how
     the admin finds the person.
   - `learner#guardian`, `learner#educator` and `program#owner` are
     written by the app when a parent creates a learner, links an
     educator or an educator makes a program. They are rows in the
     `blue_eel` tenant of `jimhillr-products` (decision 0021), with an
     append-only history. Files can't hold these: users create them at
     runtime and they name people, so this is the hosted database the
     plan already chose for the experts' feedback, not a new one.
   The management Worker loads both into the same check, so code asks
   for a permission (`appoint`, `tune`, `assign_program`) and never a role name.
4. **Learners never hold an account.** A learner is a row a guardian
   creates: a first name or nickname, an avatar, and their programs. No
   email, no password, no Auth0 user. To trace on a device, an adult
   signs in on it once and picks the learner; the device gets a learner
   key, a random token scoped to that one learner that can only fetch the
   learner's program and can't read or change anything else. The adult
   can revoke it from their account. On a shared classroom tablet the
   learner taps their avatar (and, if the educator turns it on, a
   three-picture code), never a typed password.
5. **Progress reaches the learner's adults; drawings never leave the
   device.** With a learner key, Blue Eel sends which letters and words
   the learner finished and when (Jim, 2026-12-08, answering open
   question 2: "progress only, no drawings"). It goes only to Blue Eel's
   own origin, carries no name and no tracing, and only the learner's
   guardians and linked educators can read it (`permission view_progress
   = guardian + educator` on `learner`). A device with no learner key
   sends nothing, as today. This changes SPRK-006, which the
   parents-and-learners phase rewords in a requirements PR for Jim, and
   the consent review must cover it.
6. **A learner starts with a guardian or with a school.** Two ways in,
   both written as relationships at runtime:
   - **From a guardian.** The guardian creates the learner and sends an
     invite link to an educator, or accepts one, which writes
     `learner#educator`.
   - **From a school** (Jim, 2026-12-08, answering open question 3:
     "Schools too, with school consent"). An educator acting for a
     school creates learners for a class, which writes `learner#school`
     and `learner#educator`. The school gives consent for its learners,
     as US schools may under COPPA for use only in school, so a school
     learner's data is used only for that class's tracing work. The
     educator agrees to the plain list of what is shared (item 11) for
     the school, and the app gives them that list to send home. A
     guardian can later claim the learner with a code from the
     educator, which adds `learner#guardian`.
   Removing an educator, the school ending its link, or deleting the
   learner ends that access at once. The `school` definition, who may
   act for a school, and the school consent wording are their own phase,
   with the legal review widened to cover school consent.
7. **Defaults come from experts, then programs, then the device.**
   What a learner sees is worked out in this order, later winning: Blue
   Eel's defaults (set by a domain expert: modes, letter set, lettering
   version), the learner's program (set by an educator or guardian),
   then anything set on the device. A learner with no account at all
   keeps working exactly as today, with no sign-in (SPRK-001).
8. **One sign-in page, two apps.** Adults use the management app
   (`sparkhill/blue_eel_manage`); its pages show what their permissions
   allow (the admin also sees Experts, an expert sees Letters and Feedback, a parent sees their
   learners and programs). Blue Eel itself, the learners' app, gets only
   the learner-key exchange and never shows an adult sign-in to a child.
9. **Start small.** Phase 1 is the admin and one domain expert: Jim's
   sealed grant, the Experts page and the management app's expert
   pages. Self sign-up for parents and educators stays off behind a mode
   until the parent-and-learner phase lands and Jim turns it on.
10. **People are found by email but stored by `sub`.** Every grant and
    relationship stores the person's Auth0 `sub` (`auth0|…`), which never
    changes, and never an email or username (decision 0027 rule 2). To
    get access, a person signs in once and lands on the "no access"
    page, which records an access request with their `sub` and the email
    from their ID token. The admin's Experts page lists requests by
    email and approves one, which writes the `sub`. Educator invites use
    the same request flow. No Management API credential is needed, and
    a changed email changes only what the list shows.
11. **Every piece of learner data that is shared is stated plainly
    (Jim, 2026-12-08: "Any learners data that is shared should be very
    clearly stated").** Before a guardian creates a learner, and again
    before linking an educator, the app shows a short list in plain
    words of exactly what leaves the device (which letters and words
    were finished, and when), who can see it (this learner's guardians
    and the educators they linked), how long it is kept, and what never
    leaves (drawings, and anything typed). The guardian agrees to that
    list, and the same list sits on Blue Eel's privacy page and in its
    user guide. A new kind of shared data means a new list and a new
    agreement, never a silent change. This is a requirement for the
    parents-and-learners phase, with an e2e test that checks the list
    matches what the code sends.

## Options considered

| # | Option | Money now | Verdict |
| --- | --- | --- | --- |
| 1 | **Auth0 for identity; the owner as a sealed grant, experts appointed by the admin in the app; user-made relationships in the product's D1 tenant, one schema for both** | $0 | **Recommended** |
| 2 | Auth0 roles for everything (expert, educator, parent roles in the dashboard or the infra stack) | $0 | Rejected: roles can't say *which* learner a parent or educator may reach, and self sign-up would mean Auth0 writes by the app for every new user |
| 3 | Sealed grants for everything | $0 | Rejected: thousands of users creating learners at runtime can't wait for a PR, and the IDs would sit in a public repo |
| 4 | Learners with their own Auth0 accounts | $0 to start; Auth0 free plan is 25,000 active users | Rejected: accounts for children, which Jim ruled out |
| 5 | SpiceDB or AuthZed now | A running service and database, or a paid vendor | Not yet: the schema is SpiceDB's, so it moves unchanged when a trigger in auth_sdk decision 0001 fires |

## Cost at scale

| Scale | Users | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | Jim as admin, 1 domain expert | $0 | None near | About 2 sessions for the schema, the owner grant, the Experts page and expert pages (already planned as manage phases 2 and 3) |
| 5x | ~50 parents and educators, ~200 learners | $0 | Auth0 free plan: 25,000 monthly active users; D1 free: 5 GB, 5 million reads a day | About 4 sessions for the parent, educator and learner-key phases |
| 100x | ~5,000 adults, ~20,000 learners | $0 | Auth0's 25,000 active users is the first limit (learners don't count, they have no account); D1 still well inside | Support load for account recovery, not code |

## Downsides

- **Blue Eel stops being account-free for adults who want programs.**
  The account-free path stays for everyone else (SPRK-001), but there is
  now personal data to protect: adults' emails in Auth0 and learners'
  nicknames in D1. The threat models for the Worker and the app must
  cover it before sign-up opens.
- **Children's privacy law applies.** Creating a profile for a child
  under 13 is collecting a child's data under COPPA in the US (and GDPR-K
  in the EU and UK), even with only a nickname. The guardian-creates
  model is the standard way to get parental consent, but it needs a
  review before parents can sign up. That is a human task before phase
  "parents and learners", not an agent call.
- **Two homes for relationships.** The owner grant is in the repo and
  the rest, experts included, are in D1. One schema and one check keep the code simple, but
  an operator has to know where to look.
- **A lost device holds a learner key.** It can read only that learner's
  program (letters and words), and the adult can revoke it.

## Questions Jim answered

1. Answered (Jim, 2026-12-08): a fifth actor, the admin, is Jim as a
   sealed grant, and the admin appoints domain experts in the app.
2. Answered (Jim, 2026-12-08): yes, progress only, no drawings
   (item 5).
3. Answered (Jim, 2026-12-08): schools too, with school consent
   (item 6).

## Follow-up

- [auth_sdk decision 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)
  gains a scope note: sealed grants are for roles staff appoint; a
  product's user-made relationships live in its own data.
- [blue-eel-manage-2](../../issues/blue-eel-manage-2-infra-and-auth0.md)
  drops the `blue-eel-expert` Auth0 role and permission for the sealed
  grant.
- New issue files: parents and learners (since replaced by the [learner rights plan](../plans/2026-12-guardian-learner-expert-rights.md), decision 0006)
  and educators and programs (built 2026-12-22, `blue_eel_manage_worker/src/programs.rs`),
  and schools (built 2026-12-23, `blue_eel_manage_worker/src/schools.rs`).
