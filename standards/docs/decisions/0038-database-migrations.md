# 0038. Database migrations: numbered SQL files, applied by Wrangler on D1 and a Rust runner on SQLite

- Status: Proposed
- Decided by: Jim (on merging the pull request that adds this record)
- Date: 2026-12-07
- Asked by: Jim ("Btw have we done any tech selection on database
  migrations. We use sqlite right now so let's do that.")

## Context

[Decision 0004](0004-database-engine.md) chose the engines (files first,
then committed SQLite read with `rusqlite`, then Cloudflare D1, with Neon
only if D1 stops fitting) and said D1 is "seeded and migrated from the
same `.sql` files the repo commits". It never chose how a schema change
reaches a database. This record does.

What exists today:

- Two projects already migrate D1 with
  [`wrangler d1 migrations`](https://developers.cloudflare.com/d1/reference/migrations/):
  [tofu_state](../../../tofu_state/migrations/) (applied with `--remote`
  by its deploy task, which only `tofu-state-deploy.yml` runs from `main`)
  and [forge/gate](../../../forge/gate/migrations/) (local only). Both
  use `migrations/0001_<name>.sql` files.
- No project uses a committed SQLite file or `rusqlite` yet, and no Rust
  migration crate is in any `Cargo.toml`.

The rules a choice has to meet:

- **Rust only** for code we write (AGENTS.md). Wrangler, a JavaScript
  tool we already run for every Worker, is a tool and not our code.
- **Committed SQLite and D1 first**, and ideally Postgres if decision
  0004's Neon trigger ever fires.
- **No hand writes to live systems.** A migration on a live database is a
  live write, so it runs only from a deploy of a commit on `main`, the same
  as the Worker it serves (Jim, 2026-12-07; [deploy/AGENTS.md](../../../deploy/AGENTS.md)).
- **Vendor standard** (two SaaS seats and one self-hosted behind one port,
  [vendor redundancy](../../../reliability/docs/vendor-redundancy.md)).
- **Free tiers** and **cost at scale** ([cost.md](../cost.md)).

## Options

The hard constraint is D1: it is reachable only through a Worker binding,
Cloudflare's REST API or Wrangler. No Rust migration crate can talk to it,
so any Rust tool covers SQLite (and Postgres) only, and D1 needs either
Wrangler or something we write against the REST API.

| Option | Language | SQLite | D1 | Postgres | File format | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| **`wrangler d1 migrations`** | JS (tool we already run) | local D1 only (a SQLite file under `.wrangler/`) | yes, the native path | no | `NNNN_name.sql`, forward only | Records applied names in a `d1_migrations` table; no checksums; rollback is D1 Time Travel (7 days on Free). Already used by two projects. |
| **`sqlx` migrate** | Rust | yes (`sqlx` SQLite driver) | no | yes | `<int>_name.sql`, optional `.up.sql`/`.down.sql` | Parses Wrangler's `0001_name.sql` names as version 1; checksums applied files. Pulls in async `sqlx` and its own `libsqlite3-sys`, which clashes with `rusqlite` in one binary. |
| **`refinery`** | Rust | yes (`rusqlite`) | no | yes | `V1__name.sql` | Checksums, one transaction per file. Its naming is incompatible with Wrangler's, so one folder can't serve both. |
| **`rusqlite_migration`** | Rust | yes (`rusqlite`) | no | no | migrations listed in code | Light; tracks the version in `PRAGMA user_version`, which D1 can't share. |
| **`diesel_migrations`, `sea-orm-migration`** | Rust | yes | no | yes | ORM-shaped folders | Bring an ORM we don't use. |
| **`geni`, `dbmate`, Atlas, sqldef** | Rust (geni), Go (the rest) | yes | no D1 support we could rely on | yes | own formats | A new tool for each, and the Go ones are not Rust. |
| **Our own runner over the D1 REST API** | Rust | yes | yes | no | any | Re-implements Wrangler and needs an API token with D1 write in CI, a new credential. |
| **A Worker that migrates itself on first request** | Rust | n/a | yes | n/a | any | Schema changes happen at request time, not at deploy, and a bad one breaks live traffic before anyone sees it. Rejected. |

## Decision

1. **One format everywhere: forward-only numbered SQL files.** Each
   database's schema lives in `<project>/migrations/NNNN_snake_name.sql`
   (four digits, the next free number, one change per file), the format
   `wrangler d1 migrations create` writes and `sqlx` also reads. Plain
   SQLite SQL, no `BEGIN`/`COMMIT` (D1 refuses them in SQL), and nothing
   engine-specific that 0004's "keep SQL plain" rule would rule out. A
   landed migration is never edited or deleted; a fix is a new migration.
2. **D1: `wrangler d1 migrations apply --remote`, only in the project's
   deploy task**, run by CI from a commit on `main` before the new Worker
   is deployed (as tofu_state does). Never by hand, from a thread or from
   a branch. Local dev and tests use `--local`. Rollback is a new forward
   migration, or D1 Time Travel through the break-glass procedure in the
   reliability DR plan.
3. **Committed SQLite: a small Rust runner in `chores`** (`chores db
   migrate` and `chores db check`) on `rusqlite` (`bundled`), reading the
   same folder and recording applied files in a `d1_migrations` table
   with Wrangler's columns. A committed database and its D1 copy then
   carry the same history, and moving one to the other (0004's path) is a
   dump and load. About 100 lines; no migration crate, because none can
   share the folder and the history with D1.
4. **Postgres, if 0004's Neon trigger fires: `sqlx` migrate**, which
   reads the same file names. That move needs its own decision anyway
   (new vendor, dialect conversion); this record only keeps the format
   ready for it.
5. **Expand, then contract.** The migration runs before the new Worker
   goes live and the old Worker keeps serving in between, so a migration
   must work with the code already deployed: add columns and tables
   first, ship the code that uses them, and drop or rename in a later PR.
6. **Checked in CI.** `chores db check` applies every project's
   migrations to an empty in-memory SQLite in order (catching bad SQL
   before a deploy does) and fails a change that edits, deletes or
   renumbers a migration already on `main`, which Wrangler alone doesn't
   catch because it keeps no checksums.

### Why `rusqlite` and not `sqlx` for SQLite

Jim asked (2026-12-07): "Does our rust that interacts with sqlite use
sqlx? Why not?" Today no Rust in the repo talks to SQLite at all; the two
D1 Workers use the `workers-rs` D1 binding, and `sqlx` can't run there
(it needs a file or a socket, a Worker has neither). For committed
SQLite, read by CLIs and tests:

- **For `sqlx`:** queries checked against the schema at compile time
  (`query!`), migrations built in, and one API for SQLite and Postgres if
  Neon ever comes.
- **Against it, for now:** it is async, so `chores` (synchronous today)
  would take on tokio to read a local file; its checked queries need a
  database or a committed `.sqlx` cache at build time; it builds slower;
  its `libsqlite3-sys` can't share a binary with `rusqlite`; and its
  `_sqlx_migrations` table differs from D1's `d1_migrations`, so a
  database moved between the two would lose its history.

So committed SQLite uses `rusqlite`, as decision 0004 said. A project
whose queries are headed for Postgres, or which already runs on tokio,
may pick `sqlx` instead in its own decision; the migrations folder stays
the same either way.

### How this fits the vendor standard

The port is the migrations folder and its format. The seats are D1 (SaaS,
Wrangler), Postgres/Neon (SaaS candidate, `sqlx`) and committed SQLite
(self-hosted, our runner). None of them adds a vendor: Wrangler and D1
are on the approved Cloudflare account, and `rusqlite` and `sqlx` are
open-source crates.

## Consequences

- tofu_state and forge/gate already follow this; nothing to move.
- `chores` gains `rusqlite` (bundled SQLite adds about 30 seconds to a
  cold `chores` build, once per clone).
- Follow-up work is in issue files:
  [chores runner and check](../../../chores/issues/db-migrate-runner.md) and
  [radar blips](../../issues/radar-migration-blips.md).

## Cost at scale

Everything here is files in the repo, Wrangler and a Rust command in
existing CI jobs. No vendor and no service, so $0.

| | Now (about 25 projects, 2 with D1) | 5x (about 125) | 100x (about 2,500) |
| --- | --- | --- | --- |
| Money | $0 | $0 | $0 |
| Tightest free limit | D1 writes, 100,000 rows a day per account: a migration that backfills rows counts against it. None today. | Same limit; a large backfill must be split across days or done in batches | The 10-databases-per-account D1 limit binds long before migrations do (decision 0004's Neon trigger); migrations themselves stay within the daily writes if backfills are batched |
| CI time | `chores db check` runs in-memory, well under a second per project, only in changed projects | the same per change | the same per change; the weekly whole-repo audit adds seconds |
| Claude Code effort | one small PR for the runner and check, then nothing ongoing | the same | the same; each new database adds only its own migration files |

## Downsides

- **Two runners for one format.** Wrangler and our runner could drift
  (for example in how they order or record files). Guard: the runner
  copies Wrangler's ordering and table, and `chores db check` runs both
  in a test against the same folder.
- **Forward only.** No down migrations, so undoing means a new migration
  or a Time Travel restore. That is deliberate: a down migration that
  never ran in CI is a hazard to users' data when it finally runs.
- **Wrangler is JavaScript.** Accepted, as for every Worker deploy; only
  our code has to be Rust.

## Sources

Read 2026-12-07.

- Cloudflare: [D1 migrations](https://developers.cloudflare.com/d1/reference/migrations/),
  [migrations_pattern changelog](https://developers.cloudflare.com/changelog/post/2026-06-04-migrations-pattern/).
- sqlx: [migration file names](https://docs.rs/crate/sqlx-core/0.8.1/source/src/migrate/source.rs),
  [sqlx-cli](https://docs.rs/sqlx-cli/0.9.0/src/sqlx_cli/migrate.rs.html).
- refinery: [docs](https://docs.rs/refinery/).
