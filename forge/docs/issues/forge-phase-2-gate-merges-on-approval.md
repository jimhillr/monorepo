---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 2 (local work can start in phase 0)"
---

# Phase 2: the gate merges once Jim approves

- Needs: Jim's approval of the `forge-gate-merge` token and the gate deploy (credential change, decision 0010)

Jim, 2026-11-28: humans approve, and our process verifies the checks and merges. Build it as described in [the plan](../plans/2026-11-gate-merges-on-approval.md):

- Add the merge call (`sha` guard, `squash=true`) and the rebase-when-behind call to `forge/gate`.
- An approval survives only the gate's own rebases with an unchanged `git patch-id`.
- Check every condition in the plan before merging, and report the first failing one in the `jimhillr/gate` status.
- Add conformance case 13 to `forge conformance`, and run it on the sandbox.
- Write the human task for the Maintainer `forge-gate-merge` token. It's held only as a Wrangler secret, and listed in secret-rotation.md.
- Update the forge user guide: Jim's step is "tap Approve".
