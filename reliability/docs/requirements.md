# reliability requirements

What reliability promises Jim and every project that holds data. The
first ones come from backups and disaster recovery. The format
and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md). The targets come
from [decision 0003](decisions/0003-backups-and-disaster-recovery.md).

Drafted by an agent on 2026-11-28 with the decision record, for Jim's
approval. No evals yet: the gate's SHA check and the monthly
restore drill (phase 2) are how they are checked.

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
- Accept: every D1 database a `wrangler.toml` binds has an encrypted
  export in R2 `jimhillr-backups` less than 24 hours old, and the monthly
  drill decrypts the newest one in the `jimhillr-backups` Worker, loads it
  into a scratch D1 and passes `PRAGMA quick_check` (decision 0004).

## RELY-003: Nothing readable leaves the runner

- Priority: must
- Why: Exports hold user data, and the runner and the bucket are online.
- Accept: every export is age-encrypted to the post-quantum recipient
  before it leaves the runner, the runner never holds the identity, and
  the drill fails if any object in the bucket is not age ciphertext.

## RELY-004: Every stateful resource has a recovery plan

- Priority: should
- Why: A database added without a backup is the one that gets lost.
- Accept: every D1 database and KV namespace a `wrangler.toml` or the
  `cloudflare` stack names has a row in `reliability/docs/backups/inventory.md` with a tier.
