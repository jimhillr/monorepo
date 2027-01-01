---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The security notices left on `cahokia/Cargo.lock` after the updates of 2027-01-01 (`cargo audit`: no vulnerabilities, 6 warnings). Each waits on someone else:

- **In the web build:** chrono 0.4.41 is unmaintained (RUSTSEC-2026-0543), with no fixed version. It comes through `oauth2`, which `auth_sdk` uses, so it goes when `auth_sdk` replaces that crate or `oauth2` drops it.
- **In the desktop and mobile apps only,** through Dioxus' webview: glib 0.18.5 is unsound in its `Iterator` impls (RUSTSEC-2024-0429, GHSA-wrw7-89jp-8q8g, moderate, fixed in 0.20) and tao 0.34.5 (RUSTSEC-2026-0717, fixed in 0.37.2); rand 0.7.3 (RUSTSEC-2026-0097, build time only), fxhash 0.2.1 (RUSTSEC-2025-0057) and proc-macro-error 1.0.4 (RUSTSEC-2024-0370) have no fix in the versions the webview uses. `dioxus` is pinned (AGENTS.md), so these wait for the next Dioxus upgrade.

When the Dioxus pin moves, run `cargo audit` in `cahokia` again and delete what it no longer lists. `standards/scripts/deps-check.sh` passes without an ignore for any of them, so `cahokia/deny.toml` needs none; the glib alert can be dismissed on GitHub as tolerable risk. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
