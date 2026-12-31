---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 60
added: 2026-12-21
---

Phase 5 of [forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md): the `macos-15` matrix leg and the `macos-26` iPad job (`pull-request-ipad.yml`) can't use nftables. Either teach `forge/egress` to load `pf` rules from the same [egress.toml](../ci/egress.toml), or drop a macOS job if nothing needs it. Done when no CI job runs without an enforced allowlist.
