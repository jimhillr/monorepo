---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI speed (decision 0006) / Phase 1: tools and pin"
order: 10
added: 2026-11-29
---

Publish pinned builds to a tool store and pin them (forge decision 0006 points 2, 4 to 7). Done 2026-12-20: `chores tools key`, `build` (static musl, `--locked`, remapped paths, fixed `SOURCE_DATE_EPOCH`), `pin` (refuses different bytes for one key), `verify` and `fetch` (reads the lock from `origin/main`, never compiles), and `forge/ci/tools.lock` with `chores` as its first, still unpinned, entry. Left: (1) the store: an R2 bucket made through `infra`, written only by the build's minted, short-lived token, laid out `<tool>/<key>/<tool>-x86_64-unknown-linux-musl`, with each forge's registry as the second seat ([prebuilt-binaries-off-github](../../issues/prebuilt-binaries-off-github.md)); (2) a publish job on main that runs `chores tools build` after a merge touching a tool's `paths`, uploads, and opens the batched pin change with `chores tools pin --built-by <run>`; (3) add `risk`, `cost`, `evals`, `royalty` and the gate to `tools.lock` (each needs its binary named like its entry, or a `bin` field). Done when `chores` is pinned on main and a read-only job runs it through `chores tools fetch`.
