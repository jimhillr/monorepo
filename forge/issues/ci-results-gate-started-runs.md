---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 31
added: 2026-12-20
---

Make main move only on a run the gate started ([decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md), accepted by Jim 2026-12-20; start after phase 1 of the [plan](../docs/plans/2026-12-run-ci-once.md) has shadow data). The gate builds the landing commit, pushes it to `gate/<sha>` (a ruleset in `infra` lets only the gate write `gate/**` on both forges), CI runs the affected projects on it with the image and `chores` pinned on main, and the gate reads the conclusion from the forge itself and fast-forwards main to that same commit. Author results are stored and shown as hints, the session token can post nothing else, and the relay refuses a push whose head commit has no complete hint. Push Main deploys a commit the gate already ran without running its checks again, and pull request CI on forge runners is switched off for agent changes. Build on [fresh CI on the landing commit](../docs/issues/land-safety-fresh-ci.md), which this makes the rule for every landing. Done when a change with a faked green hint and a failing test is refused with its log, main unmoved, and an honest change lands as the commit that was tested.
