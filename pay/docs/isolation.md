# pay: isolation

How pay would work outside this repository, and what it shares with other
projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

pay is a Cargo workspace of libraries with no I/O. A copy of this folder
needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/rust.toml`; copy
   that file into the new repo or inline its tasks.
2. **Workflows.** CI runs from the shared `pull-request-ci.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests, and its own
   Dependabot entry for `/pay`.
3. **Users.** A promoted product that takes its own payments (cost
   decision 0001: "a promoted product deploys its own copy") vendors this
   workspace or depends on it by git, and uses its own Stripe account and
   keys. Nothing here names an account.

## Shared resources

None. pay holds no account, key, database or deployment: the Stripe
account and the keys belong to the sponsorship portal and the money run
that use them, and their own guides say how to separate.
