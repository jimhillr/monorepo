# auth_sdk/authz

`auth_sdk_authz`: the role check every product shares, from
[auth_sdk decision 0001](../docs/decisions/0001-roles-in-the-repo-sealed-grants.md)
(item 7 calls it `auth_sdk::authz`; it is its own crate so a Worker
builds it without the sign-in dependencies). A shared-plane library, not
a service: each Worker or tool compiles its own copy.

## What it does

A product writes who may do what in `<project>/authz/schema.zed`, in a
subset of [SpiceDB's schema language](https://authzed.com/docs/spicedb/concepts/schema):

```zed
definition user {}

definition cookbook {
  relation manager: user
  relation editor: user

  permission manage = manager
  permission edit = editor + manager
  permission view = edit
}
```

The facts are SpiceDB relationships, one a line
(`cookbook:main#manager@user:auth0|abc`), as the `AUTHZ_RELATIONSHIPS`
Worker secret will hold them. Code asks for a permission:

```rust
let authz = Authorizer::new(Schema::parse(SCHEMA)?, Relationship::parse_lines(&secret)?)?;
if authz.check(&user, "edit", &"cookbook:main".parse()?)? { /* ... */ }
```

- **The subset:** definitions, relations with one or more subject types
  (`user | bot`), and permissions joined with `+`. Arrows (`->`),
  intersections (`&`), exclusions (`-`), wildcards (`*`), subject
  relations (`#member`), caveats and `nil` are refused with the line they
  are on, so a schema that parses here means the same in SpiceDB.
- **Checked when loaded:** every type a relation takes is defined, every
  name a permission uses is in its definition, no permission depends on
  itself, and every relationship names a relation (not a permission)
  that takes its subject's type. A bad grant fails the deploy instead of
  being skipped.
- **Fails closed:** with no relationships nothing is granted. Asking for
  an undefined type or permission, or for a relation (a role name), is an
  error, not a quiet `false`, so a typo shows up in tests.
- **No dependencies (without features) and no I/O in the check,** so it builds for wasm32 (Workers, pane's
  browser page) and natively (`chores`) alike.

## Examples

Every schema has an `examples.txt` beside it: relationships, then the
answers they must give.

```text
cookbook:main#manager@user:curator-1
allow cookbook:main#edit@user:curator-1
deny cookbook:main#manage@user:curator-2
```

`tests/schemas.rs` finds every `*/authz/schema.zed` in the repo (and the
decisions' schemas in `tests/schemas/`) and runs its examples, so a
schema change that changes who may do what fails `cargo test` unless its
examples change with it. A schema without examples fails too.

## Sealed grants

Phase 2 of [decision 0001](../docs/decisions/0001-roles-in-the-repo-sealed-grants.md)
(items 3, 4 and 8), behind the `seal` feature so a Worker that only
checks stays dependency-free. A product's `authz/` folder holds:

```text
sparkhill/authz/
  schema.zed                    public role schema
  examples.txt                  answers the schema must give
  recipient.pub                 public sealing key (Infra Mint, phase 3)
  grants/admin/owner-1.sealed   one person's subject, sealed
```

- **A grant file is one subject, sealed.** The folder is the relation,
  so `grants/admin/owner-1.sealed` is `blue_eel:main#admin@user:<subject>`:
  the resource is the one type whose relation takes `user`, with ID
  `main` (`grants::GrantPath`). Changing a role is a `git mv`; removing
  access deletes the file.
- **Handles never name anyone.** `<role word>-<number>`, at most 32
  characters, where the word is the relation's own name (`-` for `_`) or
  one of `grants::HANDLE_WORDS` (`owner`, `curator`, `expert`, ...):
  `owner-1` and `domain-expert-3` pass, `jim-1` doesn't.
- **Sealing is hybrid post-quantum.** X-Wing (X25519 with ML-KEM-768)
  encapsulates a fresh 32-byte key to the product's recipient; that key,
  used for this one file, seals the subject with AES-256-GCM and a random
  nonce. The subject is padded to 256 bytes so every file is the same
  size, and the format version and product folder are the associated
  data, so a grant copied into another product doesn't open. Every file
  is a header line (`jimhillr-authz-sealed v1`) and base64 (`seal`).
- **Randomness is passed in**, so the same code builds natively and for
  wasm32 (pane's browser page will seal there, phase 6).
- **Errors never hold the subject**, and the opening key is wiped from
  memory when dropped.

### Commands

From [`chores`](../../chores/README.md):

```bash
c authz check                    # AUZ-001 to AUZ-008, in the audit
echo 'auth0|abc' | c authz seal --project sparkhill --relation admin --handle owner-1
c authz open --project sparkhill # key from $AUTHZ_OPEN_KEY; for the deploy job only
```

`open` opens every grant, checks the relationships against the schema
and prints one a line for the `AUTHZ_RELATIONSHIPS` Worker secret. One
grant that doesn't open fails the run, so a deploy never ships a partial
set. Pipe it straight into the secret; never let it reach a log.

### Rules

| Code | What fails `chores authz check` |
| --- | --- |
| AUZ-001 | A schema that doesn't parse, or a grant whose path isn't `grants/<relation>/<handle>.sealed` with a relation on exactly one type that takes `user` |
| AUZ-002 | A handle that isn't `<role word>-<number>` |
| AUZ-003 | A sealed file that isn't a well-formed version 1 grant, or one handle used twice |
| AUZ-004 | Grants without a `recipient.pub` for that product |
| AUZ-005 | `standards/reviewers.toml` doesn't list `**/authz/grants/**` and `**/authz/recipient.pub` under the credential domain, so grants need Jim (decision 0001 item 8) |
| AUZ-006 | A product with grants or a `levels.toml` whose schema doesn't have exactly one type with `relation admin: user` and `permission appoint = admin` ([decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md) item 3) |
| AUZ-007 | A `levels.toml` level that isn't a relation on that type taking only `user`, is `admin` or `tester`, is named twice, or has no name or description |
| AUZ-008 | A sealed grant outside `grants/admin/`: only the admin is sealed; everyone else is appointed in the management app (decision 0002 item 2) |

## Appointed access levels

Phase 1 of [decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md),
the access pattern every management app uses: an admin, sealed in the
repo until the app moves to [admins in the app](#admins-in-the-app),
appoints the app's own levels to people from the app. Behind the
`levels` feature (`toml`, `serde`, `sha2`) and the `d1` feature (the
Workers `worker` crate, wasm32 only). The page the admin does it on, and
the `/api/access` handler a Worker routes to it, are phase 2,
[`access_ui`](../access_ui/README.md).

```text
sparkhill/authz/
  schema.zed                    has `relation admin: user` and `permission appoint = admin`
  levels.toml                   the levels people can be given, in plain words
  grants/admin/owner-1.sealed   the admin, the only sealed grant
```

```toml
[[level]]
relation = "domain_expert"
name = "Domain expert"
description = "Reviews the lettering and leaves feedback on each letter."
```

- **`levels::Levels::parse`** reads `levels.toml` against the schema and
  enforces AUZ-006 and AUZ-007 when an app loads, as the audit does.
- **`access::Access`** is the logic: `check(sub, permission)`,
  `ask` (someone without access pressed "Request access", with the name
  they gave, if any), `set_label` (what the admin calls someone), `my_request` (their own request, for
  their "no access" page), `waiting` (how many are asking, for the
  admin's notice), `appoint`, `change_level`, `remove`, `decline`,
  `prune_requests` (30 days), `requests`, `appointments`, `history` and
  `verify_history`. Only someone with `appoint` (the admin) may change or
  list anything, a sealed admin can't be changed in the app, and only a level
  in `levels.toml`, or `tester`, can be given.
- **Every app has a `tester` level** (`levels::TESTER`, decision 0007
  item 5), added by the library and refused in `levels.toml` (AUZ-007).
  It names no relation in the schema, so it passes no permission check;
  `Access::is_tester` and `Access::may_use_personas` let a tester turn
  personas on for themselves and nothing else. `Levels::appointable`
  lists the file's levels then the tester, for the People and access page.
- **Fails closed.** No row, a store error, or a row naming a relation that
  isn't a level all mean "no". A sealed admin comes from the
  `AUTHZ_RELATIONSHIPS` secret, so they still pass when D1 is down.
  Removing someone takes effect on their next request.
- **Storage is a trait,** `access::AccessStore`, so another vendor seat
  is a new adapter. `access::D1Store` (feature `d1`) is the D1 one;
  `access::MemoryStore` is for tests, the library's and each app's
  (`Access::store` reaches it, to make it fail).
- **Three tables in the app's tenant** (decision 0021):
  `<tenant>_access_requests`, `<tenant>_appointments` and
  `<tenant>_access_history`. `access::Sql::new(tenant).migration()` is
  the SQL an app commits as a D1 migration; it is safe to run twice. The
  history columns are `level_before` and `level_after` (decision 0002
  says `before` and `after`, which are SQL keywords).
- **No email outlives a request** ([standards decision
  0056](../../standards/docs/decisions/0056-account-ids-not-emails.md)). A
  request holds the person's name and email until it is answered, then
  its row goes; an appointment holds a `label` the admin wrote. One with
  an `@` is refused (`access::Names`). Tables older than this kept emails
  instead (`with_emails`). One with people in it moves in steps:
  `Sql::add_labels` adds the new columns, and `D1Store::moving`,
  `Sql::moving` and `MemoryStore::moving` write both, so the version before
  still works. Blue Eel is there now, and only it. An app whose tables are
  empty moves at once with `Sql::emails_to_labels`.
- **Each change and its history row are one D1 batch,** one transaction.
  The history id is the primary key and the next one is the last plus
  one, so two changes made at once can't both land; the second fails and
  changes nothing.
- **The history is append-only and hash-chained.** SQLite triggers refuse
  updates and deletes; each row's SHA-256 covers its fields and the hash
  before it, so `access::chain::verify` finds a row edited or removed
  past the triggers (with the database's deploy token). It holds `sub`s,
  never emails or labels. Deleting the newest rows leaves a shorter chain that
  still verifies, so a checker must remember the last head it saw
  ([issue](../issues/access-history-weekly-check.md)).
- **It can end after three years.** A product that also commits
  `Sql::end_migration()` (and the flags' one) and opens its stores with
  `.ending()` may delete rows three years old in its own daily sweep, in
  one batch with the number and hash of the last one that goes, in
  `<tenant>_history_starts`. The chain goes on from there. Blue Eel does
  ([`retention.rs`](../../sparkhill/blue_eel_manage_worker/src/retention.rs)).
- **Tested on real SQLite.** `src/access/tests.rs` runs the logic on the
  memory store and on SQLite (`rusqlite`, a dev dependency) with the same
  statements the D1 store sends, including the triggers, the batch
  rollback and finding an edited row.

### Admins in the app

[Decision 0006](../docs/decisions/0006-admin-is-an-in-app-role.md): an
admin is a person with a row in the app's own store, and nothing about
them is in the repo. An app opens its store with `Access::in_app(schema,
levels, store)` instead of `Access::new`, which keeps the sealed admin
until the last app has moved
([phase 3](../issues/admin-in-app-3-retire-sealed-grants.md)).

| What | How |
| --- | --- |
| Making an admin | `appoint` or `change_level` with `admin`, by an admin, for someone with a level or a waiting request (`NoRequest` otherwise) |
| Never none | `remove` and `change_level` refuse the last admin (`LastAdmin`). `Sql::admin_migration()`, a second migration the app commits, adds triggers that abort any delete, update or `INSERT OR REPLACE` that would leave no admin |
| The first admin | `bootstrap(expected, sub, verified_email, now)`: only with no admin row, only when the verified email in the token is the owner's, the `AUTHZ_BOOTSTRAP_ADMIN` Worker secret. Call it for each signed-in person before checking them, and log its `problem()`: a secret without an email names nobody. The shared deploy sets the secret for an app with `AUTHZ_IN_APP_ADMINS = "1"` in its `mise.toml` ([runbook](../../standards/docs/runbooks/bootstrap-first-admin.md)) |
| Moving from a sealed admin | `seed_from_sealed(&relationships, now)`: the same, from the opened `AUTHZ_RELATIONSHIPS` |
| Telling every admin | `admin_changes`: changes to who is an admin in the last 14 days |
| An outage | Everyone gets "no", admins too. `may_appoint` answers `Store` rather than `Forbidden`, so the page can say why |
| No admin can sign in | `recover(expected, sub, verified_email, now)`: makes the same owner, and nobody else, an admin while others are, when they press a button (`may_recover` says whether to show it). Never call it on a visit |
| That doesn't work either | `Sql::remove_every_admin` makes a one-off migration (`examples/break_glass_admin.rs`, [runbook](../docs/runbooks/break-glass-admin.md)) |

### The crates (checked 2026-12-08)

Decision 0001 item 4 asked us to confirm the pure-Rust crates are
maintained before relying on them. All four are RustCrypto projects,
pure Rust, `no_std`, MIT or Apache-2.0:

| Crate | Version | Last release | State |
| --- | --- | --- | --- |
| [`x-wing`](https://crates.io/crates/x-wing) | 0.1.1 | 2026-10-01 | Maintained in [RustCrypto/KEMs](https://github.com/RustCrypto/KEMs) beside `ml-kem`; implements draft-connolly-cfrg-xwing-kem-06; never independently audited (its README says so) |
| [`ml-kem`](https://crates.io/crates/ml-kem) | 0.3.6 | 2026-12-08 | FIPS 203, actively released, about 21 million downloads; unaudited |
| [`aes-gcm`](https://crates.io/crates/aes-gcm) | 0.11.1 | 2026-08-21 | Maintained; audited by NCC Group (2020, an earlier version) |
| [`base64ct`](https://crates.io/crates/base64ct) | 1.8 | 2026-01-12 | Constant-time base64, maintained |

We decapsulate with `DecapsulationKeyRejectNonContrib`, which refuses an
all-zero X25519 share. Risk decision 0002 accepts unaudited pre-standard
pieces where a maintained implementation exists; the threat model lists
the sealing as AUTH-T5 until the cryptography inventory's `[[crypto]]`
table lands ([crypto-inventory-command](../../risk/docs/issues/crypto-inventory-command.md)),
which must list it.

## Flags and personas

Phase 1 of [decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md):
one flags pattern for every app, set by its admin in its management app,
and personas an admin turns on for their own account to see the app as
someone else would. Behind the `flags` feature (on top of `levels`); with
`d1` it adds `flags::D1FlagStore`. The Flags and Personas pages, the
switcher and the tester level are phase 2
([`access_ui`](../access_ui/README.md#flags-and-personas)), the test
personas phase 3, and the browser reader (phase 1b) is
[`auth_sdk::flags`](../README.md#flags-in-the-browser), fed by
`flags::codegen` here.

```text
bear_down/authz/
  schema.zed, levels.toml    as above
  flags.toml                 the app's flags: key, description, choices, default
  personas.toml              its personas and sample-data sets
```

```toml
# flags.toml
[[flag]]
key = "sponsor"
description = "The sponsor buttons on the home page."
# choices = ["off", "on"], default = "off", on = "on" when left out
# people_only = "sponsorship is live": until then, on only for chosen people

# personas.toml
[[sample]]
key = "sample_family"
description = "A guardian with two learners and no real progress."

[[persona]]
key = "guardian"
name = "Guardian"
description = "A parent setting up practice."
flags = { sponsor = "on" }
level = "reviewer"          # optional: view as this level, which only narrows
sample = "sample_family"    # optional: the sample rows it runs on
```

- **`flags::Flags::parse` and `flags::Personas::parse`** read the two
  files and enforce PER-001 to PER-005 when an app loads, as `chores
  personas` does in the audit:

  | Code | What fails |
  | --- | --- |
  | PER-001 | A flag key or choice that isn't a plain identifier or is used twice, no description, fewer than two choices, or a `default` or `on` that isn't a choice (or `on` equal to `default`), or an empty `people_only` |
  | PER-002 | A persona or sample key that isn't a plain identifier or is used twice, or a persona without a name or description |
  | PER-003 | A persona sets a flag that isn't declared, or a choice that flag doesn't have |
  | PER-004 | A persona views as a level `levels.toml` doesn't have (`admin` never is one) |
  | PER-005 | A persona names a sample set that isn't declared |
  | PER-006 | A persona has no end-to-end test tagged `@persona:<key>` in its project (checked by `chores personas` only; see [test personas](../../standards/docs/testing.md#test-personas)) |

- **`flags::FlagService`** is the logic. `resolve(sub, now)` gives a
  person's choices, highest first: their turned-on persona's choices,
  their own setting, the state for everyone (`off`, `on` or `some`), the
  code default. A store error, an expired row, or a row naming a flag,
  choice, state or persona the app doesn't declare leaves that layer
  out, so the worst case is the code defaults. The states for everyone
  are kept in memory for 60 seconds per isolate; a person's own settings
  are one read. An app that declares nothing makes no reads.
- **Only the admin changes flags.** `set_state`, `set_for` (one person,
  with an optional end date) and `clear_for` need `appoint` and a reason;
  `states_for_admin`, `user_settings` and `history` need `appoint` too.
  People are `sub`s, never emails.
- **Personas are for yourself, for 8 hours.** `start_persona(access,
  actor, key, now)` has no target: it is always the actor's own, and only
  an admin or a tester may (`Access::may_use_personas`). It ends by itself after 8
  hours, or with `stop_persona` (the banner's Stop, and sign-out).
- **A persona only narrows.** `FlagService::check` asks
  `Access::check_as(sub, permission, level)`, which needs the permission
  from the account's real access and from the persona's level alone, so
  viewing as a reviewer hides admin powers and never adds one.
- **The `sample` row rule.** `Resolved::session()` is `Session::Real` or
  `Session::Persona`; tables a persona can reach carry `sample INTEGER
  NOT NULL DEFAULT 0`, and every `product_db` query on them filters on
  `flags::SAMPLE_COLUMN` with `session.sample_value()`, so a persona
  never reads or writes a real person's rows and a real session never
  sees sample ones.
- **Three tables in the app's tenant**, from
  `flags::sql::Sql::new(tenant).migration()`: `<tenant>_flag_states`
  (with a `CHECK` on the state), `<tenant>_flag_users` (a persona is the
  row with flag `@persona`) and the append-only, hash-chained
  `<tenant>_flag_history`, written exactly like the access tables: one
  batch per change with its history row, keyed by the next history id,
  triggers refusing updates and deletes, `flags::verify` for the chain.
- **`GET /v1/flags`.** The product's API Worker (access category `flags`,
  rule API-009 in [cost/docs/api.md](../../cost/docs/api.md)) answers
  `flags::api::PATH` with `flags::api::body(&resolved)` and
  `flags::api::HEADERS` (`Cache-Control: private, no-store`).
- **`flags::codegen`.** `rust_for(Some(text))` turns an app's `flags.toml`
  into the Rust its `build.rs` writes for the browser reader: `DECLARED`
  and `READER`, which is `auth_sdk::flags::NoFlags` when the app declares
  nothing, so a flagless app makes no flag calls.
- **Tested on real SQLite.** `src/flags/tests.rs` runs the same story on
  the memory store and on SQLite with the D1 store's statements, and
  covers each PER rule, the resolver order, failing closed, the cache,
  stale writes, the narrowing, the `sample` rule and the chain.
