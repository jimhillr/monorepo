---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 6: public dependencies cleared"
order: 60
added: 2026-12-06
---

Fix everything that needs the repository public ([plan](../docs/plans/2026-12-private-github.md), table 'What depends on the repository being public'). Pane's anonymous GitHub API reads (pane/model/src/queue.rs, approvals.rs, acks.rs) move behind an authenticated route on forge/merger; pane/web/src/markdown.rs stops linking to github.com; controlled_chaos/evals.toml downloads point at R2; a security contact on our own origins (SECURITY.md, security.txt) replaces private vulnerability reporting; verify Dependabot on a private repo. Guard `main` without GitHub rulesets (plan section "Guarding main without rulesets"): GitLab protected branches let only jimhillr-gate push `main`; agent sessions stop getting a GitHub write token and push through a guard on secrets/service that refuses `refs/heads/main`, tags and foreign force-pushes; the gate compares both forges' `main` with its ledger, stops landings, restores a stray commit to a `stray/<sha>` branch and pages Jim; prove it with a drill. Add a chores check that fails on an anonymous GitHub read or github.com link in deployed code. Done when that check passes on main and the drill shows a stray push refused or put back on both forges.

Split out (2026-12-23) into their own to-dos: the read-only session token is [agent-github-token-read-only](../../secrets/issues/agent-github-token-read-only.md) and the security contact on our origins is [security-txt-every-origin](../../risk/issues/security-txt-every-origin.md). The rest stays here.
