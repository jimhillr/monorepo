# av4: isolation

How AV4 would work outside this repository, and what it shares with other
projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

AV4 is a Cargo workspace with one crate and its docs. A copy of this
folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/rust.toml`. Copy
   that file into the new repo (or inline its tasks).
2. **Workflows.** None of its own. The shared `pull-request-ci.yml` calls
   `mise run ci`.
3. **The original's files.** They were never here. They are in the
   project's private file store ([legacy](legacy/README.md)).

Nothing else in this repo depends on it, and it depends on no other
project's code.

## Shared resources

None. It has no deployed part, Cloudflare resource, secret, account or
data outside this folder. A customer's data lives in a file on their own
computer. Update this file in the PR that adds the first shared resource.
