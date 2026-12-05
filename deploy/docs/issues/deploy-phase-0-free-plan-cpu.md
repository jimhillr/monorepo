---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Phase 0"
order: 0
---

# Phase 0: prove app deploys fit the Free plan

Each Workflow step gets 10 ms of CPU on Workers Free. Under `wrangler dev`, and then on a throwaway sandbox project, check that a Workflow can fetch our largest merge-check artifact (a Bevy web build), verify its hashes and upload it as a Workers version and as a Pages deployment within that limit. If it can't, those targets fall back to a deploy job dispatched to the forge runner, like tofu (plan option B), with CD keeping the lease and the order.
