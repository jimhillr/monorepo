---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "deploy / Phase 1"
order: 10
---

# Phase 1: IaC guard for stateful resources

Add an infra guard rule next to IAC-001 to IAC-005: fail the plan when it replaces or destroys a D1 database, R2 bucket, KV namespace or Durable Object namespace, unless the change is a contract change. Add `prevent_destroy` to those resources in `infra/src/stacks/cloudflare.rs`.
