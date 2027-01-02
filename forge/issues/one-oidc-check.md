---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Three Workers check CI OIDC tokens. The deploy service uses the shared crate [forge/oidc](../oidc/README.md); the gate's lease and report routes ([forge/merger/src/oidc.rs](../merger/src/oidc.rs), `oidc_glue.rs`) and the LFS store's `/ci` door ([forge/lfs_worker/src/oidc.rs](../lfs_worker/src/oidc.rs), `oidc_glue.rs`) still carry their own copies of the same code. Move both onto the crate, each passing its own audience and pins, so a fix reaches all three, then pane's report route ([pane/cloudflare/src/reports.rs](../../pane/cloudflare/src/reports.rs)). Done when no Worker has a copy and their tests still pass.
