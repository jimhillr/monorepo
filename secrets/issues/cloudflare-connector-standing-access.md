---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-07
---

Agent sessions carry a Cloudflare connector signed in as Jim's own Cloudflare user (checked 2026-12-07), which is standing access to a live system and could write outside IaC ([risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)). The `claude-connectors` settings check in [settings.toml](../../standards/settings.toml) expects it to be read-only, but nothing proves it. Find out which scopes the connector holds (Jim may need to look in claude.ai > Settings > Connectors: if so, add a human task with its runbook). If it can write, either scope it to read-only or drop it in favour of a broker-minted read token per session. Add a line to [claude-setup.md](../../standards/docs/runbooks/claude-setup.md) that agents use it only to read.
