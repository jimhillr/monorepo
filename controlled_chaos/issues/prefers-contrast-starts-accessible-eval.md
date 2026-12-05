---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

CHAOS-004 promises that accessible mode "starts on in a browser that asks for more contrast", but no eval checks it: `prefers_more_contrast()` in `src/settings.rs` reads `matchMedia` only on wasm and returns `false` natively, so the start-up choice can't be tested. Pass the platform's answer in (a field or closure on the settings plugin, like `desktop_settings_path` takes `var`), add a native test that a `true` answer with nothing saved starts accessible and a saved choice still wins, and add it to [evals.toml](../evals.toml). The 2026-11-29 live walk saw it work once by hand. See the [audit report](../docs/audits/2026-12-05-controlled_chaos-requirements-reality.md).
