---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Add `chores live-writes` to the audit ([risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md) rule 5, [security.md](../../standards/docs/security.md#rules) rule 8). It fails (as a warning first, LIVE-001) when a workflow, `standards/tasks/` file, script, `mise.toml` task or `.agents/skills/` file runs a live write (`wrangler deploy`, `wrangler secret put`, `wrangler d1 ... --remote`, `wrangler kv`/`r2` writes, `tofu apply`, or a POST/PUT/PATCH/DELETE to a vendor API host) outside an allowlist file of the change path (the shared deploy tasks run by Push Main CI/CD, Infra Apply, Infra Mint, Retire Resources, Gate Land and the break-glass runbooks), each entry with its reason. Port the pattern of SEC-007 in `standards/scripts/security-check.sh` into Rust, one module, with tests on fixture files.
