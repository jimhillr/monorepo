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
- **No dependencies (without the `seal` feature) and no I/O,** so it builds for wasm32 (Workers, pane's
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
c authz check                    # AUZ-001 to AUZ-005, in the audit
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
