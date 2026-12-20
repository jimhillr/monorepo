---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-03 in the [adversarial review](../docs/reviews/2026-12-12-adversarial-review/deck.md). `.github/dependabot.yml` takes a new release the week it is published, and the reviewer bot approves patch and minor bumps with no person, so a poisoned upstream release reaches secret management and the gate with no waiting period. Add a 7-day `cooldown` to every entry (security updates stay immediate), extend SEC-006 in `standards/docs/security.md` so the audit fails an entry without one, and note it in `standards/docs/licenses.md` beside the dependency rules. $0.
