---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
---

# Phase 2: deploy jimhillr-deploy and move app deploys to it

Deploy the Worker, Durable Objects and Workflow on Workers Free, with no payment method. Move the Cloudflare app deploy token from forge secrets into the Worker's secrets. Fetch merge-check artifacts from the forge by tree SHA, checked against the gate-signed hashes. Stop rendering app deploy jobs in `chores forge render`. pane reads deploy records. Turn on auto-rollback with pins, using Cloudflare's own version history. Amend forge decision 0001's GitLab unblock level 3 to mean "the gate sends merged events to deploy" instead of "Cloudflare tokens as GitLab variables".
