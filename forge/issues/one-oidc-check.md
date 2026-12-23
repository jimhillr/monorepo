---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Two Workers check CI OIDC tokens with the same code: the gate's lease and report routes ([forge/merger/src/oidc.rs](../merger/src/oidc.rs), `oidc_glue.rs`) and the LFS store's `/ci` door ([forge/lfs_worker/src/oidc.rs](../lfs_worker/src/oidc.rs), `oidc_glue.rs`). Move the JWT split, the claim check and the WebCrypto signature check into one small crate under `forge/` that both use, each passing its own audience and pins, so a fix to one reaches both. Done when both Workers use the crate and their tests still pass.
