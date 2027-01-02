---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 12
added: 2026-12-28
---

No `load` result has ever reached the `evals-results` branch: `grep '"kind":"load"'` finds none in any project's files on 2026-12-28. So every requirement with a load eval says "has no ci results yet" and stays amber, whatever its live checks say: six musts (BEAR-008, SPRK-015, 016, 017, 032 and 034), and BEAR-010, BEAR-015, SPRK-008 and OPER-003.

**Cause (found 2027-01-01): CI never runs a load test.** The perf step in `.github/workflows/mise-projects.yml` runs `mise run perf` only when `mise tasks ls --json` lists a task named exactly `perf`. Since the root `mise.toml` set `monorepo_root = true`, mise names it `//bear_down/live:perf`, so the test is always false and the step ends in under a second. Runs 52925032863 (`bear_down/live`) and 52898649517 (`sparkhill/blue_eel_manage_worker`) both show it. Nothing is lost on the way to the branch, because there is nothing to lose.

Fix: match names ending in `:perf` too, with a workflow test that fails when the step can't find a task that exists.

Jim's choice first, because the fix costs CI time and can turn pull requests red at once:

- It adds about 10.5 minutes to each `bear_down/live` change, 7.7 to each Blue Eel Worker change, 3 to OpenTofu state and 1 to `operate/events`, by the run lengths their load evals ask for.
- 40 of the 54 `warn_until` dates have passed, so a budget that is broken today fails its pull request the first time it runs. Run each `perf` task by hand first, and give a broken one a new date.
- Cheaper: run load tests only in the weekly Nightly CI, which stores its own results. A result would then be up to a week old.

Done when the six musts have a `load` result. Worth about 0.9 points of coverage. Part of the [evals roadmap](../docs/roadmap.md).
