---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

Finish the nested management app hosts ([sparkhill decision 0003](../../sparkhill/docs/decisions/0003-management-app-host.md), SUB-002 in [subdomains.md](../../standards/docs/subdomains.md)). `zones.rs` has `nested_worker_host` (Blue Eel's management hosts were retired on 2026-12-19, when its API moved to `api.blue-eel`); still to do: add `nested_worker_host("manage.cookbook", "cookbook-manage")` once the `cookbook` host lands (thread "Move Cookbook to cookbook.jimhillr.com"), then retire the first-level host `cookbook-manage.jimhillr.com` (live since #1469) once each app's holders use the nested host: drop its `worker_host` line (or forget them with a `removed` block, which [synth.rs](../src/synth.rs) can't write yet; it has `import` and `moved`), add a `[[retired]]` entry for it in [standards/resources.toml](../../standards/resources.toml) (`needs-human`), and drop its surface from `cookbook/docs/threat.toml`. Nothing signs in on the first-level host, so dropping them from `zones()` causes no downtime and needs no `removed` block under infra decision 0003 (PR [#1494](https://github.com/jimhillr/monorepo/pull/1494)); the PR gets `iac-delete`.
