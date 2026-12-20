---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 32
added: 2026-12-20
---

Let approved changes share one gate run ([decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md) points 5 to 7, after [gate-started runs](ci-results-gate-started-runs.md)). One run at a time; changes approved meanwhile form the next batch, stacked in line order, each landing as its own commit. Split a red batch by failing projects, then in half, with one retry for a flaky test; return the failing change to its author with the log. Run a change without a full green hint alone, count green hints followed by a red gate run per author (three in a week stops batching that author and tells Jim), and cap gate runs per author per day. Make Push Main skip checks the gate's run passed for the same commit id. Done when five approved changes land on one run and a sixth with a failing test is ejected alone. Lanes by project stay in [batches and lanes](../docs/issues/forge-gate-batches-and-lanes.md).
