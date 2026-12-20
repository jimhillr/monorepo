# Plan: move minting, secret writes and their approvals off GitHub, into secret management and pane

- Status: Proposed (Jim approves it by approving its PR)
- Date: 2026-12-12
- Amended: 2026-12-12, section 9.2 (permissions belong to IAM).
- Asked by: Jim, 2026-12-12: "As a part of our long term goal of making
  GitHub only a forge, can we make a plan to migrate our infra minting and
  secrets management off of GitHub. I think I'd rather do approvals in pane
  with much clearer information about what I'm approving. We can track
  these changes in some change log as a part of our secret management service I
  think?" Then: "As a part of the secret approval redesign I think every
  single secret that is ever written by any user need to go through an
  approval flow in secret management/pane and we should be able to track it. That
  includes root credentials."
- Decision: [secrets 0004](../decisions/0004-mint-and-approve-in-pane.md)
- Builds on: [the secrets vision](2026-11-secrets-vision.md) (sections 4.4
  to 4.7 already sketch passkey approvals and the run matrix),
  secrets decisions [0001](../decisions/0001-secrets-domain.md),
  [0002](../decisions/0002-broker-hardening.md) and
  [0003](../decisions/0003-declared-secrets-named-by-kind.md), repo
  decisions [0010](../../../standards/docs/decisions/0010-credential-second-approval.md)
  (second approval for credentials) and
  [0011](../../../standards/docs/decisions/0011-mint-secrets-by-workflow.md)
  (mint by workflow), [forge decision 0009](../../../forge/docs/decisions/0009-private-github.md)
  (CI off forge runners), [risk decision 0003](../../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)
  (just-in-time access, live writes only through IaC) and
  [pane decision 0001](../../../pane/docs/decisions/0001-internal-sign-in.md)
  (internal sign-in through Cloudflare Access).

## 1. Summary

Today three things about secrets live on GitHub: the **mint** (the Infra
Mint workflow running `infra/scripts/mint.sh`), the **approval** (GitHub
environment reviews on `infra-credentials`, for Infra Mint and for Infra
Apply's credential runs), and the **record** (GitHub's run logs and
environment history, which say little and expire). GitHub's rule since
2026-12-06 is that it is only a forge, so all three move:

1. **What to mint is declared in the repo**, in `infra/docs/secrets.toml`
   (decision 0003's file), with each credential's vendor, scopes, targets,
   lifetime and rotation. A merged change to it becomes one change request
   automatically. Nobody types workflow inputs again.
2. **Every secret write needs an approval in pane and is tracked in the
   secret management's change log.** That covers minted tokens, rotations, scope
   changes, credential applies, and every value a person writes by hand,
   **root credentials included** (Jim, 2026-12-12). Jim approves with a
   passkey tap on a page that says in plain words what he is granting.
3. **Secret management (`jimhillr-secrets`) runs the mint and keeps the log.**
   Roots move into Cloudflare Secrets Store, bound only to secret management. The
   Infra Mint workflow, `mint.sh` and the `infra-credentials` environment
   retire. GitHub keeps hosting git, review and CI.
4. **A full inventory of every secret** that exists, when it was last
   rotated and who approved it, computed every day from the declarations,
   the live targets and the change log, on pane and as a file (section
   9.1; Jim, 2026-12-12).

## 2. Why now: what went wrong on 2026-12-12

- **Copy-pasted inputs.** Jim ran Infra Mint several times today, each
  time typing the secret names to rotate into the `rotate` input by hand,
  after PRs [#1449](https://github.com/jimhillr/monorepo/pull/1449) (new
  Auth0 read scopes `read:branding` and `read:custom_domains`),
  [#1465](https://github.com/jimhillr/monorepo/pull/1465) (dropping
  `create:branding`, which isn't an Auth0 scope, after a mint failed on
  it) and [#1470](https://github.com/jimhillr/monorepo/pull/1470) (the
  deploy token's new home). The PR already said exactly what changed; the
  workflow made Jim say it again.
- **Read-scope gaps broke every plan.** A stack started reading a
  resource its read token had no scope for. The token is shared by every
  stack, and the scope only took effect after the next mint, so plans
  failed for all stacks, on every PR, until Jim ran a mint. Nothing
  checked before merge that the read credential could read what the
  stacks now read.
- **The approval said nothing.** GitHub's environment review shows the
  workflow name, the branch and a button. It doesn't say which secrets
  will change, which scopes are added or removed, where the values go,
  or what a plan will create or delete.
- **No lasting record.** What was minted when, with which scopes, and who
  approved it is spread over run logs that expire after 90 days.

## 3. Goals

1. One approval per change, in pane, that a person can judge in under a
   minute from a phone (section 5).
2. Every write of a secret value, by any person or machine, to any place
   we keep one, goes through that approval and lands in the change log.
   No exceptions for roots; a break-glass write is logged and approved
   after the fact (section 6.4).
3. A merged PR is the only way to change what gets minted, and the PR's
   CI proves the change will work before it merges (section 7).
4. Nothing about minting, approving or recording depends on GitHub, so a
   GitHub suspension or outage doesn't stop a rotation.
5. Rust only, Cloudflare first, $0 on free plans, post-quantum where we
   choose the algorithm.

## 4. The flow

```mermaid
sequenceDiagram
    participant PR as PR on a forge
    participant Gate as Gate (only writer of main)
    participant Secret management as Secret management (jimhillr-secrets)
    participant Pane as pane (behind Access)
    participant Jim as Jim (passkey)
    participant Target as Target secret (Secrets Store, Worker secret, forge CI secret)
    PR->>Gate: change to infra/docs/secrets.toml or infra/src lands on main
    Gate->>Secret management: change request: commit, diff of declarations, plan hash
    Secret management->>Secret management: classify (scopes added and removed, targets, level), log "requested"
    Secret management->>Pane: pending request with its summary
    Jim->>Pane: reads summary, taps passkey
    Pane->>Secret management: signed approval record (request hash, nonce, 30 min expiry)
    Secret management->>Secret management: verify signature, log "approved"
    Secret management->>Target: mint at the vendor and write the value (never logged)
    Secret management->>Secret management: log "written" with value fingerprint and expiry
    Secret management->>Pane: done, or failed with the vendor's error in plain words
```

The same request, approve, write and log steps apply to a value a person
types into pane (section 6) and to an Infra Apply run that changes a
credential (section 8). Only the first step differs.

## 5. What Jim sees before he approves

One card per change request, newest first, on pane's **Approvals** page.
It replaces the GitHub environment review. Everything on it comes from the
secret management, which computed it from the declarations and the plan, not from text
an agent wrote.

1. **One line in plain words.** "Give `CLOUDFLARE_INFRA_READ_TOKEN` DNS
   Read on every zone, and rotate it" or "Jim writes a new
   `STRIPE_SECRET_KEY` for `jimhillr-sponsor`".
2. **Why.** The PR link, its title, who asked for it, and the commit. For
   a hand-written value, the reason the writer typed.
3. **Scopes, as a diff.** Per credential: added in green, removed in red,
   unchanged folded. Permission group names as the vendor spells them,
   each with a one-line explanation from a table secret management keeps ("DNS
   Write: can add, change or delete DNS records on the zone").
4. **Where the value goes and for how long.** Each target (Secrets Store,
   a Worker's secret, a forge CI secret), its credential level (`read`,
   `write`, `credential`, `minting`, `root`), the token's expiry, and
   whether the old value is revoked.
5. **For an apply: the plan in plain words.** Counts of create, update,
   replace and delete; then each change that touches a review domain
   other than `change` named on its own line ("deletes D1 database
   `cookbook-prod`", "grants Access to a new email"), with the plan guard
   report (IAC-001 to IAC-006) and the plan diff folded underneath.
6. **Cost and end-user risk flags.** Whether anything paid turns on (from
   the project's `docs/cost.toml` and `standards/limits.toml`), and
   whether the change touches anything that guards users' data (auth,
   Access, CSP, retention). A flag explains itself in one sentence.
7. **What happens if he declines.** For example "plans keep failing for
   the cloudflare stack until this is approved".
8. **Hashes, folded.** Request hash, plan hash, commit SHA and the signed
   policy bundle hash, so the approval binds to exactly this content.

Buttons: **Approve** (passkey tap), **Decline** (with a reason, which goes
to the log and back to the PR's thread as an issue file), and **Ask** (opens
a question to the agent that made the PR). A request expires after 7 days
unapproved and is logged as expired.

One merged PR makes one request, however many secrets it touches. Today's
four mint runs would have been one or two taps.

## 6. Every secret write goes through pane (Jim, 2026-12-12)

### 6.1 Writes secret management makes

Mints, rotations and scope changes from the declarations (section 4). The
secret management writes each value straight from the vendor's response into its
targets, as `mint.sh` does today, and the value is never logged, stored in
the change log or shown to anyone.

### 6.2 Writes a person makes

Some values only a person can make: vendor bootstrap tokens, the GitHub
App private keys, Stripe keys, a GitLab service account token, the first
roots. Today Jim pastes them into GitHub or the Cloudflare dashboard. With
this plan he writes them in pane instead:

1. On pane's **Write a secret** page (behind Access, pane decision 0001)
   he picks a **declared** name and target from `docs/secrets.toml`. A
   name that isn't declared can't be written; declaring it is a PR.
2. He pastes the value. pane encrypts it in the browser before it leaves
   the page: ML-KEM-768 to secret management's public key, then AES-256-GCM (the
   RustCrypto `ml-kem` and `aes-gcm` crates in pane's WebAssembly). The
   connection is also hybrid post-quantum TLS at Cloudflare's edge.
3. Secret management holds the ciphertext for at most 30 minutes, in the request,
   and makes the approval card (section 5): who wrote it, the target, the
   reason, and whether it replaces a value (and so should be rotated at
   the vendor too).
4. Approval is a passkey tap on that card. When the writer is also the
   approver (Jim, today), it's still a second, separate step after
   reviewing the summary, so a wrongly picked target is caught. Once a second
   person holds a role, a `root` level write needs an approver who isn't
   the writer.
5. Secret management decrypts, writes to the target, discards the plaintext and
   the ciphertext, and logs a fingerprint (section 9).

This keeps the "key lives only in its target secret" rule: the value goes
from the vendor's page, through pane, to its one target, in one sitting,
and nowhere else keeps it.

### 6.3 Roots

Roots (the token-making Cloudflare token, the GitHub App keys, Auth0
management credentials, secret management's own signing keys) are `root` level.
They live in Secrets Store, bound only to secret management
([vision 4.5](2026-11-secrets-vision.md#45-where-roots-live)). Writing or
rotating one is a request like any other, with the strictest card:
always Jim, never batched, and the card names every credential the root
can make.

### 6.4 Writes outside pane, and break-glass

A person can still write a value in a vendor's dashboard: the vendors
don't let us forbid it yet (declared-secrets phase 5 checks whether any
can). So:

- **Detect.** The daily live audit
  ([declared-secrets phase 2](../../issues/declared-secrets-2-live-audit.md))
  also reads each target's last-updated time and compares it with the
  change log. A value changed with no `written` entry is an **unapproved
  write**: it opens a FIX whose runbook treats it as leaked (rotate
  through pane), and secret management alerts Jim.
- **Break-glass.** The first root (the token that lets secret management write
  to Secrets Store) can't come through secret management, and a secrets outage
  could need a dashboard write. Each is done from a runbook, then
  recorded in pane as a `break-glass` request that Jim approves after the
  fact, so it is still in the log. The audit closes its FIX once that
  entry exists.

## 7. Declarations and pre-merge checks (fixes today's pain first)

1. **`infra/docs/secrets.toml` declares every minted credential**: name,
   vendor, permission groups or scopes, targets, level, lifetime and
   rotation, in decision 0003's format plus `scopes` and `mint` fields.
   `mint.sh`'s hard-coded `WHERE`, `CF_*_PERMS` and `AUTH0_*_SCOPES` move
   there.
2. **`mint.sh` becomes `infra mint`**, a subcommand of the `infra` admin
   CLI in Rust (QUAL-404), reading the declarations.
3. **What to mint comes from the diff.** Infra Mint (while it still
   exists) works out which credentials a merged commit added, changed the
   scopes of, or moved, and mints exactly those. The free-text `rotate`
   input goes; Jim still approves the run.
4. **A read-scope check in PR CI.** `infra scopes --check` maps each
   resource type the synthesized stacks read to the permission groups and
   Auth0 scopes it needs, and fails the PR when a stack's read credential
   doesn't declare them. The PR then adds the scope in the same change,
   and the mint lands right after merge.
5. **One read credential per stack.** So a scope change for one stack
   never breaks another stack's plans. Secret management's per-job read tokens
   (secrets phase 2) make this free later; until then it's a few more
   declared tokens.

## 8. Applies

Infra Apply's credential runs wait today for Jim in the `infra-credentials`
environment. In phase 3 the apply job asks secret management for its apply token,
sending the saved plan and the guard report. Secret management classifies the
plan ([vision 4.7](2026-11-secrets-vision.md#47-keeping-jim-in-control-of-routine-minting)):
when every touched cell of the run matrix is `auto`, it mints a 15-minute
token bound to the plan hash; otherwise it opens an approval card
(section 5) and mints only after Jim's passkey record for that plan hash.
The job polls for at most 10 minutes, then stops with "waiting for Jim in
pane"; after the approval, the gate re-dispatches the run on whichever
forge it came from. Once applies run on deploy's own compute (forge
decision 0009), nothing waits on a forge runner at all.

## 9. The change log

Part of secret management, as Jim suggested, because secret management is the only thing
that sees every request, approval and write; it stays within "secret management
only issues tokens" because it records only its own actions.

- **Entries.** One per event: `requested`, `approved`, `declined`,
  `expired`, `written`, `revoked`, `failed`, `unapproved-write`, `break-glass`
  and `recorded` (a rotation done outside our reach, such as a recovery
  code). Each has the time, request id, credential name, target, level, scopes before and after (names only), who asked (PR, commit, or
  person), who approved and with which passkey id, the plan or request
  hash, expiry, and a **fingerprint** of the value: HMAC-SHA-384 under a
  secret management key in Secrets Store, so we can tell which value is live without
  storing anything that reveals it. Never a value.
- **Tamper-evident.** Entries are hash-chained (SHA-384 of the previous
  entry), and secret management signs each day's head with ML-DSA-65 (the
  RustCrypto `ml-dsa` crate, built for wasm). A verifier in `chores`
  checks the chain and signatures.
- **Where it lives.** In secret management's SQLite-backed Durable Object, which
  it already uses for sessions: runtime writes faster than the gate lands
  PRs are why files can't be the primary here (AGENTS.md "Files before
  databases"; decision 0004 says so). A copy goes to the repo every day,
  as JSON Lines on a `secrets-log` data branch on both forges (like the
  `claims` branch), so agents and pane read it as files and a secret management service loss
  loses at most a day. That export is a Worker cron in secret management's
  `wrangler.toml`, listed by `chores schedules` (no hidden crons).
- **Retention.** 400 days in the Durable Object; forever in git.
- **Shown in pane** as a **Changes** page: filter by credential, target,
  person or PR.
- **Alerts** (closing [service-audit-log-and-alerts](../issues/service-audit-log-and-alerts.md)):
  an unapproved write, a refused `credential` or `root` request, a request
  from a caller the policy doesn't name, or a chain that fails to verify
  emails Jim through the observability domain's paging.

### 9.1 The inventory of every secret (Jim, 2026-12-12)

Jim: "this new feature should include a full inventory of every secret
that exists and when it was rotated and who approved it."

The inventory is computed, never hand-kept, from three sources joined by
name and target:

1. **What should exist:** every project's `docs/secrets.toml`
   (decision 0003), plus the account recovery items in
   [docs/vault/](../vault/README.md). Those stay in Jim's Bitwarden and
   never pass through pane, so Jim records each rotation in pane as a
   `recorded` entry he approves, with no value and no fingerprint.
2. **What does exist:** the daily live audit's list of names in every
   target (Secrets Store, Worker and Pages secrets, GitHub repository and
   environment secrets, GitLab CI variables), names and last-updated
   times only.
3. **What happened to each:** the change log.

One row per secret in each target, with: name, target, owning project,
level, scopes, created, **last written and last rotated** (time and
fingerprint), **who approved that write** (and who asked for it, with the
PR or reason), expiry, rotation cadence and **next due**, and a status:

| Status | Meaning |
| --- | --- |
| `ok` | Declared, live, and its last write has an approved log entry |
| `before-the-log` | Written before phase 1, so no approver is known; cleared by its next rotation through pane |
| `unapproved-write` | Changed with no log entry (section 6.4): treat as leaked |
| `overdue` | Past its rotation date |
| `missing` | Declared but not in its target |
| `undeclared` | In a target but in no `docs/secrets.toml` |

Per-job tokens that are never stored aren't rows; the inventory shows
their daily mint counts per credential level.

It is shown on pane's **Inventory** page (filter by status, project,
target or level; `overdue`, `unapproved-write` and `before-the-log` first)
and written every day as `inventory.json` on the `secrets-log` branch, so
agents and the weekly digest read it as a file. It replaces the hand-kept
dates in [secret-rotation.md](../../../standards/docs/secret-rotation.md)
and `last_rotated` in the vault files once every row has left
`before-the-log`. The goal is that within one rotation cycle of phase 3,
every secret we hold has a named approver.

### 9.2 Permissions belong to IAM (2026-12-12)

This plan approves and logs secret **values**. What a value or an
account may do, its **permissions**, is the other half, owned by the
IAM domain ([iam decision 0001](../../../iam/docs/decisions/0001-iam-domain.md),
[plan](../../../iam/docs/plans/2026-12-permission-approvals-and-reviews.md);
Jim, 2026-12-12: "secret approval is only one half of it, we also need
permission approval"). IAM uses this plan's cards, passkey records,
change log, inventory and daily cron rather than building its own: a
change to a value and its scopes is one card, IAM's entries go in the
same log, and the inventory gains IAM's permissions view and regular
review dates.

## 10. Vendor seats (two SaaS and one self-hosted)

| Piece | Seat 1 (SaaS) | Seat 2 (SaaS) | Seat 3 (self-hosted) |
| --- | --- | --- | --- |
| Root store | Cloudflare Secrets Store: `on` from phase 4 | Bitwarden Secrets Manager free plan (3 machine accounts, 3 projects): `named`, a candidate until Jim signs it off | OpenBao on our own nodes: `named` ([vision 7](2026-11-secrets-vision.md#7-later)) |
| Change log | Secret management Durable Object: `on` from phase 1 | The `secrets-log` data branch on GitHub and GitLab (both forges hold it): `on` from phase 1 | The same branch on Forgejo once it is our third forge: `named` |
| Approval UI and secret management | pane and secret management on Cloudflare Workers: `on` | none: approvals are passkey-signed records any copy of secret management can verify, so a second host only needs to run the same code | Secret management on our own nodes ([roadmap phase 5](../roadmap.md)): `named` |

Phase 5 fills in the root store and secret management rows of the
[vendor register](../../../reliability/docs/vendors.md) (row 11 today says
"values minted by Infra Mint" into GitHub and Cloudflare secrets).

## 11. Post-quantum

- **Ours, post-quantum:** ML-KEM-768 for values typed into pane, ML-DSA-65
  for the change log's daily signatures, SHA-384 chains and HMAC-SHA-384
  fingerprints, AES-256-GCM. TLS is Cloudflare's hybrid X25519MLKEM768.
- **Classical exceptions**, to add to the cryptography inventory with a
  review date: WebAuthn passkeys (ES256 or Ed25519; no browser or
  authenticator offers ML-DSA passkeys yet), Cloudflare Access JWTs
  (RS256), GitHub App JWTs (RS256) and the forges' OIDC tokens. Review
  each when its vendor ships a post-quantum option.

## 12. What stays on GitHub

Git hosting, review and CI runners (until forge decision 0009 moves CI),
like GitLab. While GitHub CI still runs jobs that read a stored secret,
that secret's target may be a GitHub environment or repository secret, and
secret management writes it there through the infra GitHub App; that's using
GitHub as a forge's CI, not as a secrets manager, and those targets go as
jobs move to secrets-minted per-job tokens (secrets phase 2 and 3).

## 13. Phases

Each phase is one issue file under the epic
`secrets / Mint and approve in pane` in [secrets/issues/](../../issues/).
Every phase that changes a credential path is a `credential-change` PR
under decision 0010.

| Phase | Outcome | Gate to leave it | Issue |
| --- | --- | --- | --- |
| 0. Declare and check | `infra/docs/secrets.toml` drives minting; `infra mint` in Rust replaces `mint.sh`; Infra Mint mints what the merged diff changed with no typed inputs; `infra scopes --check` fails a PR whose stacks read beyond their read credential; one read credential per stack | A scope change lands and mints with one approval and no typed input; a PR with a scope gap fails CI | [mint-in-pane-0-declarations-and-scope-check.md](../../issues/mint-in-pane-0-declarations-and-scope-check.md) |
| 1. Change log | Secret management change log (hash chain, ML-DSA daily signatures, fingerprints), Infra Mint and secret management's own mints write to it over OIDC, daily export to `secrets-log`, alerts; pane **Changes** page read-only; the inventory (section 9.1) as `inventory.json` and pane's **Inventory** page, with every existing secret starting as `before-the-log` | Every mint since the phase landed is in the log and the chain verifies in `chores` | [mint-in-pane-1-change-log.md](../../issues/mint-in-pane-1-change-log.md) |
| 2. Approve in pane | Approval cards (section 5) and passkey approval records; the env gate in Infra Mint and Infra Apply accepts a secrets record and the GitHub environment review is dropped; Jim registers his passkey (human task with runbook) | Two weeks of mints and credential applies approved only in pane | [mint-in-pane-2-approvals.md](../../issues/mint-in-pane-2-approvals.md), with the UI in [pane's passkey page issue](../../../pane/issues/secrets-passkey-approval-page.md) |
| 3. Every write through pane | **Write a secret** page with in-browser ML-KEM encryption; every hand write (Stripe, GitLab, App keys) moves to it; the live audit flags unapproved writes; break-glass runbook | A month with no unapproved write left open, and every inventory row past `before-the-log` within one rotation cycle | [mint-in-pane-3-every-write-through-pane.md](../../issues/mint-in-pane-3-every-write-through-pane.md) |
| 4. Secret management mints, roots in Secrets Store | Roots in Secrets Store bound only to secret management; secret management runs the mint; Infra Apply's credential runs get plan-bound tokens from it; Infra Mint, `infra mint`'s GitHub writer for roots and the `infra-credentials` environment retire; decision 0011 superseded | No root in any GitHub secret; Infra Mint deleted | [mint-in-pane-4-service-mints-roots.md](../../issues/mint-in-pane-4-service-mints-roots.md) |
| 5. Other seats | Root store seat 2 and 3 designed and off, vendor register row 11 updated, the triggers that would turn them on | Register row reviewed by the reliability actor | [mint-in-pane-5-other-seats.md](../../issues/mint-in-pane-5-other-seats.md) |

Phase 0 is independent and fixes today's pain; it can start at once.
Phases 1 and 2 overlap with
[service-audit-log-and-alerts](../issues/service-audit-log-and-alerts.md),
[service-roots-not-in-secrets-store](../issues/service-roots-not-in-secrets-store.md)
and [secrets phase 3](../issues/secrets-phase-3-write-and-credential-levels.md),
which now point here.

## 14. Cost at scale

Projects now: 37 with a `docs/project.toml` (2026-12-12). Stored secrets
today: about 15 minted plus about 20 written by hand. Change requests:
about 30 a month now (today alone made 4 mint runs); per-job mints about
40 a day once secrets phase 2 lands.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 37 | $0: Workers Free, Durable Objects SQLite on Workers Free (5 GB per account, free plan storage not billed), Secrets Store (no charge listed while in beta; check before phase 4) | Secrets Store about 20 roots of 100 per account (20%). Durable Object requests well under 100,000 a day. Change log about 1,300 rows a month, under 2 MB. | About 8 PRs over phases 0 to 4 (phase 0 is 2), then near zero |
| 5x | 185 | $0 | Secrets Store about 30 roots: roots don't grow with projects, since product runtime secrets stay their own Worker secrets (writes to them still go through pane and the log). About 150 change requests a month, 200 mints a day. | Each new project declares its secrets in its `docs/secrets.toml` |
| 100x | 3,700 | $0 on free plans; if Secrets Store prices per secret at GA, roots stay about 30, so a few dollars at most | Jim's attention, not a vendor: about 3,000 change requests a month is too many taps. Routine rotations with unchanged scopes batch into one card a week, and per-job tokens are policy-approved (vision 4.7) and only logged. Change log about 150,000 rows a month: 400-day retention keeps the Durable Object under 1 GB, and the git export keeps change entries daily but per-job mints only as daily counts. Durable Object requests about 5,000 a day of 100,000. | Same; the classifier table grows when a vendor adds permission groups |

GitHub Actions minutes drop slightly (no mint runs). Bitwarden and OpenBao
stay off, so $0.

## 15. Downsides

- **Secret management becomes the only way to write a secret.** If it's down,
  no rotation or hand write happens; running products are unaffected,
  since none calls it. Break-glass (section 6.4) covers an emergency, at
  the price of an after-the-fact entry.
- **pane becomes a credential surface.** Its approval and write pages
  must stay behind Access with short sessions (zero-trust phase 4), and a
  pane bug could show a misleading summary. Secret management computes every
  summary, signs the request hash the passkey signs, and a change to the
  secret management or to the summary code is a `minting` change.
- **Passkeys are classical crypto** (section 11), and losing Jim's passkey
  means a dashboard recovery. The runbook keeps a second passkey on a
  separate device.
- **Dashboard writes can't be prevented yet, only detected within a
  day.** The live audit treats them as leaks.
- **Secrets Store is still in beta**, so its limits or pricing could
  change; seat 2 is named for that reason.
- **More approvals at scale** need batching rules Jim agrees to (section
  16, question 2).

## 16. Choices for Jim

Approving this plan's PR accepts the recommended option for each.

1. **Does a person writing their own value also approve it?** Recommended:
   yes for now, as a separate passkey step after reviewing the card; once
   anyone else holds a role, `root` writes need an approver who isn't the
   writer.
2. **Routine rotations with unchanged scopes.** Recommended: batch them
   into one card a week that Jim approves with one tap. Alternative:
   policy-approved and only logged, like per-job tokens.
3. **Phase 0 starts now**, before the rest, because it fixes the typed
   inputs and the scope gaps without waiting for pane. Recommended: yes.
