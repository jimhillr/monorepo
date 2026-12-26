---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Standards decision 0001 point 1 (and `deploy/issues/preview-deploys-preview-task-standards-tasks.md`) deploys a preview of every web app from PR CI with the Cloudflare token. Deploy decision 0001 point 9 and plan sections 5.4 and 6 say no forge holds the app deploy token and forge CI owns only merge checks, but neither assigns previews. Building the preview issue as written would put the token back on every forge that runs MR CI; skipping it loses the UAT step. Decide who owns previews (most likely deploy, on `mr-updated`, to a `pr-<n>` alias with a preview-only token) in a decision amendment, then rewrite the preview issues to match. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 6.
