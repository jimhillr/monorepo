---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

design_system's `ci` task builds, lints and tests `design_system_dioxus` only for the host, so the browser code every web app runs (the `#[cfg(target_arch = "wasm32")]` `web` module, the wasm `use_theme`, and `Delivery::Files` as the default) is never compiled or linted here. A break there shows up first in pane, bear_down, cookbook or cahokia CI. Add the `wasm32-unknown-unknown` target to the project's rust tool in `design_system/mise.toml` and run `cargo clippy -p design_system_dioxus --target wasm32-unknown-unknown -- -D warnings` in `ci`. Done when a type error inside `mod web` fails design_system's own CI. Report: [libraries pattern-drift](../docs/audits/2026-11-29-libraries-pattern-drift.md).
