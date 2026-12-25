# account: isolation

How account would work outside this repository, and what it shares with
other projects
([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

Docs and issue files only. A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/docs.toml`. Copy that
   file into the new repo (or inline its tasks).
2. **Workflows.** None run anything for it beyond the shared
   `pull-request-ci.yml`, which calls `mise run ci`.

## Shared resources

None yet. The account service, its database and its Auth0 key are in
`auth_sdk`. The change that moves them here brings their guide.
