# Decision drift: the repo-wide decisions

- Actor: decisions
- Audit: decision-drift
- Target: standards
- Date: 2026-11-29
- Read at: `main` 6f0590f

## Since last look

First run of the decisions actor; there is no earlier report to compare
with.

## Scope

Every record in `standards/docs/decisions/` (0001 to 0021, 0025, 0028,
0029, 0031, and the 0007 terrars note), read in full, and each decision
item checked against the repo: workflows in `.github/workflows/`, the
`chores` commands, `standards/*.toml`, project folders, the issue files,
and the domain decisions that came later (forge 0001 to 0005, deploy 0001,
secrets 0001, risk 0001). Open GitHub PRs were read (read only) to find
where cited decisions went.

## Findings

1. **Seven cited decisions don't exist in the repo.** 0022 (#922), 0023
   (#924), 0024 (#926), 0026 (#943), 0027 (#939), 0030 (#996) and 0032
   (#1001) are open GitHub PRs, stranded when GitHub writes stopped, yet
   0013, 0029, `product-lifecycle.md` gates G1, G9 and G14 and the glossary
   cite them as decided, and `docs/project.toml` files name "decision
   0022" as their format. Change: land or un-cite them.
   [decisions-land-stranded-records](../../issues/decisions-land-stranded-records.md)
2. **0012 and 0016 contradict the money rules.** 0012 item 4 calls Jim's
   payments "owner contributions" and 0016 names
   `equity:owner-contribution`; `money.md` rule 2 and
   `cost/model/src/money.rs` book them as `liability:owed-to-jim:*`, as Jim
   ruled on 2026-11-28. The code is right; the decisions should be
   amended. [decision-0012-0016-owner-contribution-is-a-loan](../../issues/decision-0012-0016-owner-contribution-is-a-loan.md)
3. **Status lines are wrong on three records.** 0025 and 0028 say
   "Decided by Jim on merging" and are merged, but read Proposed; 0031
   merged in GitLab !11 but reads "waiting on Jim", while accepted 0029 and
   AGENTS.md already say every project *is* served on `<name>.jimhillr.com`
   (none is). Change: 0025 and 0028 to Accepted; ask Jim about 0031.
   [decision-status-0025-0028-0031](../../issues/decision-status-0025-0028-0031.md)
4. **0014's reviewer was replaced, then restored, and 0014 says neither.**
   Forge 0001 point 2 says the gate replaces `jimhillr-reviewer`; forge
   0005 restores it as an App or service account with only the
   `auto-reviewer` role. 0014 and AGENTS.md still say "a third GitHub
   account". Change: 0014 (note), forge 0001 point 2 (fix), AGENTS.md.
   [decision-0014-reviewer-after-forge-decisions](../../issues/decision-0014-reviewer-after-forge-decisions.md)
5. **0010 contradicts 0009 and 0011.** It puts state in R2 (0009 chose a
   D1 Worker and keeps R2 on Hold), has Jim make every token by hand (0011
   mints them) and a PAT on Jim's account for GitHub (the infra App), and
   checks `jimhillr-agt`'s user permissions (forge 0005: no machine users).
   Change: amend 0010.
   [decision-0010-stale-r2-and-hand-made-tokens](../../issues/decision-0010-stale-r2-and-hand-made-tokens.md)
6. **Superseded in part, not marked: GitHub-only pipeline decisions.**
   Deploy 0001 takes over push-main deploys, nightly CD, infra
   plan/apply/drift/mint; forge 0001 makes CI host-neutral. 0001 items 1
   and 8, 0007 items 5 and 10 (drift runs in `infra-drift.yml`, not
   `all-free-tier-usage.yml` as 0007 says), 0010 and 0011 still read as
   GitHub Actions only, plain Accepted. Change: add "Amended by" lines.
   [decisions-mark-moves-to-deploy-and-forge](../../issues/decisions-mark-moves-to-deploy-and-forge.md)
7. **0019's "one decision function" is three readers.** `forge/ci/gate.py`
   (Python) reads `reviewers.toml` on GitLab; `chores gate` still runs the
   old `human-review` tags; the gate Worker will be a third. Change: 0019
   names the one function and forge files the port.
   [decision-0019-one-decision-function](../../issues/decision-0019-one-decision-function.md)
8. **The cookbook management app is built differently from 0018.**
   Workers static assets instead of a `jimhillr-<project>-manage` Pages
   project with `manage_ui`, and curator roles as IaC by opaque Auth0 id
   (Jim, 2026-11-29: no manual Auth0 setup) instead of Jim assigning them
   in the dashboard. In flight on GitLab !42 to !44 and !49, not yet on
   main. Change: amend 0018, and fix
   `cookbook/issues/manage-auth0-curator-role.md`.
   [decision-0018-management-app-hosting-and-roles](../../issues/decision-0018-management-app-hosting-and-roles.md)
9. **0005 built differently in two places.** `pane/web/playwright.config.ts`
   reads `PLAYWRIGHT_CHROMIUM_PATH` instead of `CHROME_PATH`, and the review
   decks workflow downloads Chromium.
   [decision-0005-pane-and-review-decks-chromium](../../issues/decision-0005-pane-and-review-decks-chromium.md)
10. **0003 superseded in part, not marked.** Item 8's "only Jim can send"
    became four roles in 0020 item 7, and `ISSUES.md` became issue files
    (0006). [decision-0003-feedback-roles-and-issue-files](../../issues/decision-0003-feedback-roles-and-issue-files.md)

## Smaller notes

- Two files share number 0007: the decision and `0007-terrars-spike.md`, a
  note with no status line. Harmless, but the index lists only one; a
  future renumbering tool should skip notes.
- The decisions README is a hand-written index, which the domain-docs rule
  (generated indexes, no shared rows) says to stop adding rows to. Every
  status fix above touches it; generating it (`chores docs index`, domain
  docs phase 4) would end that.
- Open GitHub PRs #995 (0029) and #961 (0031) duplicate work that landed
  through GitLab !12 and !11; PR triage can close them once GitHub writes
  resume.
- Forge 0001 point 5 ("secrets are entered on each host by Jim") reads
  against 0011 and AGENTS.md (Infra Mint makes every non-bootstrap
  secret). Out of this target; for the secrets actor.
- Deploy 0001 and `forge/docs/project.toml` still say tier
  `software-development-platform`; covered by the planes rename.
- 0001's "Cloudflare is the only vendor besides GitHub and PostHog" is
  history, not a rule; the vendor list in AGENTS.md is the rule. No change.

## Already tracked

- 0001 items 1 and 2, PR previews and smoke on previews:
  `deploy/issues/preview-deploys-preview-task-standards-tasks.md`,
  `deploy/issues/run-smoke-tests-against-pr-preview.md`.
- 0001 item 3, weekly session review: `telemetry/issues/review-user-sessions-agent-skill-reads.md`.
- 0005 for cookbook and cahokia:
  `standards/issues/launch-chromium-pixel-5-playwright-projects.md`,
  `standards/issues/e2e-task-standards-tasks-dioxus-web.md`.
- 0007 phase 4, `claude.json` and the `claude-settings` skill:
  `infra/issues/iac-phase-4-claude-settings.md`,
  `infra/issues/resource-cleanup-phase-5-claude-settings.md`.
- 0015, never built (`chores quality`, `docs/quality.toml`, triage):
  `issues/code-quality-phase-1-*.md`, `phase-3-triage.md`,
  `phase-4-graduation.md` (GitHub PR #953 holds the ratchet).
- 0018 phases 1 to 4: `issues/feature-flags-phase-*.md`.
- 0019 tiers to planes: `issues/planes-rename.md`.
- 0020 and 0021 (`tenant_store`, `QuickVote`, the feedback Worker):
  `issues/user-feedback-phase-*.md`, `bear_down/issues/user-feedback-phase-7-quickvote.md`.
- 0028 Lighthouse CI and `chores site-check`:
  `standards/issues/web-standard-phase-2-lighthouse-ci.md`, `phase-3-site-check.md`.
- 0031 and the subdomain moves: `issues/jimhillr-com-phase-*.md` and each
  project's `jimhillr-com-phase-4-move-to-subdomain.md`.

## Not checked

- Live state: GitHub environments, rulesets, Auth0 and Cloudflare settings
  that 0007, 0010 and 0011 describe (read-only API checks were out of
  scope; the infra drift workflow covers them).
- GitLab main beyond what the GitHub mirror at 6f0590f shows, and the
  contents of GitLab MRs; finding 8 relies on the cookbook thread's notes.
- The domain decision folders themselves (forge, deploy, secrets, risk),
  except where they change a repo-wide decision.
- 0013's rule against real rate-limit events.
