# 0002. Blue Eel accounts and roles: five actors, adults in Auth0, learners without accounts

- Status: Proposed (Jim's direction in the project thread, 2026-12-08;
  accepted when he approves its PR and answers the open questions below)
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

   definition learner {
     relation guardian: user
     relation educator: user
     permission manage = guardian
     permission assign_program = guardian + educator
   }

   definition program {
     relation owner: user
     permission edit = owner
   }
   ```

3. **Only the owner is a sealed grant; everything else is product data.**
   The relationships live in two places:
   - `blue_eel:main#admin` is Jim, as one sealed file,
     `sparkhill/authz/grants/admin/owner-1.sealed`, exactly as auth_sdk
     decision 0001 describes: reviewed, in history, and the root every
     other permission hangs from (Jim, 2026-12-08, answering open
     question 1).
   - `blue_eel:main#domain_expert` is written by the admin from the
     management app's Experts page: Jim enters a signed-in person's
     account (they see it on the "no access" page), and removing them
     takes effect at once. Each change is in the append-only history.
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
5. **The learner's drawings still never leave the device.** A learner key
   fetches the learner's program and nothing is sent back. So SPRK-006
   changes only in that the app may fetch a program for a learner set up
   by an adult; its "nothing a learner types or draws leaves their
   device" holds. Sharing progress with an educator or parent would
   change that, and is open question 2, not part of this decision.
6. **An educator reaches a learner only through the guardian.** An
   educator can't create learners. The guardian creates the learner and
   sends an invite link, or accepts one from the educator, which writes
   `learner#educator`. Removing it, or deleting the learner, ends the
   educator's access at once. This is the consent step that keeps a
   child's profile under a parent's control (open question 3 covers
   schools).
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
   sealed grant, the Experts page and the management app's expert pages. Self sign-up for parents and
   educators stays off behind a mode until the parent-and-learner phase
   lands and Jim turns it on.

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

## Open questions for Jim

1. Answered (Jim, 2026-12-08): a fifth actor, the admin, is Jim as a
   sealed grant, and the admin appoints domain experts in the app.
2. Should a learner's progress (which letters they finished, not the
   drawings) ever reach their educator or parent? Today nothing leaves
   the device.
3. Can an educator (a school) create learners for a class, with
   parental consent collected by the school, or does every learner start
   with a parent?

## Follow-up

- [auth_sdk decision 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)
  gains a scope note: sealed grants are for roles staff appoint; a
  product's user-made relationships live in its own data.
- [blue-eel-manage-2](../../issues/blue-eel-manage-2-infra-and-auth0.md)
  drops the `blue-eel-expert` Auth0 role and permission for the sealed
  grant.
- New issue files: [parents and learners](../../issues/blue-eel-accounts-parents-and-learners.md)
  and [educators and programs](../../issues/blue-eel-accounts-educators-and-programs.md).
