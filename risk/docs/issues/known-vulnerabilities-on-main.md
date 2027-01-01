---
kind: fix
priority: priority
added: 2026-11-29
tags: [agent-generated]
not_live: "Checked with cargo-audit on 2026-12-28: 13 of the 20 findings are in starcraft (on hold), quinn-udp isn't in the web builds, and controlled_chaos's ruzstd and serde_json read only the game's own files"
---

# Fix the known vulnerabilities osv-scanner finds on main

GitLab's first full osv-scanner run (2026-11-29, job 18457614195 on MR !31) found advisories in lockfiles already on main. The MR pipeline now fails only on vulnerabilities an MR adds, so these no longer block MRs, but they still put end users at risk until fixed.

- `starcraft/Cargo.lock`: about 25 advisories, mostly `zstd-safe` (fixed in 7.4.0), `quick-xml` 0.31.0 (CVSS 7.5, fixed in 0.41.0), `ruzstd` 0.7.2 (7.5, fixed in 0.9.1), `crossbeam-epoch`, `event-listener`, `memmap2`, `tracing-subscriber`, and unmaintained `paste`, `rustybuzz` and `ttf-parser`. starcraft is on hold, so check whether it ships before spending on it.
- `telemetry/Cargo.lock`: GHSA-hpcx-3pw8-g3j2 (CVSS 9.8) against a crates.io crate named `telemetry` 0.1.0. Our own crate has the same name and version, so this is probably a false match: confirm, then rename the package or add an osv-scanner ignore with the reason.
- `cahokia`: 13 advisories (pipeline 3127307644). RUSTSEC-2024-0370 (`proc-macro-error` 1.0.4, unmaintained, no fixed version) comes in through `dioxus-desktop` 0.7.3, then `wry`, `gtk` 0.18 and `gtk3-macros`/`glib-macros` 0.18 (the Linux desktop webview). dioxus is pinned in AGENTS.md, so a lockfile update can't drop it: either write an osv-scanner ignore with that reason, or drop the desktop target.
- `luggage`: 33 advisories (same pipeline). Not yet triaged.
- `telemetry`, `threat`, `tofu_state` and `cued/worker` lockfiles: RUSTSEC-2026-0543 in `chrono` 0.4.45, no fixed version yet.

Done when `osv-scanner scan source --recursive .` on main reports only advisories with a written ignore and reason.
