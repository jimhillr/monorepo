---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Name check / Phase 2: audit"
order: 20
added: 2026-12-06
---

Add an audit check (run by `mise run //:audit`) for [standards/docs/name-check.md](../../standards/docs/name-check.md): every file in a `<project>/docs/names/` folder has the front matter fields and the Trademark, Restricted words, Language and Verdict sections (NAM-103), and every project whose `docs/project.toml` makes it a product has a record for its display name (NAM-101), with a baseline of today's gaps that only shrinks. Also have `chores badges` or the PR summary check (PR-001) warn when a PR adds or changes a `docs/names/` record or a project display name without linking the record in `## Details`.
