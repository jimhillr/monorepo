---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 1: only the gate writes main"
order: 30
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md), phase 1. A landing that pushed but never reported (the Worker stopped mid-run) is retried with a new lease number in its `Gate-run` trailer, so the retry builds a different commit, the push is refused as diverged and the merge gate stops itself ("Known gap" in [forge/merger/README.md](../../merger/README.md)). Forge decision 0007's build notes say to store the commit bytes and pack in the Durable Object before the first push and re-send them on a retry or a catch-up. Do that, and treat "the forge's main is already this commit" as landed.

Done when a test kills a run between push and report, and the retry lands the same SHA with no stop.
