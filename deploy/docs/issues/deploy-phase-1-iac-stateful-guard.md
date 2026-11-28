# Phase 1: IaC guard for stateful resources

- Epic: deploy
- Phase: 1
- Priority: medium

Add an infra guard rule next to IAC-001 to IAC-005: fail the plan when it replaces or destroys a D1 database, R2 bucket, KV namespace or Durable Object namespace, unless the change is a contract change. Add `prevent_destroy` to those resources in `infra/src/stacks/cloudflare.rs`.
