---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
replaced_by: [forge/issues/prebuilt-binaries-off-github.md]
---

`tools-chores.yml` publishes a `chores-<tree>` release for every version of `chores/` and nothing removes them (18 on 2026-12-08). The resource sweep now counts them as claimed by that workflow (`is_tool_release` in [sweep.rs](../src/sweep.rs)). Have the weekly retire workflow delete the ones older than 14 days whose tree is not `HEAD:chores` on main, so the list stays short, and list what it deleted in its run summary.

Replaced by [prebuilt binaries off GitHub](../../forge/issues/prebuilt-binaries-off-github.md), which retires these releases.
