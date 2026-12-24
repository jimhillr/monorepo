---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 130
added: 2026-12-24
---

Distribute, part 3 of [deploy decision 0004](../../deploy/docs/decisions/0004-deploy-deliver-distribute.md), item 14. Add the `percent` stage: a signed-in person is in when a hash of the flag key and their user id falls under the flag's share, so the answer is stable, needs no stored list, and raising the share only adds people. Signed-out visitors never get it (item 17). The Flags page sets the share and says roughly how many people that is. Property tests: stable per person, monotone as the share rises, and spread evenly across flags. Done when a flag at 25% is on for the same quarter of test users on every request.
