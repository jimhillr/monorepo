---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-15
---

Split Blue Eel's experts' pages into a lazy second bundle on the same host ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 5). Dropping `unsafe-eval` from the policy (threat SPK-T15) is [its own to-do](blue-eel-csp-without-eval.md) and doesn't wait for the split. Moving them in (2026-12-15) grew the release wasm from about 787 KB to 1,026 KB gzipped (measured on `cargo build --release --target wasm32-unknown-unknown`, before wasm-bindgen and wasm-opt), so they are about 23% of it, over the 20% the decision allows. Every learner downloads them today. Try Dioxus 0.7's wasm splitting (`dx bundle --wasm-split` with `#[wasm_split]` on the `/experts` route) and measure again; if it can't split, load the experts' pages as their own small app under `/experts/` on the same origin.
