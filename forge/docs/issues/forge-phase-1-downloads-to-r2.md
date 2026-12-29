---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Phase 1"
order: 10
---

# Phase 1: game downloads off GitHub, the macOS build left

The downloads themselves moved on 2026-12-23: `nightly-downloads.yml` and `standards/scripts/downloads.sh` publish every game build to the R2 bucket `jimhillr-artifacts`, served read-only at `https://artifacts.jimhillr.com/<tag>/` (`Target::Bucket` in `infra/src/stacks/zones.rs`, [standards decision 0047](../../../standards/docs/decisions/0047-cloudflare-r2-artifacts.md) amendment). The GitHub Release is a best-effort mirror, and the CHAOS-008 evals, the docs and pane's Deliverables read R2, so the [private-ready baseline](../../../standards/private-ready-baseline.toml) is empty.

**First upload check (after the Sunday 2027-01-03 10:30 UTC run).** Infra Apply 51477979147 made the bucket, its 30-day lifecycle and the domain (PR 2030); on 2026-12-24 the domain answered 404 over valid TLS because the bucket was still empty, and it still does: the [2026-12-27 run](https://github.com/jimhillr/monorepo/actions/runs/52141947950) built Android, but GitHub cancelled its macOS job, which then skipped the publish. Now each platform is published by its own job, which never waits for the other, and a run stays red for a missing one. After the next Nightly downloads run, check that `https://artifacts.jimhillr.com/controlled_chaos-nightly/manifest.json` (each game's `RELEASE_TAG` in its `mise.toml`) answers 200 with a fresh `updated_at` (the oldest build it lists), that each file it lists answers 200, and that the CHAOS-008 evals pass. If the run fails at R2, read its log: the deploy token needs `Workers R2 Storage Write` on objects (`infra/docs/secrets.toml`).

What is left needs Jim's call: **where the macOS app is built once the repository is private.** The workflow still builds it on a GitHub `macos-15` runner. Cloudflare Containers run Linux only, and a private repository bills macOS minutes at 10x against its 2,000 free minutes, so one weekly build fits but each new game adds another. Options:

1. Keep the weekly `macos-15` job after the flip and watch its minutes ($0 while it fits the free minutes).
2. Build it on a Mac of Jim's or a rented Mac when a release is wanted, and stop the weekly macOS build. (Cross-compiling on Linux is out: the macOS SDK licence allows it only on Apple hardware.)
3. Drop the macOS download and point Mac players at the browser build.

Done when Jim has picked one, it is in place, and the Android build runs on a Container step with the rest of the jobs ([off GitHub Actions plan](../../../operate/docs/plans/2026-12-off-github-actions.md)), so `nightly-downloads.yml` can retire.
