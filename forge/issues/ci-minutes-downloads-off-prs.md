---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
order: 10
added: 2026-12-06
---

Nightly downloads (.github/workflows/nightly-downloads.yml) runs its macOS and Android game builds on every pull request that touches controlled_chaos or the bevy release scripts: 15 of the week's 21 macOS builds were on PRs, about 3,000 of 28,500 billed minutes (macOS counts 10x). Keep only the Linux build and the web export on PRs, and run macOS and Android on the nightly schedule and workflow_dispatch. Measure with `chores forge minutes` before and after. A quick win ahead of [phase 3](private-github-phase-3-product-schedules.md), which moves downloads to R2 with a weekly macOS build ([CI minutes](../docs/research/2026-12-ci-minutes.md)).
