---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Stacked pull requests
order: 20
added: 2026-12-08
---

`chores land` (the Gate Land CI fallback, [decision 0007](../docs/decisions/0007-gate-pushes-to-both-forges.md)) ignores the lease's new `open_heads`, `landed` and `fold` fields, so during a Worker outage it lands stacks in ready order and merges from the old fork point. Port `forge/merger/src/stack.rs` (`stacked_on`, `stack_base`) into the shared landing code it uses, report `waits_for` and `carried` like the Worker does, and add the same tests. Done when a lease for a stacked change makes `chores land` report `waits_for` instead of landing.
