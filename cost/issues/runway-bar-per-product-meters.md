---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 2: cost health"
order: 21
added: 2026-12-22
---

`cost health` gives every product the same capacity meters, because the
usage check reads account-wide totals (one Cloudflare account). Read each
product's own share instead: Workers requests and D1 rows per script and
per database from the GraphQL analytics API (the products' Workers and D1
databases are listed in each project's `docs/resources/`), and give each
product only the meters for what it uses, so a busy Bear Down game day
doesn't put Blue Eel into conserve mode. Keep the account-wide meters too,
since the account cap still stops everyone. See
[health.md](../docs/health.md#how-the-level-and-mode-are-made).
