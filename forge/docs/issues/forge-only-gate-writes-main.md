---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 10
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

On 2026-12-05 GitHub's own auto-merge wrote main (#1130, 05:27 UTC), and at 06:26 UTC the old GitLab push mirror force-pushed it back, both outside the gate. Forge decision 0007 says the gate is the only writer of main, but the forges still let anyone with write access merge, auto-merge or push to main, so the rule is only a convention. The gate's stop caught it after the fact; nothing prevented it.

Make the forges enforce it:

- GitHub: [infra decision 0002](../../../infra/docs/decisions/0002-deny-by-default-main.md) adds a `Main` ruleset that restricts updates, with the jimhillr-gate App as its only door, and a `Main history` ruleset that blocks force pushes and deletions for everyone. That half is done once Jim applies it and deletes the `Default` ruleset ([human task](human/github-gate-ruleset.md)). With it on, the merge button and auto-merge fail for everyone but the gate.
- GitLab: protect main so only the gate's account may push or merge, and no one may force-push.
- Deploy keys get no bypass: the old push mirror wrote main with one (forge-push-mirror-stays-off).
- Break-glass stays possible: Jim, as admin, can still bypass, and the DR plan (operate-break-glass-dr-plan) says when and how, with a record.

Done when a test PR with auto-merge on can't merge on either forge, and a force-push to main is refused, while the gate still lands.
