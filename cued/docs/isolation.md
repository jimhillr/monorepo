# cued: isolation

How Cued would work outside this repository, and what it shares
with other projects
([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

Cued is a Rust workspace with docs and a starter watchlist in TOML
files. A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/rust.toml`. Copy that
   file into the new repo (or inline its tasks).
2. **Workflows.** None run anything for it yet beyond the shared
   `pull-request-ci.yml`, which calls `mise run ci`.

Nothing else in this repo depends on it.

## Shared resources

None. It has no deployed app, Cloudflare resource, secret or data outside
this folder yet. Update this file in the PR that adds the first one.
