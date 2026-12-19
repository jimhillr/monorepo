---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

The web release build is 3.5 MB of wasm, 980 KB gzip, well over WEB-304's 600 KB budget for JavaScript and wasm together, and the workspace Cargo.toml has no release profile tuned for size (WEB-307: opt-level "z" or "s", lto = true, codegen-units = 1, panic = "abort", strip = true). Add a size profile for the web build, measure again, and if it is still over budget find what pulls in the weight (auth_sdk's OIDC client is a likely candidate) or record the reason and baseline as WEB-304 allows. See [web.md](../../standards/docs/web.md). Found by the [live UX audit](../docs/audits/2026-12-19-cahokia-live-ux.md).
