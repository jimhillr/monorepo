# Plan: an approval gate for every permission change, and regular permission reviews

- Status: Proposed (Jim approves it by approving its PR)
- Date: 2026-12-12
- Asked by: Jim, 2026-12-12, after editing the `jimhillr-infra-read`
  token in the Cloudflare dashboard, which marked a permission group as
  legacy: "I think we should put together something in pane such that
  for each token or account we have regular reviews of the permissions
  and get approval from a human that the permissions are safe." Then: "I
  guess now that I think about it secret approval is only one half of
  it, we also need permission approval. We should add a IAM domain and
  ensure that all permission changes have an approval gate in pane."
- Decision: [iam 0001](../decisions/0001-iam-domain.md)
- Builds on: [secrets decision 0004](../../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md)
  and its [plan](../../../secrets/docs/plans/2026-12-mint-and-approvals-in-pane.md)
  (passkey approval cards, secret management's change log and the inventory),
  secrets decision [0003](../../../secrets/docs/decisions/0003-declared-secrets-named-by-kind.md)
  (declared secrets), repo decision
  [0010](../../../standards/docs/decisions/0010-credential-second-approval.md)
  (second approval for credentials), [risk decision 0003](../../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)
  (just-in-time access, live writes only through IaC), the
  [infra plan guard](../../../infra/README.md) (IAC-001 to IAC-006) and
  the settings checks in `standards/settings.toml` ("Human checks" in
  [evals.md](../../../standards/docs/evals.md#human-checks)).

## 1. Summary

Secrets decision 0004 puts every **value** we hold behind an approval in
pane. A value is only half of access: what it can do is its
**permissions**, and those also change through IaC applies, mints and
dashboard edits, and drift as vendors retire permission groups. This plan
gives permissions their own domain, IAM, and three things:

1. **Every permission is declared in the repo**: in the IaC that makes
   it, in a credential's `scopes`, or in a settings check until a
   provider covers it (section 3).
2. **Every permission change goes through an approval gate in pane**: a
   card that says in plain words what is granted or removed, approved
   with Jim's passkey, logged (sections 4 and 5).
3. **Every token and account is reviewed on a schedule**, and at once on
   drift, a legacy permission group or long disuse. Reviews and missed
   reviews are logged, and a missed review blocks widening (section 6).

IAM shares the secrets plan's machinery (pane cards, passkey records,
secret management's change log, the daily cron), so a change that touches both
a value and its permissions is **one card and one tap**.

## 2. Boundaries

| Concern | Owner |
| --- | --- |
| A secret's value: minting, storing, rotating, writing, fingerprints, the value inventory | secrets |
| What a token or account may do: scopes, roles, permission groups, Access policies, App permissions and installations, ruleset bypass lists, machine-to-machine grants | **iam** |
| The pane cards, passkey approval records, change log and daily cron | secrets builds them (decision 0004); iam adds its request kinds and checks |
| Who approves which PRs (`reviewers.toml`, review roles) | review (forge) |
| Who may do what inside a product, for that product's users | each product, with the [access pattern](../../../auth_sdk/README.md) |
| Applying the change to the vendor | infra (IaC), as risk decision 0003 requires |

Staff and operator grants that products hold for us (sealed grants in
`**/authz/grants/**`) are permissions we hold on a live system, so a
change to them goes through the IAM gate too; a product's own end users'
roles don't.

## 3. Declarations

Each permission has exactly one declaration, which the gate and the
reviews compare against:

| Subject | Declared in |
| --- | --- |
| A minted or hand-made credential's scopes | `scopes` on its entry in the project's `docs/secrets.toml` (secrets 0003, 0004) |
| Access policies, Auth0 grants, GitHub App installations, environments and rulesets, Cloudflare members, anything an `infra` stack manages | That `infra` stack |
| An account or permission no provider covers yet (a vendor role, Jim's own role on a vendor) | Its `standards/settings.toml` entry; its `expect` is the declaration |

IAM keeps two reviewed tables beside them:

1. **Permission explanations**: each vendor permission group, scope and
   role as the vendor spells it, with one plain-words line ("DNS Write:
   can add, change or delete DNS records on the zone") and its credential
   level (`read`, `write`, `credential`, `minting`, `root`). The secrets
   card (secrets plan section 5) reads the same table.
2. **Legacy and deprecated groups**: per vendor, each group the vendor
   marks legacy or deprecated, its replacement and the vendor's
   end-of-life date if one is published, refreshed from the vendor's
   permission-group API where one exists. Seeded with Cloudflare's
   **Workers Scripts**, which Cloudflare marks legacy, replaced by the
   Workers roles (Metadata Read-Only, Content Read-Only, Editor and
   Admin, which can also be scoped to named Workers; see
   [Workers authorization](https://developers.cloudflare.com/workers/authorization/workers/)).

## 4. The approval gate

A permission changes in one of three ways, and each reaches the same
card:

1. **A PR changes a declaration.** On merge, the gate sends secret management
   the diff of declarations, as for a secret (secrets plan section 4).
   A scope change on a minted credential becomes one request with both
   halves: the new value and its new scopes.
2. **An IaC apply changes a permission.** The `infra` plan guard gets a
   permission check: each resource type that grants a permission
   (Access policies and groups, API token policies, Auth0 client
   grants, GitHub App installations, environments, collaborators,
   Cloudflare members, sealed grants) is listed in a table, and a plan
   that touches one stops for a pane approval bound to the plan hash.
   This is the same wait as a credential apply (secrets plan section 8);
   a plan that changes no permission doesn't wait.
3. **Someone edits a permission by hand.** We can't forbid dashboard
   edits yet, so they're found: the daily check compares live
   permissions with the declarations and logs **drift** (section 6.4),
   which opens an after-the-fact card. Jim **adopts** it (the card
   writes the PR that changes the declaration, which then goes through
   1) or **reverts** it (the next apply or mint puts the declared
   permissions back).

Until the gate ships, repo decision 0010's second approval in the
`infra-credentials` GitHub environment stands in for 2, and the PR
approval for 1.

## 5. What the permission card shows

Computed by secret management from the declarations, the plan and the vendor's
API, never from text an agent wrote:

1. **One plain line.** "Give `jimhillr-deploy` Workers Editor on
   `jimhillr-pane` and drop Workers Scripts Write".
2. **Why.** The PR, who asked, the commit, or "found by the daily check"
   for drift.
3. **Permissions as a diff**, per subject: added in green, removed in
   red, each with its explanation and level, the resources it's scoped
   to ("every zone" stands out from "jimhillr.com"), and any legacy
   group with its replacement.
4. **Who holds it and who uses it**: the token or account, its targets,
   which stacks, jobs or Workers use it, and its expiry.
5. **Highest level after the change**, and whether it rises. A rise to
   `credential`, `minting` or `root` is never batched.
6. **End-user risk flags**: anything that guards users' data (sign-in,
   Access, product grants), explained in one sentence.
7. **Hashes, folded**: request, plan and commit, so the passkey binds to
   exactly this change.

Buttons: **Approve** (passkey), **Decline** (with a reason, which becomes
an issue file in the PR's project) and **Ask**.

## 6. Regular permission reviews

Approving a change says a permission was right on the day it changed.
Nothing says it is still right months later: a vendor renames or retires
a permission group, a stack stops needing a scope, a token goes unused,
or someone edits it in a dashboard. So every token and account gets a
**permission review**: a scheduled card in pane where Jim confirms, with
a passkey, that its permissions are still safe.

### 6.1 What is reviewed

One subject per row:

1. Every credential in the secrets inventory (secrets plan section 9.1),
   per target.
2. Every **account** that holds permissions on something we run: the
   forge identities (the agent, reviewer and gate Apps and the GitLab
   service accounts), GitHub App installations and their repository
   access, Cloudflare account members and the Access policies that let
   people in, Auth0 machine-to-machine apps, Stripe restricted keys, and
   Jim's own vendor roles (the role only, never a password or recovery
   code).
3. Per-job tokens that are never stored are reviewed as their **policy**
   (the run-matrix row that lets secret management mint them), not one by one.

### 6.2 Cadence by level

The cadence lives in one repo file, `iam/docs/review-cadence.toml`, so
changing it is a PR:

| Level | Every | Grace after due | Why |
| --- | --- | --- | --- |
| `root` | 30 days | 3 days | Can make other credentials |
| `minting` | 30 days | 3 days | Can mint on secret management's behalf |
| `credential` | 60 days | 7 days | Writes or changes other secrets or permissions |
| `write` | 90 days | 14 days | Can change live systems or user data |
| `read` | 180 days | 30 days | Can read, not change |
| account | Its highest level's cadence | Same | An account is as risky as what it can do |

A review also comes due **at once**, whatever the date, when the daily
check finds drift, a legacy or deprecated group, an unapproved write
(secrets plan section 6.4) or a subject unused for twice its cadence.
Reviews of one level that fall due in the same week batch into one card
with one row per subject, each approved or flagged on its own; a `root`
review is never batched.

### 6.3 What the review card shows

1. **Declared versus live.** The declared permissions beside what the
   vendor reports now. Live permissions the declaration doesn't name are
   red (drift); declared ones the live token lacks are amber (the next
   apply or mint adds them).
2. **Legacy and deprecated groups**, with their replacements (section 3).
   A legacy group still works; the card turns it into an issue file in
   the owning project to move to the replacement, not a reason to revoke.
3. **Last used** as the vendor reports it (Cloudflare tokens report
   `last_used_on`; GitHub reports App token use in its audit log), with
   "the vendor doesn't report this" where it doesn't, plus secret management's
   count of per-job mints for a policy. Permissions the vendor's audit
   log shows unused since the last review are flagged as candidates to
   drop.
4. **What it can do, in plain words**, its level, targets and users,
   expiry and last rotation.
5. **History**: the previous review, who approved it, and every change,
   write and drift entry since.

Buttons: **Still safe** (passkey; logs `reviewed`), **Reduce** (writes
an issue file to drop the flagged permissions or move off a legacy
group, and logs `reviewed` with the finding), **Revoke now** (a revoke
request approved on the same tap) and **Ask**.

### 6.4 Drift

The daily check compares each subject's live permissions with its
declaration. Drift logs `drift-detected`, marks the row `drift` and makes
a review due at once, with the adopt or revert choice from section 4.
A hand edit Jim made on purpose, like the 2026-12-12 edit of
`jimhillr-infra-read`, is adopted that way, so the repo stays the source
of truth.

### 6.5 When a review is missed

At the due date the card appears and the weekly human issues digest
lists it. After the grace period:

1. The row becomes `review-overdue` and secret management logs `review-missed`,
   which emails Jim through the observability domain's paging.
2. While overdue, the gate **refuses to widen** the subject: no
   permission added, no new target or resource, no new per-job policy.
   Rotations with unchanged permissions still run, so nothing live
   breaks.
3. At a second missed cadence, a subject the vendor reports **unused**
   since its last review is revoked (logged `revoked`, reason
   `review-missed`), because an unused, unreviewed permission is only
   exposure. A subject in use is never revoked for a missed review, as
   that would break what users rely on; it stays overdue and is paged
   weekly.

### 6.6 Built on the settings checks we have

`standards/settings.toml` already lists each hand-made setting with an
`expect` line and an `every` cadence, and the weekly human issues digest
re-checks them (such as `cloudflare-infra-token-scopes`, every 90 days).
Reviews build on that rather than replacing it: a subject with no IaC
declaration uses its entry's `expect` as the declared side, and the
entry's `every` may only be shorter than its level's cadence. Until the
cards ship, and whenever pane is down, the digest stays the channel for
due checks, and Jim's answer there is logged as a `reviewed` entry once
the log exists. Once a subject has a review card, its digest check
points to the card instead of asking twice.

## 7. The scheduled process (no hidden crons)

No new cron. Secret management's daily Worker cron (secrets plan section
9), defined in its `wrangler.toml` and listed by `chores schedules`, runs
the IAM checks too: read live permissions and last use, compare with the
declarations, refresh the legacy table, and mark reviews due, overdue or
missed. The phase that adds each check names it in secret management's README
and in this domain's user guide.

## 8. Log and inventory

IAM entries go in secret management's change log (hash-chained, signed daily,
exported to the `secrets-log` branch): `permission-requested`,
`permission-approved`, `permission-declined`, `permission-applied`,
`drift-detected`, `review-due`, `reviewed` (outcome `safe`, `reduce` or
`revoke`, approver and passkey id) and `review-missed`. A log of
permissions, like one of values, is a record of what credentials may do,
so it stays within "secret management only issues tokens" (section 12,
choice 3).

The secrets inventory gains a **permissions** view, one row per subject:
declared and live permissions, highest level, last used, last reviewed,
reviewed by and next review due, with these statuses, shown first:

| Status | Meaning |
| --- | --- |
| `drift` | Live permissions differ from the declaration |
| `review-overdue` | Past its grace period; widening refused |
| `review-due` | A review is open and within its grace period |
| `legacy-scope` | Holds a group the vendor marks legacy or deprecated |
| `unused` | The vendor reports no use for twice the cadence |
| `ok` | Matches its declaration and its review is current |

## 9. Vendor seats

IAM adds no vendor. It reads each vendor's permission APIs and uses the
seats the secrets plan chose for the approval UI, log and secret management
(secrets plan section 10). Each vendor we hold permissions at needs a
reader; a vendor with no permission API is reviewed from its
`settings.toml` entry only, and the card says so.

## 10. Phases

Each phase is one issue file under the epic `iam / Permission approvals
and reviews` in [iam/issues/](../../issues/). Phases 2 and 3 need secrets
phases 1 (log and inventory) and 2 (cards and passkeys).

| Phase | Outcome | Gate to leave it | Issue |
| --- | --- | --- | --- |
| 0. Domain and declarations | This domain, its rules and decision; every account declared (IaC or settings check); the permission explanation and legacy tables; an `iam` actor | Every live token and account has a declaration | [permissions-0-declarations.md](../../issues/permissions-0-declarations.md) |
| 1. Drift and legacy check | Daily read-only check of live permissions and last use against the declarations, in secret management cron; drift and legacy findings as issue files until the log exists; the permissions view of the inventory | A week of daily checks with every finding filed | [permissions-1-drift-check.md](../../issues/permissions-1-drift-check.md) |
| 2. Approval gate | The plan guard's permission check; permission cards in pane; IaC applies and declaration changes that touch a permission wait for a passkey; drift adopt or revert | Two weeks with every permission change approved in pane | [permissions-2-approval-gate.md](../../issues/permissions-2-approval-gate.md) |
| 3. Regular reviews | `review-cadence.toml`, review cards, batching, the missed-review rules, digest and settings check hand-off | Every subject has one review in pane, and a drill with a review left past its grace pages Jim and refuses a widening | [permissions-3-regular-reviews.md](../../issues/permissions-3-regular-reviews.md) |
| 4. Least privilege | Unused permissions dropped from review findings; legacy groups moved to replacements; permissions scoped to named resources where vendors allow | No `legacy-scope` row older than 30 days | [permissions-4-least-privilege.md](../../issues/permissions-4-least-privilege.md) |

Phase 0 and phase 1 can start now; phase 1 writes issue files until the
log exists.

## 11. Cost at scale

Projects now: 37 with a `docs/project.toml` (2026-12-12). Subjects now:
about 35 stored credentials and about 15 accounts. At the cadences in
section 6.2 that's about 20 review rows a month, batched by level into
about 4 to 6 cards, plus about 10 permission-change cards a month (today
alone had 3 scope changes). The daily check makes one vendor API call
per subject.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 37 | $0: secret management's existing cron, Durable Object and pane on Workers Free | Cloudflare API about 50 calls a day against 1,200 per 5 minutes; GitHub well under 5,000 an hour. Jim: about 15 cards a month. | About 6 PRs over phases 0 to 4, then near zero |
| 5x | 185 | $0 | About 150 subjects: about 60 review rows and 50 change cards a month; accounts and roots barely grow | Each new credential declares its scopes in its `docs/secrets.toml` already |
| 100x | 3,700 | $0 on free plans | Jim's attention: about 2,500 subjects and 1,000 review rows a month. `read` rows matching their declaration pass by policy and are only logged; `write` and above are reviewed per product by that product's own reviewer once products have their own people (products are separate companies). Vendor calls about 2,500 a day, spread over the day under rate limits. | Same; the explanation and legacy tables grow with vendors |

## 12. Choices for Jim

Approving this plan's PR accepts the recommended option for each.

1. **Review cadence by level.** Recommended: `root` and `minting` every
   30 days, `credential` 60, `write` 90, `read` 180, an account at its
   highest level's cadence, and at once on drift, a legacy group or long
   disuse. Alternative: everything every 90 days, matching today's
   settings checks (simpler, but roots wait three times as long).
2. **What a missed review does.** Recommended: after the grace period,
   page Jim and refuse to widen; at a second miss, revoke only what the
   vendor reports unused; never revoke what's in use. Alternative: only
   page and list it.
3. **Where the gate runs.** Recommended: in secret management and pane,
   beside value approvals, so one passkey verifier, one log and one card
   serve both, and widen secret management rule to "secret management issues tokens and
   records what tokens and accounts may do". Alternative: a separate
   `iam` Worker with its own log and passkey check (twice the code and
   two cards for one scope change).

## 13. Downsides

- **More cards for Jim.** About 15 a month now. Batching and "nothing
  flagged" short cards keep each one quick; at 100x it needs policy
  approval for `read` and more reviewers.
- **Reviews can become rubber stamps.** The card leads with what changed
  since the last review and anything flagged, so a tap means something.
- **Last-used data is uneven.** Some vendors don't report it; the card
  says so rather than guessing, and only a vendor-reported "unused" can
  lead to an automatic revoke.
- **Dashboard edits are found, not prevented**, within a day.
- **Secret management carries more.** A secrets outage stops permission approvals
  as well as secret writes; applies that change no permission still run.
