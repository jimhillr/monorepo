---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Split Blue Eel's experts' pages out of every learner's download again ([standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 5), without breaking the app. The split of 2026-12-22 (`dx bundle --wasm-split --features experts-split`, [`split.rs`](../blue_eel/src/experts/split.rs)) was turned off on 2026-12-23: dioxus-cli 0.7.10's splitter left bytes out of the main file that the main file still uses. One was the `{}={}` text template that `authorize_base` ([`learner_session.rs`](../blue_eel/src/learner_session.rs)) shares with the experts' pages, so it wrote nothing and nobody could sign in. Any text the two parts share can go the same way.

Unsplit, the main wasm is 974 KB gzipped, not 848 KB, and the first visit is further over SPRK-013's 600 KB budget, which it already missed. Either report it to Dioxus and take a fixed release, or load the experts' pages as their own small app on the same origin. Before turning a split on, serve the release build and pass every `@smoke` test against it, [`release-build.spec.ts`](../blue_eel/e2e/release-build.spec.ts) included, and compare the text in the split and unsplit files. Also consider running those tests on the built site before the deploy, not only after it.
