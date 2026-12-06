---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The webapp and website developer docs drift from their mise tasks. `blue_eel/README.md` says the `@smoke` tests are "Begin, tracing, every level, saved progress, privacy and install", but the settings panel, sequence, technique and wrong-page tests are `@smoke` too (`e2e/settings.spec.ts`, `technique.spec.ts`, `not-found.spec.ts`); its Building section says `cargo build` and `dx serve` where `mise run dev` (dx on port 8080, which the Playwright config expects) is the command. `website/CONTRIBUTING.md` lists only Rust, Perseus, wasm-bindgen and wasm-opt, though `mise.toml` also installs Node 24 for the e2e tests, and its Test section doesn't say that `mise run test` and `ci` also export the site and run Playwright (`mise run e2e`). Make each say what its `mise.toml` does. Found by the [docs-truth audit](../docs/audits/2026-11-29-docs-docs-truth.md).
