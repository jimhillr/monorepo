# gumby: isolation

How Gumby would work outside this repository, and what it shares with
other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

Gumby is a placeholder with docs only. A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/docs.toml`. Copy that
   file into the new repo (or inline its tasks).
2. **Workflows.** None run anything for Gumby yet beyond the shared
   `pull-request-ci.yml`, which calls `mise run ci`.

Nothing else in this repo depends on Gumby, except the public jimhillr site,
which reads `docs/public.toml` and `docs/favicon.svg` to show its card.

## Shared resources

None. Gumby has no deployed app, Cloudflare resource, secret or data yet.
Update this file in the PR that adds the first one.
