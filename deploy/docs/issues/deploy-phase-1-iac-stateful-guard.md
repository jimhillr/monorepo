---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "deploy / Phase 1"
order: 10
---

# Phase 1: IaC guard for stateful resources

IAC-001 now covers the guard ([infra decision 0003](../../../infra/docs/decisions/0003-when-iac-may-delete.md)): a D1 database, R2 bucket, KV namespace or Durable Object namespace isn't in `DELETABLE_TYPES`, so a plan that replaces or destroys one fails. What is left: when a stack first manages one of those types, give it `prevent_destroy` and keep it out of `DELETABLE_TYPES` with a test, and decide whether a contract change may ever drop one (infra decision 0003 says data is never lost, so it would have to move its data out first).
