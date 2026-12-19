---
added: 2026-11-29
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Machine identities"
order: 40
---

# Machine identities phase 4: the GitHub Apps and the ruleset

- Plan: [2026-11-machine-identities.md](../plans/2026-11-machine-identities.md) sections 2.1, 7 and 8
- Needs: GitHub's answer to the appeal, secret management's agent-session phase (secrets phase 2)

- `chores forge app-url <name>` prints the GitHub App creation link with the plan's permissions filled in, for Jim's [github-apps](human/github-apps.md) task.
- Secret management mints `jimhillr-agt` installation tokens. The gate and the reviewer sign their own.
- `infra/src/stacks/github.rs`: main requires `jimhillr/gate` with the gate App as expected source; required approvals 0; only the gate App bypasses for the fast-forward push. A credential change under decision 0010.
- Add conformance case 14 (agt can't approve, merge, push main or change settings; only the gate's status counts; main's committers are only agt and gate) and run it on GitHub.
