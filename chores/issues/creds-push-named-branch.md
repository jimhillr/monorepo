---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-06
---

Fix `chores creds push <branch>`: it pushes `HEAD` to `refs/heads/<branch>` (the `HEAD:refs/heads/{branch}` refspec in `push()` in [creds.rs](../src/creds.rs)), not the named branch, so naming a branch you are not on overwrites it with whatever is checked out. On 2026-12-06 pushing four stacked Blue Eel branches by name from one checkout set three open PRs ([#1222](https://github.com/jimhillr/monorepo/pull/1222), [#1223](https://github.com/jimhillr/monorepo/pull/1223), [#1225](https://github.com/jimhillr/monorepo/pull/1225)) to the same commit until they were restored by hand. Use `{branch}:refs/heads/{branch}` when a branch is named (keep `HEAD` when none is), refuse a branch that does not exist locally, and add a test for `push_args` with a named branch.
