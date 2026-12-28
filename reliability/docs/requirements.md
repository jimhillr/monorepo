# reliability requirements

What reliability promises Jim and every project that holds data. The
first ones come from backups and disaster recovery. The format
and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md). The targets come
from [decision 0003](decisions/0003-backups-and-disaster-recovery.md).

Drafted by an agent on 2026-11-28 with the decision record, for Jim's
approval. RELY-004 is checked every day ([evals.toml](../evals.toml)); the
gate's SHA check and the monthly restore drill (phase 2) are how the others
are checked, and [a to-do](../issues/rely-musts-production-proof.md) is to
make those evals.

## RELY-001: The repo, with the cookbook, survives losing any one forge account

- Priority: must
- Why: The repo holds all our work and the cookbook content, which is the
  product and a future book. Jim dropped the 90-day offline copy on
  2026-11-28 ("if we have all this mirroring we probably don't need the
  #5 offline copy"), so the copies are the gate's mirrors of main on every
  forge and the self-hosted host's locked dumps (decision 0003, amendment).
- Accept: main has the same SHA on GitHub and GitLab (checked after every
  landing), and, once the self-hosted host runs, its newest locked
  `forgejo dump` is less than 24 hours old.

## RELY-002: User data in D1 can be restored to any day in the last 30, and any week in the last year

- Priority: must
- Why: Users wrote it, so the repo can't rebuild it.
- Accept: every D1 database a `wrangler.toml` binds has a copy in the
  backup bucket (R2 `jhr-os-p1-3c432btt`) less than 24 hours old, and the
  monthly drill loads the newest one into a scratch D1 and passes
  `PRAGMA quick_check` (decision 0004, amendment of 2026-12-24).

## RELY-003: Backups stay private, encrypted, and no longer than we promise

- Priority: must
- Why: Copies hold user data. Secrets decision 0005 settled that the
  store's own encryption protects them, because a lost key of ours would
  lose every copy.
- Accept: copies go only to a private store that encrypts at rest, over
  TLS, from a job that never runs on a forge; each is locked against
  deletes and deleted within a year; only the keys that need
  to can read one; and rows of people who asked to be deleted are never
  in one (PRIV-401).

## RELY-004: Every stateful resource has a recovery plan

- Priority: should
- Why: A database added without a backup is the one that gets lost.
- Accept: every D1 database and KV namespace a `wrangler.toml` or the
  `cloudflare` stack names has a row in `reliability/docs/backups/inventory.md` with a tier.
