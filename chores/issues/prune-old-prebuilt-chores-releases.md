---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

`tools-chores.yml` published a `chores-<tree>` release for every version of `chores/` (18 on 2026-12-08) and was retired on 2026-12-29, when every job moved to the `<tool>-<key>` releases of [tools-clis.yml](../../.github/workflows/tools-clis.yml). Nothing reads the old ones, and the resource sweep still counts them as claimed (`tool_release_workflow` in [sweep.rs](../src/sweep.rs)). Have the weekly retire workflow delete them, drop that claim, and delete the `<tool>-<key>` releases older than 14 days whose key isn't main's current one, listing what it deleted in its run summary. The newer releases go away for good with [prebuilt binaries off GitHub](../../forge/issues/prebuilt-binaries-off-github.md).
