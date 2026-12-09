---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Keep each CI tool's version in one place, as Cargo Anvil does with its generated `versions.just` ("Do not maintain a second tool-version list", [comparison](../docs/research/2026-12-cargo-anvil-compared.md)). Today some versions are written inline: `cargo install -q worker-build --version 0.9.0` in [cloudflare-worker.toml](../tasks/cloudflare-worker.toml), and `cargo install` in deps-check.sh and workflows-check.sh. Move them to mise `[tools]` (or forge decision 0006's tools.lock for our own CLIs) and add an audit rule that fails a `cargo install --version`, `npx pkg@x` or similar pin in a task file, script or workflow ([toolchain.md](../docs/toolchain.md#pinning-versions)).
