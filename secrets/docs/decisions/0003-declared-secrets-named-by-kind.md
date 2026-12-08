# 0003. Declare every secret, name it by kind, and let IaC make the slot

- Status: Accepted (Jim, decision card, 2026-12-08 23:13 UTC: "Reserved suffix set (recommended)")
- Date: 2026-12-08
- Deciders: Jim
- Asked by: Jim, 2026-12-08: "Maybe we implement some convention for env variables such that we know by the name of the variable if it should be secret. Something like suffix of '_S' or something. That would allow us to audit every secret that we have and if it is a secret. We should also have our IaC created secrets if they don't exist with dummy values so that we could eventually restrict humans from every creating a variable. Humans should only ever populate a value."
- Number: project-local, like [0001](0001-secrets-domain.md) and [0002](0002-broker-hardening.md).
- Related: secrets [0001](0001-secrets-domain.md) point 3 (every secret listed in its owning domain's `secrets.toml`), the [stance](../stance.md), [risk decision 0003](../../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md) (JIT zero trust, agents write live only through IaC), repo decisions [0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md) (IaC) and [0011](../../../standards/docs/decisions/0011-mint-secrets-by-workflow.md) (mint by workflow), [secret rotation](../../../standards/docs/secret-rotation.md).

## Context

On 2026-12-08 the Stripe portal key for `jimhillr-sponsor` was added in
the Cloudflare dashboard as a plain **Text** variable instead of a
**Secret**. The next `wrangler deploy` wiped it, because plain variables
come from the Worker's config file, and until then its value sat readable
in an old Worker version. Nothing in the name `STRIPE_PORTAL_KEY`, the
dashboard or our checks said it had to be a secret, and the slot did not
exist yet, so a person had to create it and pick its type by hand.

Two gaps let that happen:

1. **Nothing declares which names are secrets.** Decision 0001 point 3
   says each owning domain lists its secrets in a `secrets.toml`, but no
   project has one yet, and no check compares what is live with what we
   meant.
2. **People create slots, not only values.** Every runbook that makes a
   key says "Add, type Secret, name ..." in a vendor dashboard. The type
   is a choice a tired person can get wrong, and a name typed by hand can
   drift from the one the code reads.

What we have today (repo scan, 2026-12-08): 27 names read as
`secrets.*` in GitHub workflows, about 45 secret names across Workers,
GitHub and GitLab. 18 of the 27 GitHub ones already end in `_TOKEN`,
`_KEY`, `_SECRET` or `_PASSWORD`. Of the other 9, two are real secrets
(`TOFU_STATE_PASSPHRASE`, `ANDROID_KEYSTORE_BASE64`) and seven are not
secret at all (`*_CLIENT_ID`, `*_DOMAIN`, `CLOUDFLARE_ACCOUNT_ID`). No
plain variable in any `wrangler` config uses a secret-like suffix. The
repo already uses `_S` as a unit (`SKEW_S`, seconds).

## Options considered

### Naming

| Option | Clear at a glance? | Renames now | Clashes |
| --- | --- | --- | --- |
| A. **`_S` suffix** (Jim's first idea) | No: `_S` reads as seconds or a plural; nobody in a dashboard would guess it means secret | About 45, every secret, including names tools read by default | `SKEW_S` already means seconds; `CLOUDFLARE_API_TOKEN` (read by `wrangler`) and `GITHUB_TOKEN` (reserved by Actions) can't be renamed |
| B. **One suffix, `_SECRET`** for everything | Yes | About 40, same tool-default clashes | `CLOUDFLARE_API_TOKEN_SECRET` reads oddly; still breaks tool defaults |
| C. **A reserved suffix set**: `_SECRET`, `_TOKEN`, `_PASSWORD`, `_PASSPHRASE`, `_KEY` always mean secret, and a plain variable may never end in one | Yes, they are the words vendors already use | 1 (`ANDROID_KEYSTORE_BASE64`) | `_KEY` also names public keys; two exact exceptions cover it (`_PUBLIC_KEY`, `_PUBLISHABLE_KEY` are plain) |

All three cost $0 in money; they differ in rename effort and how often a
person reads the name right.

### Who makes the slot

| Option | Value in IaC state? | Wipe or overwrite hazard | Fits our rules? |
| --- | --- | --- | --- |
| D. **OpenTofu resources** with a placeholder value and `ignore_changes` on it | The placeholder, marked sensitive, so the IAC-002 guard needs an exception | A `destroy` or a moved resource deletes the real value; Workers secrets in OpenTofu fight `wrangler deploy` for the script | Weak: rule "no secret in state" needs a carve-out |
| E. **A create-only ensure step** in the existing deploy and Infra jobs: list the names a target holds, create each declared name that is missing with a placeholder, never read, update or delete a value | Nothing in state; no state at all | None: it can only add a missing name | Yes: it runs in Push Main CI/CD or Infra with per-job credentials, so it is the IaC path of risk decision 0003, not a hand write |

## Decision

Adopt **C** and **E**, in phases, each phase one issue file under the
epic `secrets / Declared secrets` in [issues/](../../issues/).

1. **The declaration is the source of truth, the name is the warning
   label.** Each owning project lists every secret and every plain
   variable whose name could be mistaken for one in its
   `docs/secrets.toml` (decision 0001 point 3's file, one per project, no
   central list): name, `kind` (`secret` or `plain`), targets (for
   example `cloudflare-worker:jimhillr-sponsor`,
   `github-env:infra-credentials`, `gitlab-project`), credential level,
   rotation and runbook. Never a value.
2. **Names say their kind (option C).** A name ending in `_SECRET`,
   `_TOKEN`, `_PASSWORD`, `_PASSPHRASE` or `_KEY` must be stored as a
   secret everywhere it lives (Worker secret or Secrets Store binding,
   GitHub secret, GitLab masked and protected variable). A plain variable
   may not end in one, except `_PUBLIC_KEY` and `_PUBLISHABLE_KEY`. Names
   a tool fixes for us (`GITHUB_TOKEN`, `CI_JOB_TOKEN`) already comply.
   `ANDROID_KEYSTORE_BASE64` is renamed `ANDROID_KEYSTORE_SECRET`.
   **The rule works both ways (Jim, 2026-12-08: "Ensure in the env
   variable as secrets work that it is not possible to make a secret that
   doesn't fit the reserved set").** A secret whose name doesn't end in
   the set is refused everywhere we control: a `kind = "secret"`
   declaration with such a name fails the audit, the ensure step (point 5)
   only creates declared names so it can never make one, the static check
   fails any workflow or config that reads one, and the live audit opens a
   FIX for any that exists. The seven non-secret values now stored as
   GitHub secrets (the Auth0 client IDs and domains and
   `CLOUDFLARE_ACCOUNT_ID`) move to GitHub variables. No vendor lets us
   reject a name pattern when a person types one in its dashboard, so that
   path is caught by the daily audit until phase 5 finds a way to block it.
3. **An audit checks declared, named and live agree** (a new SEC rule in
   [security.md](../../../standards/docs/security.md)). Statically, in the
   repo audit: no plain variable in a `wrangler` config, workflow `vars.`
   or GitLab CI file uses a secret suffix, and every name the code reads
   is declared. Live, in a daily read-only workflow: list the names and
   types each target holds (Cloudflare Worker and Pages bindings, Secrets
   Store, GitHub repository and environment secrets and variables, GitLab
   CI variables) and compare. Some of those APIs return plain values; the
   audit drops every value as soon as it reads the type and never logs
   one.
4. **A secret found stored as plain text is treated as leaked**: the
   audit opens a FIX, and the runbook is revoke and rotate, then store it
   right. That is what the Stripe portal key needed today.
5. **IaC makes the slot, a person only pastes the value (option E).** A
   create-only ensure step runs before each deploy and in Infra: for every
   declared secret missing from its target it creates the name, as a
   secret, with the value `jimhillr-unset-<NAME>`. It never reads,
   overwrites or deletes a value. The placeholder is not a secret, so it
   may appear in logs and code. Shared code treats a value starting
   `jimhillr-unset-` as missing: the service fails closed (`503`) on the
   routes that need it and `/readyz` names the unset secret. Every
   runbook then says **edit** the existing secret, never **add** one, and
   still creates and pastes in one sitting (stance rule: a key lives only
   in its target).
6. **Humans stop creating names, first by detection, later by
   permission.** The live audit reports any name present but not declared
   as drift. Neither Cloudflare nor GitHub lets us allow "edit a secret's
   value" while refusing "create a secret" on their free plans, so
   prevention waits for a vendor role that can, or for values to move to
   Secrets Store behind a declared slot; the last phase records which.

## Consequences

- Today's sponsor key would have been caught twice: the slot would have
  existed as a secret before Jim opened the dashboard, and the audit
  would have flagged a `_KEY` name stored as text within a day.
- Every PR that adds a secret adds its line to the owning project's
  `docs/secrets.toml` in the same PR, beside its rotation row.
- [secret-rotation.md](../../../standards/docs/secret-rotation.md) and the
  `secrets.toml` files overlap until the rotation table is generated from
  them (phase 1 decides whether to).
- The ensure step needs list and create rights on each target. Deploy
  jobs already hold Workers write; GitHub secret creation stays in
  `infra-credentials`, so creating a GitHub slot waits for Jim's approval
  of that run (decision 0010).
- The stance gains a rule for names and declarations once this is
  accepted.

## Cost at scale

$0 a month now, at 5x and at 100x the projects. Claude Code effort is
about one thread per phase, five in all, inside the normal budget.

| Item | Now (about 20 projects, about 45 secrets) | 5x | 100x | Tightest free limit |
| --- | --- | --- | --- | --- |
| Live audit, daily | about 60 list calls, one workflow run of about 1 minute | about 300 calls, about 2 minutes | about 6,000 calls, about 10 minutes; split by vendor | GitHub REST 5,000 an hour per App; Cloudflare API 1,200 per 5 minutes |
| Ensure step | 1 to 3 list calls per deploy, a create only when missing | Same per deploy | Same per deploy | Same as above |
| CI minutes | about 30 a month for the daily audit | about 60 | about 300 | Actions free minutes (public repository); counted by `chores forge minutes` if private |
| Static check | adds under a second to the audit | Same | A few seconds | None |

## Downsides

- `_KEY` stays a little ambiguous; the two exceptions and the declaration
  carry the rest, and the audit trusts the declaration over the name.
- A placeholder in production means a feature is down until Jim pastes the
  value. That is the intended fail-closed outcome, but `/readyz` must say
  why, or it looks like an outage.
- The live audit holds read tokens for every target; they must be
  per-job and short-lived (risk decision 0003), and a bug that logged a
  plain value would itself be a leak, so the reader drops values before
  anything else touches them and has a test for it.
- Detection, not prevention, for now: a person can still create a stray
  name, and we learn of it within a day.
