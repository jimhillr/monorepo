---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Search presence / Phase 1: verify every domain"
order: 10
added: 2026-12-20
---

Verify every domain we own with Google Search Console and Bing Webmaster
Tools through IaC (WEB-501 and WEB-502 in
[web.md](../../standards/docs/web.md), [decision 0052](../../standards/docs/decisions/0052-search-presence-and-reputation.md)).
`jimhillr.com` is verified with Google (PR
[#1784](https://github.com/jimhillr/monorepo/pull/1784)); still to do:
Bing's verification record for `jimhillr.com`, and both records for
`eel.education` once it is on Cloudflare DNS. List each domain in
`standards/web.toml` (after
[web-standard phase 1](../../standards/issues/web-standard-phase-1-site-list.md)). Add the two
human tasks, each with a runbook: add the search job's Google Cloud
service account to each property as a **Restricted** user, and create
the Bing Webmaster API key into secret management. Add both grants to
`standards/settings.toml`. Done when both consoles list every domain as
verified and the records are in `zones.rs`.
