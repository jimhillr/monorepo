# Issues

Every open task in this monorepo is one Markdown file in an `issues/`
folder: this one for repo-wide work, `<project>/issues/` for a project's
own, and [`human/`](human/) for tasks only a person can do. One file per
issue means parallel PRs add and close issues without touching the same
file, so they don't conflict. The format and rules are in
[standards/docs/issue-management.md](../standards/docs/issue-management.md).

To see the list, run `mise run //:issues` (it is generated, never
committed).

Which projects agents work first is set by Jim in
[genai/priorities.toml](../genai/priorities.toml) (format in
[genai/docs/priorities.md](../genai/docs/priorities.md)); run
`cargo run --quiet --manifest-path chores/Cargo.toml -- priorities` for
the table.

# Epic notes

## Product strategy

See
[standards/docs/plans/2026-11-product-strategy.md](../standards/docs/plans/2026-11-product-strategy.md)
(decision 0022, accepted). Phase 3's issues are added by phase 2.

## Feedback on every change

See
[standards/docs/plans/2026-11-deploy-feedback.md](../standards/docs/plans/2026-11-deploy-feedback.md).
They build on the mise workflows from PR #570 (`mise-projects.yml`,
`push-main.yml`, `pull-request-ci.yml`).

## Eval engine

See
[evals/docs/plans/2026-11-eval-engine.md](../evals/docs/plans/2026-11-eval-engine.md)
and decision 0003. Its issues moved to [evals/issues/](../evals/issues/)
under the epic "Evals roadmap", in the order of the
[evals roadmap](../evals/docs/roadmap.md) (2026-11-28). The phase 6 in-app
feedback issues move to the "User feedback" epic (PR 928), where one
feedback tool serves every role. The pane pages for it are
in [pane/issues/](../pane/issues/).

## Free tiers

See [standards/docs/free-tiers.md](../standards/docs/free-tiers.md).

## Cost check

See [cost/docs/plans/2026-11-cost-check.md](../cost/docs/plans/2026-11-cost-check.md)
(approved by Jim, 2026-11-26). One group per phase.

## Threat check

See [risk/docs/plans/2026-11-threat-check.md](../risk/docs/plans/2026-11-threat-check.md)
(approved by Jim, 2026-11-26). One group per phase.

## Risk rename

Jim, 2026-12-12: "Our domain is formally defined as risk, so we can drop
threat anywhere in our monorepo." The attention tags and `risk-reviewer`
were renamed first, then phase 1 moved the `threat/` project into `risk/`
(`risk check`); the other phases rename the
`docs/threat.toml` files, the THR rule IDs and the prose, then add a
guard. See
**Threat** in [the glossary](../standards/docs/glossary.md).

## User feedback

See [standards/docs/plans/2026-11-user-feedback.md](../standards/docs/plans/2026-11-user-feedback.md)
and decisions 0020 and 0021 (accepted, 2026-11-28): in-app help from each
project's user guide, support requests and feedback, built as libraries
each product runs on its own origin, with product data in tenant-scoped
D1 tables. One issue per phase, in this folder and in `sparkhill/` and
`bear_down/` `issues/`. Phase 1 replaces the eval engine's phase 6 model
issue.

Blue Eel's experts go first (Jim, 2026-12-22): the "Expert feedback"
epic in [sparkhill/issues/](../sparkhill/issues/README.md#expert-feedback)
builds their questions and notes in Blue Eel, then moves them onto these
crates as the plan's app manager role.

## Design system

See [design_system/docs/plans/2026-11-design-system.md](../design_system/docs/plans/2026-11-design-system.md)
(approved by Jim, 2026-11-26). One group per phase.

## Infrastructure as code

See [standards/docs/decisions/0007-infrastructure-as-code.md](../standards/docs/decisions/0007-infrastructure-as-code.md)
(accepted by Jim, 2026-11-26). One group per phase; phase 1 needs the
Auth0 credentials human issue first. We fix bugs found in `terrars`
upstream (Jim, 2026-11-26).

## Resource cleanup

See [standards/docs/plans/2026-11-resource-cleanup.md](../standards/docs/plans/2026-11-resource-cleanup.md)
(approved by Jim, 2026-11-26; Part 6 and phase 5, onboarding every live
resource to IaC, added in PR #674). One group per phase.

## Web standard

Goal: every deployed site meets [web.md](../standards/docs/web.md) (search,
agents, performance), checked by Lighthouse CI and `chores site-check`
([decision 0028](../standards/docs/decisions/0028-web-checks.md)). Phase 1
lists the sites; phases 2 and 3 add the checks as warnings with a baseline
per site. Each site's own fixes are issue files in its project.

## Review roles

See [decision 0019](../standards/docs/decisions/0019-review-roles.md): who
may approve what, as a matrix of domains and project planes in
`standards/reviewers.toml`. Work the phases in order; phase 1 needs PR 904
(the `Human review` check) merged first.

## jimhillr account

See [standards/docs/plans/2026-11-jimhillr-account.md](../standards/docs/plans/2026-11-jimhillr-account.md)
and [decision 0027](../standards/docs/decisions/0027-one-jimhillr-account.md):
every sign-in says "jimhillr account" and every product shares one Auth0
user pool. Jim accepted decision 0027 on 2026-11-28. Phases 2 and 3 are in
`infra/issues/`; phase 3's apply waits for his approval in
`infra-credentials`.

## Project isolation

See [decision 0026](../standards/docs/decisions/0026-project-isolation.md)
and [standards/docs/project-isolation.md](../standards/docs/project-isolation.md).
One `issues/write-isolation-guide.md` per project, in any order (products first);
`telemetry/docs/isolation.md` is the example. The last issue,
`standards/issues/project-isolation-strict-audit.md`, makes the check fail instead of warn.

## Name check

See [standards/docs/name-check.md](../standards/docs/name-check.md) (Jim,
2026-12-06). Phase 0 backfills records for names already live, by hand;
phase 1 adds the `chores name-check` helper; phase 2 makes the audit check
the records. Phases 1 and 2 don't wait on phase 0.

## Deterministic reviews

Project reviews become a deterministic weekly facts report per project,
run by the job engine, with an AI check only when Jim asks, from a
copyable prompt in pane (Jim, 2026-12-15,
[standards decision 0045](../standards/docs/decisions/0045-deterministic-project-reviews.md)).
Phase 1 is the `chores review-facts` command; phase 2 waits for the
job engine Worker; phase 3 needs phase 1.

## Every name can change

See [standards/docs/name-mutability.md](../standards/docs/name-mutability.md)
(Jim, 2026-12-19,
[standards decision 0048](../standards/docs/decisions/0048-every-name-can-change.md)).
Phase 1 (the audit and `chores resource-id`) comes first: until it lands,
no new Pages project. Phases 2 and 3 don't wait on it; phase 4 needs the
baseline from phase 1, and moves Workers and Pages projects only after
phase 2.
