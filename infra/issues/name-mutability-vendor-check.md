---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Every name can change / Phase 2: vendor check"
order: 20
added: 2026-12-19
---

Settle the "Not confirmed" rows in the table in [standards/docs/name-mutability.md](../../standards/docs/name-mutability.md#which-names-are-fixed): can a Cloudflare Worker or Queue be renamed in place (dashboard, API or OpenTofu provider), and what happens to its `*.workers.dev` host, routes, custom domains, deploy token scope and Durable Objects when it is. Answer from Cloudflare's docs and API reference first; only test on a throwaway resource created and deleted by IaC, never on a live one. Also check GitHub App slugs and Auth0 custom domains. Update the table with links to what you found; a kind that renames in place no longer needs a resource ID.
