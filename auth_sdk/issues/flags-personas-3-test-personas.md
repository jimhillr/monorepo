---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 3: test personas"
order: 30
added: 2026-12-14
---

Let tests run an app as each persona, as [decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md) item 8 says: a test-only token signer behind a `test-identities` Cargo feature that issues synthetic accounts for `wrangler dev` with local D1; a Worker test helper and a Playwright fixture `as_persona("<key>")` that sign in, turn the persona on and load its sample set; a build check that fails a release Worker or app bundle containing the signer; and the PER rule that each declared persona has at least one end-to-end test (tagged `@persona:<key>`). Document it in [standards/docs/testing.md](../../standards/docs/testing.md). Never point these tests at anything Cloudflare runs (PERF-201). Production evals as a persona need a real eval account and its credentials: write that as a human-decision issue for Jim, not here. Needs phase 1.
