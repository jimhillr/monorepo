---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 40
added: 2026-12-20
---

What a result means once `main` has moved ([plan](../docs/plans/2026-12-run-ci-once.md) phase 4), under [forge decision 0023](../docs/decisions/0023-fix-main-fast-not-more-checks.md) (Jim, 2026-12-30: "i am okay with the occasional conflict as long as we can fix it quickly if the benefit is reduced ci cost").

A result for a change's head counts when it lands, however far `main` has moved, unless the change really conflicts. The gate asks for no run on the landing tree. It only records, for each landing, which projects both the change and `main` had touched since the result's base (`affected.sh` logic); [the check after landing](../docs/issues/land-safety-fresh-ci.md) reads that list.

The same gap covers repo-wide audit rules, such as two changes both claiming one Worker (NAM-203): the check after landing runs the audit too, instead of leaving it for the next change's CI to show.

Done when a green change behind `main` lands with no extra run, and its landing record names the projects that overlapped.
