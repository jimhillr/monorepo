---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Let a Worker take a `<project>.jimhillr.com` host. [zones.rs](../src/stacks/zones.rs) only has `Target::Pages` and `Target::Redirect`, so pane and telemetry, which [decision 0031](../../standards/docs/decisions/0031-jimhillr-com.md) puts on `pane.jimhillr.com` and `telemetry.jimhillr.com`, cannot follow [SUB-001](../../standards/docs/subdomains.md) yet. Add a `Target::Worker("<name>")` that makes a `cloudflare_workers_custom_domain` (it creates its own record, so no `CNAME`), regenerate the terrars bindings for it with the pinned version, test it in `zones.rs`, and update the "How to add a host" steps in [subdomains.md](../../standards/docs/subdomains.md). pane's host also moves its Cloudflare Access application off `workers.dev`, which is a credential change for Jim. Found while writing [decision 0043](../../standards/docs/decisions/0043-project-subdomains.md).
