# chores issues

## Baked skills

See the [baked skills plan](../docs/plans/2026-11-baked-skills.md):
each command bakes one piece of routine agent work into a deterministic
script, called from a skill. Phase 2 adds the next commands in the plan's
ranking; the credit-window command waits for PR 819 (decision 0013).

## Deterministic reviews

Project reviews become a deterministic weekly facts report per project,
run by the job engine, with an AI check only when Jim asks, from a
copyable prompt in pane (Jim, 2026-12-15,
[standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md)).
Phase 1 is the `chores review-facts` command; phase 2 waits for the
job engine Worker; phase 3 needs phase 1.
