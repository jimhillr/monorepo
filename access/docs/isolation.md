# access: isolation

How access would work outside this repository, and what it shares with
other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

access is a Cargo workspace of libraries. A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/rust.toml`; copy
   that file into the new repo or inline its tasks.
2. **Workflows.** CI runs from the shared `pull-request-ci.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests, and its own
   Dependabot entry for `/access`.
3. **Look.** The page's stylesheet uses the design system's tokens, which
   the app that mounts it loads.

## Shared resources

None. access holds no account, key or database. Each product counts its own
requests in its own database, and only its own admin can open them.
