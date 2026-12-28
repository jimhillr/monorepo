---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`cargo audit` on `cahokia/Cargo.lock` (2026-11-29) reports advisories no issue tracks yet. In the web build that ships to users: anyhow 1.0.100 is unsound in `Error::downcast_mut` (RUSTSEC-2026-0190, fixed in 1.0.103, through dioxus-core) and chrono 0.4.41 is unmaintained (RUSTSEC-2026-0543, through oauth2, which auth_sdk uses). In the desktop and dev stack: tokio 1.48.0 `AsyncFd` I/O safety (RUSTSEC-2026-0386, fixed in 1.51.6 or 1.53.3), memmap2 0.9.9 (RUSTSEC-2026-0186, fixed in 0.9.11) and rustix 1.0.7 (RUSTSEC-2026-0486, fixed in 1.1.6) through dioxus' subsecond. quinn-udp 0.5.13 (RUSTSEC-2026-0538) is in the lockfile but not built with today's features. Try `cargo update -p anyhow -p tokio -p memmap2 -p rustix -p quinn-udp` without bumping dioxus (pinned, AGENTS.md), run Cahokia's CI, and record a dated ignore with a reason in `cahokia/deny.toml` for anything the pin blocks. The rand 0.8.5 part of `cahokia/issues/threat-check-advisories-cahokia.md` is already done (the lockfile has 0.8.8); trim it there. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
