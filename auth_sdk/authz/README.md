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
- **No dependencies and no I/O,** so it builds for wasm32 (Workers, pane's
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

## Not here yet

Sealed grants (opening `grants/<relation>/<handle>.sealed` into
relationships) are phase 2,
[authz-phase-2-sealed-grants](../issues/authz-phase-2-sealed-grants.md).
