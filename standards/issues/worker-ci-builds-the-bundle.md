---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

The cloudflare-worker ci task runs cargo clippy and cargo test for wasm32 but never worker-build, which sets WASM_BINDGEN_USE_JS_SYS=1 and changes what #[wasm_bindgen] expands to. So forge/reviewer's async sweep export (PR 1348) passed PR CI and broke every Nightly CD run from Dec 9 (https://github.com/jimhillr/monorepo/actions/runs/48925875069) until it got a direct js-sys dependency. Make the ci task for Worker projects build the release bundle too (or at least run cargo check with WASM_BINDGEN_USE_JS_SYS=1 for wasm32), keeping within the CI speed budget in standards/docs/ci.md.
