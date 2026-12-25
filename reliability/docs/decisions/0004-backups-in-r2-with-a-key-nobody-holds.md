# 0004. Backups in R2, encrypted to a post-quantum key that lives only in Cloudflare Secrets Store

- Status: Proposed. Jim chose the direction on 2026-12-08 22:19 UTC ("Yes option 1": backups in private R2, the key in Cloudflare's secret store, Jim holds nothing); the details below wait for his review of the PR. What was built differs: see the [amendment of 2026-12-24](#amendment-2026-12-24-what-was-built).
- Date: 2026-12-08
- Deciders: Jim
- Number: project-local
- Replaces: parts 3 and 4 (the backup key) and the D1 half of part 5 of [decision 0003](0003-backups-and-disaster-recovery.md)
- Builds on: [decision 0002](0002-two-saas-one-self-hosted.md) (vendor seats), [forge decision 0002](../../../forge/docs/decisions/0002-hosting-direction-flux-oxide.md) (R2 with a bucket lock is the backup layer, Jim 2026-11-28), [standards decision 0011](../../../standards/docs/decisions/0011-mint-secrets-by-workflow.md) (secrets are minted), [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md) (post-quantum crypto), [risk decision 0003](../../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md) (JIT access, writes through IaC)

## Context

Decision 0003 encrypted each nightly D1 export with age, uploaded it as a
GitHub Actions artifact on the public repo, and asked Jim to make the key
pair by hand and keep the private key in his password manager and on
paper, as the copy that survives losing GitHub. Jim, 2026-12-08: "I don't
really want to keep secrets in my password manager. Why do I need it?"
That also breaks his rule of 2026-12-07 that a key lives only in its
target secret ([secrets/AGENTS.md](../../../secrets/AGENTS.md)).

The personal copy was only needed because the backups lived on GitHub.
Move the backups off GitHub, next to their key, and nobody has to hold
anything.

## Decision

1. **Storage: one private R2 bucket, `jimhillr-backups`, with a bucket
   lock.** Dailies are locked 30 days, weeklies (Sunday's) 1 year, and a
   lifecycle rule deletes each after its lock ends (35 and 400 days).
   Nothing can delete or overwrite an object while it is locked, even a
   valid token. The bucket, lock and lifecycle rules are in the `infra`
   `cloudflare` stack (decision 0007), never made by hand. Forgejo dumps
   (forge decision 0002) get their own bucket and key pair under the same
   rules, replacing "Jim's backup key" there.
2. **Encryption: age's hybrid post-quantum recipient** (ML-KEM-768 with
   X25519, `age-keygen -pq`, age 1.3 and later; recipients start
   `age1pq`). Each export is compressed with zstd, then encrypted, on the
   runner, before upload. Nothing readable leaves the runner (RELY-003).
   The public recipient is committed as
   `reliability/keys/backups.age.pub`; it is safe to publish.
3. **The private identity lives in one place only: Cloudflare Secrets
   Store**, as `BACKUP_AGE_IDENTITY`. Secrets Store values can't be read
   back through the API or the dashboard; only a Worker bound to the
   secret can use it. It is never in GitHub, a password manager, paper, a
   chat, git or OpenTofu state.
4. **Nobody makes the key by hand.** An Infra Mint step generates the
   pair inside the job, writes the identity straight into Secrets Store
   and prints only the public recipient, which an agent commits. It is a
   credential change, so it runs only after Jim approves the
   `infra-credentials` run (decision 0010). Jim taps Approve; he never
   sees or keeps the key.
5. **Export: the nightly job stays on forge CI** (`backups-nightly.yml`,
   GitHub Actions today, the same job on GitLab CI if GitHub is gone). It
   holds only the public recipient and a put-only R2 token scoped to the
   one bucket, so a compromised runner can add objects but can't read
   or delete any. That token is minted with a 180-day expiry like the
   other Cloudflare tokens, and moves to a per-job token from the secrets
   broker when the broker issues write tokens.
6. **Decrypting happens only in a Worker, `jimhillr-backups`** (owned by
   reliability), bound to the bucket (read), the identity and one scratch
   D1 database, `jimhillr-backup-drill`. It has two routes, both behind
   Cloudflare Access:
   - `POST /drill`, called monthly by `backups-drill.yml` with a CI OIDC
     token (no cron trigger, so the 3-of-5 cron budget is untouched):
     fetch the newest export of each database, decrypt, load it into the
     scratch D1, run `PRAGMA quick_check` and a row count per table, and
     return only those counts. It never returns data.
   - `POST /restore`, for case B of
     [disaster-recovery.md](../runbooks/disaster-recovery.md): decrypt a
     chosen export into a **new** D1 database named in the request. Only
     Jim reaches it, through Access with an expiring approval (JIT, risk
     decision 0003). Pointing a binding at the restored database is then
     a PR, as today.
   The Worker is Rust. If the Rust `age` crate can't yet read the
   `mlkem768x25519` stanza, phase 0 builds it from the C2SP age spec on
   the RustCrypto `ml-kem` and `x25519-dalek` crates and tests it against
   the reference implementation's vectors.
7. **Rotation: lost means rotate.** Infra Mint makes a new pair yearly,
   or at once on a leak or loss. The old identity stays in Secrets Store
   as `BACKUP_AGE_IDENTITY_PREVIOUS` until the last object encrypted to
   it expires (400 days), then is deleted. If an identity is lost, the
   exports encrypted to it are unreadable: rotate, then take a fresh
   export the same night. That is acceptable because the live database
   and Time Travel still hold the data; what is lost is only older
   history. *Amended by
   [secrets decision 0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md)
   (proposed 2026-12-22): backups carry no key of ours. Items 2, 3 and 7
   give way to each store's own encryption at rest, TLS on the way, and a
   plain manifest per export (database, time, row counts, SHA-256), so no
   lost key can make a backup unreadable.*
8. **Turning on R2 needs a payment method on the Cloudflare account.**
   That is the one thing Jim does, once, with no secret involved: add the
   card, turn on R2, and set a usage notification at 1 GB of R2 storage
   ([turn-on-r2.md](../../../standards/docs/runbooks/turn-on-r2.md); since
   2026-12-19 the `infra` stack makes the usage notifications instead). The free
   allowance (10 GB-month, 1M writes, 10M reads, no egress fees) covers
   us; the R2 budget in [free-tiers.md](../../../standards/docs/free-tiers.md) becomes 1 GB,
   and the billing check accepts R2 with a payment method instead of
   treating any bucket as an overrun.

### What this protects against, plainly

| Disaster | Covered? |
| --- | --- |
| A bad migration, bug or person deletes D1 rows or a database | Yes: Time Travel for 7 days, then the locked exports for a year |
| GitHub (or GitLab) is gone | Yes: backups, key and restore Worker are all off the forges |
| A leaked deploy or backup token | Yes: the bucket lock stops deletes, and the runner never holds the identity |
| The repo is public | Yes: nothing touches the repo but the public recipient |
| **The Cloudflare account is lost or compromised** | **No.** The originals, the backups and the key are all in that one account, so they go together. Decision 0003's case G, which restored D1 from GitHub artifacts, no longer works |

The last row is a single point of failure, and we accept it for now:
today the only D1 database is `jimhillr-tofu-state`, which is already
ciphertext and can be rebuilt with `tofu import`. It stops being
acceptable the day any product writes user data to D1 (decision 0021).
Before then, the second seat of [vendor register](../vendors.md) row 13
must be on:

- **Each seat holds its own key.** age encrypts one file to several
  recipients, so each export is encrypted to Cloudflare's recipient and
  to the second seat's, and uploaded to both. Each seat's identity lives
  only in that seat's own secret store. No key ever exists in two
  places, and losing either vendor leaves a full copy and its key.
- **SaaS B:** a second S3-compatible object store at another company with
  object lock and a free tier (candidates to price: Backblaze B2,
  Tigris; both new vendors, so Jim signs one off). **Self-hosted:** an
  S3-compatible store on FluxCloud, `named` and off, like the rest of the
  self-hosted seats (REL-110 keeps user data off hardware we don't
  control until our own nodes).
- Tracked in
  [backups-second-seat.md](../issues/backups-second-seat.md), with that
  trigger.

### Amendment, 2026-12-09: any S3-compatible store

Jim, 2026-12-09: "I know sqlite is just one big file, can D1 just be
exported and stored in an object store which then allows us to be
somewhat vendor agnostic because we can store the DB in multiple s3
compliant object stores. The nuance here is we should be encrypting
everything in transit and at rest." Yes, and this decision already works
that way. To keep it true:

- **The export is one SQL file.** D1's export (`wrangler d1 export`, or
  its API) writes SQL text that rebuilds the database, not the raw
  `.sqlite` file. A restore loads it into a new D1 database, or into plain
  SQLite (`sqlite3 new.db < export.sql`) on any host, which is the
  vendor-neutral way out.
- **The port is the plain S3 API.** The upload step uses only S3
  `PutObject` (no R2-only calls), so each store is a row of config: an
  endpoint, a bucket, a put-only token and its age recipient. Retention
  locks (R2 bucket lock, S3 Object Lock on B2 or a self-hosted store) and
  lifecycle rules are set on each store in `infra`, never by the job.
- **Encrypt once, upload to every store.** The runner encrypts each export
  once, to the age post-quantum recipient of every store that is `on`,
  then uploads the same ciphertext to each. Each identity lives only in
  that seat's own secret store. A store, and the vendor running it, only
  ever holds ciphertext.
- **Three layers.** Our key (age, before upload), TLS on the way to the
  store, and the store's own encryption at rest. Losing the third layer
  (a vendor that doesn't encrypt at rest, or a self-hosted disk) exposes
  nothing, because the first is ours.
- **When the second store turns on is unchanged:** before any product
  writes user data to D1
  ([backups-second-seat.md](../issues/backups-second-seat.md)). A store
  that isn't Cloudflare is a new vendor, so Jim signs it off with its
  cost. The wider question of what is encrypted today, and with whose
  keys, is answered in the
  [encryption audit](../../../risk/docs/audits/2026-12-09-encryption-at-rest-and-in-transit.md).

### Amendment, 2026-12-24: what was built

The nightly export is built, and differs from the text above in these
ways. It is **not switched on yet**: one of our existing keys holds a wider
R2 permission than it needs, and the
[turn-on to-do](../issues/backups-turn-on.md) narrows it first.

- **No key of ours.** As [secrets decision 0005](../../../secrets/docs/decisions/0005-own-keys-only-where-needed.md)
  settled, R2 encrypts every copy at rest and TLS protects it on the way.
  No age, no recipient, no Secrets Store identity. Each copy has a plain
  manifest beside it: database, time, rows per table, SHA-256.
- **Our own job engine, not a forge.** The `database-backup` job of
  [operate/job_engine](../../../operate/job_engine/README.md) runs at 08:10
  UTC. No runner ever holds user data, and it works with both forges down.
- **It reads, it doesn't export.** Cloudflare's export needs a token that
  can also write every database (D1 Write). Plain queries need only D1
  Read, so the job reads the tables and writes the SQL itself. That is also
  what lets it leave people out.
- **People who asked to be deleted are left out** (PRIV-401): soft-deleted
  rows, and every row of an account waiting to be erased. What stays is the
  fingerprint a restore needs to erase them again (PRIV-402), and the
  history tables that record consent.
- **The bucket is `jhr-os-p1-3c432btt`**, made by the job engine's deploy
  like our other Worker buckets. Dailies are locked 30 days and deleted at
  35. Sundays' copies are locked 350 days and deleted at **358, not 400**:
  Blue Eel promises guardians "up to a year", and 400 days would break it.
- **One moment per database.** Up to 4 MiB of rows is read in one
  transaction. A bigger database is read in several, and its manifest says
  `one_moment: false`; Time Travel covers an exact minute for 30 days.
- **A copy that wouldn't be whole fails** and turns the report red: rows
  that don't match the count taken in the same transaction, a kind of table it can't rebuild, or a file past
  24 MiB compressed, which the Worker's memory can't hold.
- **Restore needs no Worker.** Download, unzip, load
  ([case B](../runbooks/disaster-recovery.md#b-d1-data-is-wrong-or-deleted)).

The second seat was meant to be on before any product kept user data in
D1. Blue Eel, Bear Down and pane do today, so
[backups-second-seat.md](../issues/backups-second-seat.md) is overdue.

| Scale | Databases | Copies held | Money a month | What gives first |
| --- | --- | --- | --- | --- |
| Now | 6 | under 1 GB | $0 | Nothing: R2 has 10 GB free |
| 5x | 30 | about 3 GB | $0 | R2 storage, about a third of the free 10 GB |
| 100x | 600 | about 52 GB | about $0.62 | One night's run in one Worker: databases take turns, or each gets its own run |

This counts 86 copies (35 dailies, 51 weeklies) of a database that is 1 MB
compressed, and $0.015 per GB-month past R2's free 10 GB. Rows read stay
inside Workers Paid's included 25 billion a month.

## Options weighed

| Option | Jim holds | Survives losing GitHub | Survives losing Cloudflare | Money now |
| --- | --- | --- | --- | --- |
| **R2 + key in Secrets Store** (chosen) | nothing | yes | no, until the second seat | $0 (card on file) |
| Decision 0003 as written (Actions artifacts, key with Jim) | the private key | yes, through Jim's copy | yes | $0 |
| Decision 0003, second key copy in another vendor's secret store | nothing | yes | yes | $0 |
| Workers KV instead of R2 (no card needed) | nothing | yes | no | $0, but no bucket lock: a token that can write can delete |

## Consequences

- The human task "Make the backup encryption key" and its runbook are
  gone. The one human task left was [Turn on R2](../../../standards/docs/runbooks/turn-on-r2.md) (HUM-67BQ), done 2026-12-19.
- New resources, each in IaC: the `jimhillr-backups` bucket, the
  `jimhillr-backups` Worker (one of the 25-Worker budget), the
  `jimhillr-backup-drill` D1 database (2 of 10), and the account's
  Secrets Store (1 of 100 secrets, 2 during a rotation).
- New credentials, all minted and approved by Jim in `infra-credentials`:
  the identity, and the put-only R2 token `jimhillr-backups-put`. The
  GitHub `backups` environment and `BACKUP_AGE_KEY` are no longer needed.
- [disaster-recovery.md](../runbooks/disaster-recovery.md) case B restores
  through the Worker, and case G says plainly that D1 history is lost
  with the account until the second seat is on.
- RELY-002 and RELY-003 in [requirements.md](../requirements.md) now
  describe R2 and the Worker drill.
- Phases, as changed by the amendment of 2026-12-24: the bucket and the
  nightly export are built ([turn it on](../issues/backups-turn-on.md));
  the [monthly drill](../issues/backups-phase-2-restore-drill.md) and the
  [second seat](../issues/backups-second-seat.md) are next.

## Cost at scale

Projects now: 35 (`ls */docs/cost.toml | wc -l`, 2026-12-08). "Implemented
everywhere" means every project's D1 data is exported nightly to R2 and
drilled monthly. Retention is about 30 dailies plus 52 weeklies, so about
82 copies of each export. Sizes are compressed: under 1 MB in total now
(only `jimhillr-tofu-state`), and decision 0003's 1,000 rows a project
(about 1 MB compressed each) at scale. R2 storage past 10 GB-month is
$0.015 per GB-month. Forgejo dumps are priced in forge decision 0002, not
here.

| Scale | Projects | Data held | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- | --- |
| Now | 35 | under 0.1 GB | $0 | R2 storage, under 1% of 10 GB-month | 3 PRs once (phases 0 to 2), then about $0.25 a month for drill failures |
| 5x | 175 | about 14 GB | about $0.06 | R2 storage, past the 10 GB free | 3 PRs once, then about $1 a month |
| 100x | 3,500 | about 290 GB | about $4.20 | R2 storage; D1 rows read for the export, about 3,500,000 a day (70% of 5,000,000), so exports move to a rota as decision 0003 says | 3 PRs once, then about $10 a month |

R2 writes (one per database a night, about 3,500 a night at 100x, about
105,000 a month) stay under 11% of the 1M free Class A operations.
Secrets Store is free while in beta and within its 100 secrets; if
Cloudflare prices it, the revisit below applies. The second seat would
roughly double storage cost when it turns on, and is priced in its issue.
Estimates are not spend and never go in the financial ledger.

## Downsides

- **One account holds everything** (the table above) until the second
  seat is on.
- **A card on the Cloudflare account.** A runaway writer could bill. The
  put-only token, the 1 GB budget with the free-tier ladder, and a usage
  notification at 1 GB bound it.
- **Secrets Store is in beta.** If it changes or goes away, the identity
  moves to a Worker secret on `jimhillr-backups` (also unreadable through
  the API) by a rotation.
- **age's post-quantum recipient is new** (age 1.3). Its stanzas are
  bigger (about 1.2 KB a file), which doesn't matter here.

## Revisit

- When any product writes user data to D1: the second seat must be on first.
- If Cloudflare prices Secrets Store or R2's free allowance changes.
- If the self-hosted host from forge decision 0002 runs: its S3 store
  becomes the self-hosted seat.
