---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 70
added: 2026-12-24
---

Once Jim accepts [deploy decision 0004](../docs/decisions/0004-deploy-deliver-distribute.md): write its rules into the docs agents read. `deploy/AGENTS.md` gets the deploy and deliver rules (deploy never shifts traffic; every target has a policy; `hold` is Jim's to release). The root `AGENTS.md` gets one bullet for item 13 (every user-visible change ships behind a release flag that defaults to off) pointing here. The incident response runbook in `operate/docs/runbooks/` gets the undo order of item 18: flag back, then traffic back, then a revert. Update `deploy/docs/user/README.md` and mark item 11's "10% for 5 minutes" in decision 0001 as replaced by this decision. Done when `chores` audit passes and each of those files links the decision.
