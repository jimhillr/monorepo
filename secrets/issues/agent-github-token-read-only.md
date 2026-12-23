---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 6: public dependencies cleared"
order: 62
added: 2026-12-23
---

Stop handing agent sessions a GitHub token that can write ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), "Guarding main without rulesets", layer 1). Today `POST /mint {"host":"github.com"}` returns an agent App token with `contents: write`, `workflows: write`, `pull_requests: write` and `issues: write` (`agent_token_request` in `secrets/service/src/github.rs`). The `Main` ruleset stops it writing `main` now, but GitHub Free doesn't enforce rulesets on a private repository, so after the flip any session could push `main`. Pushes and PR writes already go through the relay, which refuses `main` and tags (`git_relay.rs`).

Make the session token read only (`contents`, `pull_requests`, `checks`, `statuses`, `actions`, `metadata` read), keep the write token inside the relay, and move any write a session still makes with the minted token (check `chores creds` and the skills under `.agents/skills/` for direct `gh api` writes) onto relay routes. Secret management changes need Jim's second approval (decision 0010). Done when a minted session token is refused a push to a `claude/*` branch and to `main`, and `chores creds push`, `creds pr` and `creds change update` still work.
