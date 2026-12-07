---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr.com site / Phase 1: rebuild in Dioxus"
order: 10
added: 2026-12-07
---

Jim (2026-12-07): jimhillr.com, www, me and app are served today by the Netlify site jimhillr.netlify.app, and profiles/jimhillr was a start at moving it here that "needs to be scrapped and brought up to our dioxus standard". Scrap the Perseus/Sycamore app in profiles/jimhillr and rebuild it as a Dioxus web app on the standard tasks (standards/tasks/dioxus-web.toml, like cookbook), with its content as Markdown files read the way cookbook's data_md provider does (this replaces the content_provider crate, [issue](remove-content-provider-instead-similar-pattern.md)). Carry over what the Netlify site shows: capture it from a GitHub Actions run, since agent sandboxes can't reach jimhillr.com, and ask Jim which pages to keep and what me and app should show. Remove profiles/jimhillr from the sycamore pin in AGENTS.md in the same PR. Meets the web standard (WEB rules), user docs and /version.json. Plan: [infra decision 0001](../../infra/docs/decisions/0001-domain-registrar.md), [DNS runbook](../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md).
