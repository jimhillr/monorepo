---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The release wasm is 2.24 MB (592 KB gzipped) plus 59 KB of JavaScript, over WEB-304's 600 KB budget for JavaScript and wasm together, and the workspace has no size-tuned release profile (WEB-307: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`). Add the profile to `bear_down/Cargo.toml` (cookbook's is the model), check whether `bear_down_core` pulls simulation code into the web build that the page doesn't need (split a small types crate if so), and record the before and after sizes in the PR. Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
