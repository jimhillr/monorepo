# 0001. Two kinds of feedback: role-tagged form feedback, and specific feedback that agents read through an admin-granted API

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-23
- Asked by: Jim, 2026-12-23, in the thread "Route expert feedback through
  user feedback". He began with "This will likely be a common pattern where
  experts are defined and need to provide feedback. We should probably just
  use the same feedback mechanism we would from any user except that we
  would tag them as experts which would give it a higher priority". Then
  he gave the design quoted under Decision.
- Builds on: [standards decision 0020](../../../standards/docs/decisions/0020-user-feedback-and-support.md)
  (feedback as libraries, items 4, 5 and 7), the
  [user feedback plan](../../../standards/docs/plans/2026-11-user-feedback.md),
  [risk decision 0003](../../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)
  (just-in-time access), [auth_sdk decision 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)
  (admin is an in-app role) and
  [sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  (Blue Eel's experts)
- Changes: the plan's "From feedback to work" (triage read feedback with a
  read-only D1 token) and Jim's 2026-12-22 choice for Blue Eel expert
  feedback phase 4 (a broker-minted key read only the admin's outcomes)

## Context

Blue Eel is the first product with domain experts, and others will follow.
Cookbook could have cooks and dietitians, and Bear Down could have
analysts. Today expert feedback and user feedback are two separate paths
that share nothing:

| Kind of feedback | Today | How it becomes a to-do today |
| --- | --- | --- |
| The app and its flows, from anyone | `feedback/` form: topic, rating, note, anonymous (FDBK-003); not yet mounted in Blue Eel | Phase 9 triage with a read-only D1 token (not built) |
| Detailed, pinned to a page element | Phase 8 staff modes for app managers (not built) | Not decided |
| Letter shapes, stroke order and direction | Blue Eel letter notes (built) | None: agents never read them |
| How practice feels (check, hints, live feedback, look) | Blue Eel phase 2 practice notes (not built) | None |
| Answers to what we ask | Blue Eel phase 1 questions (PR 1938) | Phase 4: a thread reads only the admin's outcome lines |
| Ground truth: labeled tracings | HUM-AKJH, files handed over | By hand |

The result is incoherent. An agent may read an anonymous stranger's note
(phase 9) but not an appointed expert's note about the letter M, which is
the more useful one. Each product would also have to build its own expert
path.

## Decision

Jim, 2026-12-23: "there are two types. generic feedback through the form
in which we should tag the role of the user, but not necessarily the
identity unless they allow that. For specific feedback that our
engineering/agent teams need, we should store that within the product and
expose that data via a read-only API that requires an admin login to
grant. ... The API layer will be the layer that enforces privacy. Anything
the API exposes to an agent should be safe for an agent to see."

1. **Generic feedback is the form, tagged with the sender's role.** Every
   product uses the one `FeedbackForm` and `AskForHelp`. When the sender
   is signed in, the product's Worker adds their role (such as `expert`,
   `educator`, `guardian` or `admin`) from the verified session. The role
   is never a form field, so nobody can claim one. Signed out, the role is
   `user`. Identity (the account's id, so we can follow up) is kept only
   when the sender ticks **Include my account so you can follow up**,
   which is off by default and shown in the preview (FDBK-002). Each
   product ranks its roles in `docs/feedback.toml`, and triage handles
   higher ranks first. Experts rank above users.
2. **Specific feedback is built into the product.** Feedback that only an
   expert or app manager can give, about the product's own content, is
   captured where the work happens. Examples are a note on a letter at a
   lettering version, a note on a Practice lab setup, an answer to a
   question, and a pin on a page element (phase 8). It is stored in the
   product's own D1 database through `product_db`, as letter notes are
   today. Every item has the same core: a subject the product defines
   (what it is about), a kind, the sender's role, the text, and the
   states open, taken up and done in a version. Blue Eel's subjects are
   letters, practice setups and questions. The shared types live in
   `feedback/model` (Blue Eel expert feedback phase 5).
3. **Agents read feedback only through the product's agent read API.**
   Each product's Worker serves `GET /api/agent/feedback` (from
   `feedback/worker`). It is read-only and returns both kinds of feedback
   through an agent-safe view. Nothing else gives an agent the data: no D1
   token, no copy into the repo and no export. This replaces phase 9's
   read-only D1 token.
4. **An admin grants each read by signing in.** The flow mirrors the
   broker's device sign-in:
   1. The agent calls `POST /api/agent/access`, saying which product and
      why, and gets a short code and an approve link.
   2. The agent sends the link to Jim (in a code block, so it copies on a
      phone).
   3. The product's admin signs in to the product's own app, sees exactly
      what the grant unlocks (which feedback kinds, since when, read-only,
      for how long), and taps **Approve**.
   4. The agent's poll returns a token that is read-only, works for this
      product's agent read API only, and expires in 1 hour. Only its hash
      is stored. Expiry or **Revoke** ends it.

   This is just-in-time access (risk decision 0003) with the product's own
   admin as the approver, because products are separate companies. No
   standing key exists, and the broker holds nothing for it.
5. **The API is the privacy boundary.** The agent-safe view is a separate
   type for each kind of item, built on an allow-list. It has no names,
   emails, account ids, IP addresses or anything about a learner. Text
   passes through `feedback_model::clean`, and senders appear as stable
   labels for the read, such as `expert-1`. A test checks every field of
   every agent view against a deny list. An opted-in identity (item 1)
   is never in the agent view: it is for the admin to follow up in the
   app. Notes are treated as untrusted data (standards decision 0020
   item 5).
6. **Agents write obfuscated to-dos, and the admin keeps the states.** A
   triage run reads, paraphrases and files `TODO` or `FIX` issue files in
   the product's `issues/`, linking the item's id (meaningful only in the
   product's app). It quotes no one and names no one. The API is
   read-only, so taken up and done in version are set by the admin in the
   app, and a landed to-do says which item ids it answers.
7. **The same pattern serves every product and role.** Blue Eel's experts
   are the first users of item 2. Cookbook's and Bear Down's experts get
   the same API once they have specific feedback to send. Product owner
   and engineering feedback still go to pane (standards decision 0020
   item 7).

```mermaid
flowchart LR
  accTitle: Expert feedback reaches the work through the agent read API
  accDescr: An expert sends feedback in the product, which keeps it. An agent asks for access, the admin approves in the product's app, and the agent reads the agent-safe view and files obfuscated to-dos.
  expert["Expert, signed in"] -->|"form (role tagged) or in-app notes"| worker["Product Worker"]
  worker --> d1[("Product's own D1")]
  agent["Agent thread"] -->|"1. ask for access"| worker
  agent -->|"2. approve link"| jim["Admin (Jim)"]
  jim -->|"3. sign in, Approve"| worker
  worker -->|"4. 1-hour read-only token"| agent
  agent -->|"5. GET /api/agent/feedback (agent-safe view)"| worker
  agent -->|"6. paraphrased to-dos"| repo["issues/ in the repo"]
```

## What this changes

- **Blue Eel phase 4** (outcomes reach the work) now builds Blue Eel's
  agent views on this API: letter notes, practice notes, question answers
  and outcomes, plus the form feedback. It drops the outcome-only read
  and the **Copy for a thread** button. The daily counts to pane's
  scorecards stay. The experts' guide, the privacy page and the draft
  expert agreement say that agents read experts' notes through this API,
  without names. Blue Eel's data still stays in Blue Eel: it is stored
  there and only read through the API, never copied out.
- **User feedback phase 9** (triage and pane) reads through this API
  instead of a D1 token, and handles higher-ranked roles first.
- **Phase 8 staff modes** for app managers and experts send pins to the
  product's own specific-feedback store (item 2), so agents read them
  through the same API.

## Alternatives considered

| Option | Money cost | Why not |
| --- | --- | --- |
| Experts use only the anonymous form, tagged | $0 | Loses what experts are for: notes pinned to a letter, a practice setup or a question, and replies between experts |
| Keep each product's expert system separate, share only triage priority | $0 | Every product builds its own, and agents still can't read it |
| A read-only D1 token for triage (the plan) | $0 | The database has no privacy boundary: the token sees every column, names included |
| Only the admin's outcome lines reach agents (Jim, 2026-12-22) | $0 | Nothing moves until the admin writes an outcome, and app bugs wait on a person |
| A standing read key in the broker | $0 | Risk decision 0003: no standing access to a live system |

## Consequences

- One more route and two small tables per product (grants, and the
  request codes, kept 1 day). It is in the product's existing D1 budget.
- Every agent read needs Jim's tap. That is the point (risk 0003), and a
  1-hour grant covers a whole triage run.
- The `feedback` project gets new requirements (drafted in the to-dos):
  FDBK-012, an agent sees only agent-safe fields, and FDBK-013, feedback
  carries the sender's role and their identity only by their choice.
- To-dos: [role tag and opt-in identity](../../issues/role-tag-on-feedback.md),
  agent access grants ([built](../../README.md#agent-access)),
  [agent read API](../../README.md#the-agent-read-api) (built),
  [triage through the API](../../../issues/user-feedback-phase-9-triage-pane.md),
  and [Blue Eel phase 4](../../../sparkhill/issues/blue-eel-expert-outcomes-reach-the-work.md).

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (3 products with feedback, about 35 projects) | $0 | D1 writes: tens of rows a week per product of 100,000 a day | About 5 sessions: 3 for the shared crates, 1 for Blue Eel's views, 1 for triage |
| 5x (about 15 products) | $0 | D1 writes, still far under; one grant a product a week | About 1 session per product that adds specific feedback |
| 100x (about 300 products) | $0 in Cloudflare; the cost is Jim's taps, one per product per triage run | Jim's attention: batch grants (one approval for several products) would be the next decision | About 1 session per product, plus a batch-grant change |
