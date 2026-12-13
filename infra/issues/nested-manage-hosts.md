---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

Finish the nested management app hosts ([sparkhill decision 0003](../../sparkhill/docs/decisions/0003-management-app-host.md), SUB-002 in [subdomains.md](../../standards/docs/subdomains.md)). `zones.rs` has `nested_worker_host` and serves `manage.blue-eel.jimhillr.com` since 2026-12-13; still to do: add `nested_worker_host("manage.cookbook", "cookbook-manage")` once the `cookbook` host lands (thread "Move Cookbook to cookbook.jimhillr.com"), then retire the first-level hosts `blue-eel-manage.jimhillr.com` and `cookbook-manage.jimhillr.com` (live since #1469) once each app's holders use the nested host: drop their `worker_host` lines (or forget them with a `removed` block, which [synth.rs](../src/synth.rs) can't write yet; it has `import` and `moved`), add `[[retired]]` entries for both in [standards/resources.toml](../../standards/resources.toml) (`needs-human`), and drop their surfaces from `sparkhill/docs/threat.toml` and `cookbook/docs/threat.toml`. Nothing signs in on either first-level host, so dropping them from `zones()` causes no downtime and needs no `removed` block under infra decision 0003 (PR [#1494](https://github.com/jimhillr/monorepo/pull/1494)); the PR gets `iac-delete`.
