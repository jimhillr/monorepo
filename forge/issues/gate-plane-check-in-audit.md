---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

A new top-level folder that is missing from `[planes.*]` in [standards/reviewers.toml](../../standards/reviewers.toml) makes the gate fail closed ("<folder> is in no plane"), but nothing says so: the coordinator only logs "nothing is ready". On 2026-12-07 this silently held approved PRs 1274 (new `pay/`) and 1271 (new `me/`) for hours. The test `every_top_level_folder_is_in_one_plane` in [forge/ci/gate/src/policy.rs](../ci/gate/src/policy.rs) catches it, but only runs when `forge/` changes. Fix: run the same check in the repo audit (`mise run //:audit`) so the PR that adds a folder fails its own checks, and have the coordinator log each change's gate verdict when it is not ok. Because the gate reads reviewers.toml from main, the plane entry must land before (or apart from) the PR that adds the folder; say so in the audit message.
