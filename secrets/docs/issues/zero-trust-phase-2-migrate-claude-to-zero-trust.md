---
added: 2026-12-02
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 30
---

# Zero-trust Phase 2: migrate Claude interactive and scheduled tasks off AGENT_KEY

- Plan: [2026-12-zero-trust-dev-plane.md](../plans/2026-12-zero-trust-dev-plane.md)

After Jim chooses the unattended scheduled-task option in the plan's Questions for Jim (Option A hybrid Access Service Token JWT vs. Option B connector-only) and Phase 1 lands: switch interactive Claude Code threads onto `chores creds login` (24-hour session / 5-day rotating refresh cap, matching [gemini-setup.md](../../../standards/docs/runbooks/gemini-setup.md) with zero static keys), move deterministic scheduled PR creation (`evals-triage`, due `settings-check-*.md`) to GitHub Actions OIDC where practical, and implement the chosen unattended auth flow (under Option A, mint one Cloudflare Access Service Token via API in `infra mint` (`infra/src/mint/`, declared in `infra/docs/secrets.toml`) — never in OpenTofu state — verify its Access JWT `common_name` in `secrets/service`, and store it only as a Claude Network Secret). Update [claude-setup.md](../../../standards/docs/runbooks/claude-setup.md), [jimhillr-environment.md](../../../forge/docs/runbooks/jimhillr-environment.md), and `chores creds`.
