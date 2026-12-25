# Recover from a disaster

- **Kind:** on demand (when something in [the inventory](../backups/inventory.md) is lost), and a yearly tabletop drill
- **Status:** open (kept for every disaster; backups phases 1 to 3 fill in the restore commands)
- **Time:** about 1 hour for D1 data; up to 3 days for losing GitHub
- **Cost:** $0

## What it's for

The steps to get back what [reliability decision 0003](../decisions/0003-backups-and-disaster-recovery.md)
backs up, in its recovery tiers. Agents do every step they can; the steps
marked **Jim** need you. Find the case that matches and follow it.

## Why a person

Rebuilding an account, a repository or the first credentials needs a
signed-in owner, and every restore that overwrites live data is a
deletion that a person approves.

## Before you start

- Your password manager with the recovery codes
  ([account-recovery-codes.md](../../../standards/docs/runbooks/account-recovery-codes.md)). There is no
  backup key to bring: it lives only in Cloudflare Secrets Store and only
  the `jimhillr-backups` Worker uses it ([decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)).
- Write the time it started and what is lost in an issue file (or, if
  GitHub is gone, a note) so the retro has a timeline.

## Steps

### A. A file, commit or branch is lost

1. An agent finds it in git history (`git log --all -- <path>`,
   `git reflog` on a clone) and opens a PR restoring it.
2. If history was rewritten, look for the commit in any other clone,
   then on the other forge (GitLab or GitHub; main is the same SHA on
   both) or the self-hosted host's locked dumps, and
   push it to a new branch. **Jim** approves the PR.

### B. D1 data is wrong or deleted

When a change of ours damaged the data and the software with it, use
[recover a product whose data is broken](recover-broken-data.md), which
adds the copy, the matching version, the revert and winning data back.
The steps below are the bare restore.

1. Stop the writes: an agent turns off the product's write path (a flag,
   or a deploy of the last good version).
2. Within 30 days (Workers Paid, since 2026-12-15): the agent finds the bookmark from before the damage
   with `wrangler d1 time-travel info <db> --timestamp <time>`. **Jim**
   approves `wrangler d1 time-travel restore <db> --bookmark <id>`,
   which overwrites the database.
3. Older than 30 days, or the database is gone: the agent picks the
   newest good export in R2 `jimhillr-backups` (dailies for 30 days,
   weeklies for a year). **Jim** signs in through Cloudflare Access and
   calls `POST /restore` on the `jimhillr-backups` Worker, which decrypts
   it into a new database (backups phase 2 writes the exact request).
   The agent then switches the binding in a PR, and **Jim** approves.
4. Before the product serves again, follow its own after-restore
   runbook if it has one: a product that keeps users' deletes in a
   history replays them, so a restore never brings back what someone
   deleted. Each lives beside the product's Worker, in a `restore/`
   folder (find them with `ls */*/restore/README.md`).
5. For `jimhillr-tofu-state`, try first the Worker's own 10 versions
   (tofu_state/README.md, "Rolling back a bad apply").

### C. A site or Worker is broken or deleted

1. Run weekly CD by hand (`weekly-cd.yml`, workflow dispatch) or the
   project's deploy workflow. For config: `infra-apply`.

### D. A secret is lost or leaked

Follow [rotate-a-secret.md](../../../standards/docs/runbooks/rotate-a-secret.md). Everything Infra Mint
makes comes back with one run; the bootstrap credentials follow
[infra-credentials-environment.md](../../../standards/docs/runbooks/infra-credentials-environment.md).

### E. A vendor account is locked

1. **Jim** uses that account's recovery codes or second passkey, then
   the vendor's own account recovery.
2. Once back in, rotate every credential the account holds
   (case D), because a lockout may be a compromise.

An app whose every admin is locked out has its own steps:
[Replace an app's admins when none can sign in](../../../auth_sdk/docs/runbooks/break-glass-admin.md).

### F. GitHub is gone (account, repository, or both)

1. **Jim**: try GitHub account recovery and GitHub Support first. A
   deleted repository can often be restored by the owner within 90 days
   (Settings > Repositories > Deleted repositories).
2. If it can't come back: **Jim** creates a new account or organization
   and an empty public repository (see [github-repo-setup.md](../../../standards/docs/runbooks/github-repo-setup.md)).
3. From the other forge: an agent clones it with `git clone --mirror`
   and pushes it to the new repository with `git push --mirror`. Main
   is complete there (the gate lands on both); open PR branches not
   pushed to both are lost unless some other clone has them.
4. **Jim**: install the Claude GitHub App on it and point the Claude
   project at it ([claude-setup.md](../../../standards/docs/runbooks/claude-setup.md)).
5. An agent then: updates the repository name in the `github` stack and
   anywhere the old name is hard-coded, runs `infra-apply` for rulesets
   and environments, and asks **Jim** to set the bootstrap credentials and
   approve the Infra Mint run, which remakes every other secret. Nightly
   CD then redeploys every site.
6. If Cloudflare is gone too, follow case G as well.

### G. Cloudflare is gone

1. **Jim**: Cloudflare account recovery first.
2. Otherwise: a new account ([cloudflare-account.md](../../../standards/docs/runbooks/cloudflare-account.md)),
   then case D for its credentials, `infra-apply` for its config, nightly
   CD for the sites, and case B step 3 for each D1 database from the
   second backup seat. Until that seat is on, D1 history is lost with
   the account, because the R2 backups and their key were in it too
   ([decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)); today that is only
   `jimhillr-tofu-state`, rebuilt with `tofu import`. Analytics and logs
   are not restored (tier 4).

### Yearly tabletop drill

Once a year, when the settings check asks, **Jim** and an agent read case
F step by step against today's setup, without changing anything, and the
agent fixes every step here that is wrong or missing in a PR.

## Where secrets go

Restores make no new secret except in cases D to G, which follow their
own runbooks. The backup key never leaves Cloudflare Secrets Store; restores
decrypt inside the `jimhillr-backups` Worker, so no one handles it.

## Verify

The restored thing passes its project's evals (`mise run evals`), and for
the repo, the monthly drill passes against the new home. Write a short
retro in `reliability/docs/retros/` with the timeline and what to change.

## Undo or rotate

A D1 restore (case B) prints the bookmark from just before it, so it can
be undone with another Time Travel restore. Nothing else here deletes.
