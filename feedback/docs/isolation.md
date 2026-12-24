# feedback: isolation

How feedback would work outside this repository, and what it shares with
other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

feedback is a Cargo workspace of Rust libraries (`model`, `widget`,
`dioxus`, `worker`). A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/rust.toml`; copy
   that file into the new repo or inline its tasks.
2. **Workflows.** CI runs from the shared `pull-request-ci.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests, and its own
   Dependabot entry for `/feedback`.
3. **Users.** `telemetry` depends on `feedback/model` by path for its
   scrubbing; it would take the crate from the new repo by git or a
   registry instead.
4. **product_db.** `worker` depends on `product_db` by path; it would take
   that crate by git or a registry too.
5. **pay_gate.** `worker` depends on `pay/gate` by path for its rule of who
   one caller is; it would take that crate the same way.

## Shared resources

None. feedback holds no account, key or database: each product that embeds
it runs its own routes on its own origin and keeps its data in its own D1
database, which it lists in its own isolation guide.
