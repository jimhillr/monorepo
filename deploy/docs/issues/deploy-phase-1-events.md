---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Phase 1"
order: 10
---

# Phase 1: receive the gate's merged and mr-updated events

The forge CI redesign owns the contract (`forge/ci-design/events.md` in project files): signed `merged` (seq, commit SHA, tree SHA, affected projects, check results) and `mr-updated` events to the deploy Worker over a service binding, stored in a Durable Object before they're acknowledged, and status posts back through the gate. Verify the signature, and reject duplicate or out-of-order events idempotently.
