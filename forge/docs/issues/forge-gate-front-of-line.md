---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 2: approve once, see the line"
order: 20
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) ("Front of the line"), Jim's queued ask: move a PR to the front of the gate's line, controlled by Jim. The `merge-next` label is built in the coordinator ([forge/merger README](../../merger/README.md), "Front of the line"; `src/front.rs`), with tests that Jim's labelled change lands ahead of five waiting ones and an agent's label is refused, and the GitHub label exists. What is left is the live check once it is deployed: the next time Jim labels an approved pull request while others wait, confirm from `GET /v1/coordinator` and the landing commit's `Gate-priority:` trailer that it landed first, and that an agent's label got one comment and no priority. The pane button (roadmap question 1) is a later control on the same ordering.

Done when one live landing shows the `Gate-priority:` trailer ahead of older ready changes, and one refused label shows its comment.
