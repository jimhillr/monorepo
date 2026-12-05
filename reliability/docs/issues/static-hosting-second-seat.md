---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "reliability / Phase 3: static hosting second seat"
order: 20
added: 2026-11-29
---

Bring a second seat for static site hosting to `ready` (row 2 of reliability/docs/vendors.md): publish one site's merge-check build, by commit SHA, to GitLab Pages or GitHub Pages in a sandbox, and write the port's conformance suite (same files, same security headers, same redirects, /version.json shows the SHA). First check each candidate's limits and whether it can send our Content Security Policy headers; if neither can, name a different SaaS B and stop. Needs the DNS research issue first.
