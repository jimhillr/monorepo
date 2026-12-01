---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Docs in their domains / Phase 3: Docs out of standards"
order: 20
added: 2026-11-28
---

`git mv` each domain page, plan and runbook from `standards/docs/` into its owning project (table in the plan): `cost.md`, `free-tiers.md`, `money.md` and `standards/money/` to `cost`; `evals.md` and the eval engine plan to `evals`; `infra.md`, the resource cleanup plan and IaC runbooks to `infra`; `secret-rotation.md` and credential runbooks to `secrets`; `security.md` to `risk` (already a pointer after !18) and the threat check plan to `threat`; `pull-requests.md` to `forge`; the deploy feedback plan to `deploy`. `cost.md`, `money.md` and the two cost plans move in !25. `free-tiers.md` needs a code change first, because `cost render` writes its tables at that path (`cost/cli/src/render.rs`). Update links, leave each old page as a short pointer, and update scripts or checks that read the old paths (`standards/scripts/*.sh`, `chores`, the audit) in a code MR once the GitLab code gate allows it.

Done when `standards/docs/` holds only repo-wide standards and pointers.

Plan: [standards/docs/plans/2026-11-docs-in-their-domains.md](../standards/docs/plans/2026-11-docs-in-their-domains.md).
