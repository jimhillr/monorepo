# forge decision-drift audit, 2026-12-05

- Actor: operate
- Audit: decision-drift
- Target: forge

Charter: keep deploys, rollbacks, monitoring, backups and incidents
working the way their decisions say. Rules read: [deploy/README.md](../../../deploy/README.md),
[repo-health.md](../../../standards/docs/repo-health.md), AGENTS.md, and the
two Dec 5 incidents' issues in [docs/issues/](../issues/).

## Since last look

The operate actor's last run was the
[deploy decision-drift audit of 2026-11-29](../../../deploy/docs/audits/2026-11-29-operate-decision-drift.md);
this is its first look at forge. Forge's only earlier audit is the cost
actor's [cost-drift of 2026-11-29](2026-11-29-cost-cost-drift.md).
Since then the gate went live (decision 0007, 2026-12-01) and stopped
twice on 2026-12-05, which is why this lens came here.

## Scope

All eight accepted forge decisions in [decisions/](../decisions/), each
checked against main at `c1c737f`: `forge/merger/src/` (land, coord,
wire, hub, decide), `forge/commit`, `forge/reviewer/src/` and both
`wrangler.toml` files, `forge/ci/`, `forge/src/` (conformance),
`.github/workflows/`, `.github/dependabot.yml`, `SECURITY.md`,
`standards/reviewers.toml`, `infra/src/stacks/github.rs`, the last 15
commits' author and committer, and, read-only through the GitHub API, the
repository's rulesets, the effective rules on main, auto-merge and private
vulnerability reporting.

What holds: 0007's in-Worker landing is built as decided (receive-pack
pushes with the expected old main, tree swap when main moved, catch-up of
a forge that was down, one `forge_commit` crate shared with `chores
land`); 0008's `forge/reviewer` Worker exists in dry run and the merger
counts `auto_reviewer` approvals only through `reviewers.toml`
(`merger/src/hub.rs`); repository auto-merge is off; GitHub private
vulnerability reporting is on (0003 point 4).

## Findings

1. **0001 reads as current where later decisions replaced it** (the
   primary-and-mirrors gate, "replaces jimhillr-reviewer", one account per
   host). [decision-0001-mark-amendments](../../issues/decision-0001-mark-amendments.md)
2. **Commit identities differ from 0005 point 3.** Main's commits are
   authored by `Claude <noreply@anthropic.com>` (as AGENTS.md allows) and
   committed by `jimhillr-gate <jimhillr-gate@users.noreply.jimhillr.com>`,
   not the decision's `agt@`/`gate@jimhillr.com`. Jim to choose.
   [commit-identity-matches-decision-0005](../../issues/commit-identity-matches-decision-0005.md)
3. **0001 point 3 names Renovate; the repo runs only Dependabot**, which
   triage and 0008 now depend on, so non-GitHub forges get no bumps.
   [renovate-or-dependabot](../../issues/renovate-or-dependabot.md)
4. **0008's fallback sweep isn't wired.** The reviewer has `/v1/sweep`,
   but the merger's cron never calls it.
   [reviewer-sweep-from-merger-cron](../../issues/reviewer-sweep-from-merger-cron.md)
5. **The conformance suite never runs on a schedule** (0001 point 8),
   though the gate changed several times since it went live.
   [conformance-runs-on-a-schedule](../../issues/conformance-runs-on-a-schedule.md)
6. **GitHub main has no required status check.** Only the hand-made
   `Default` ruleset is live; the IaC `CI` ruleset isn't, and `Default`
   still requires one approval rather than the `jimhillr/gate` status
   0005 point 5 decided.
   [infra/issues/github-ci-ruleset-not-applied](../../../infra/issues/github-ci-ruleset-not-applied.md)

## Smaller notes

- 0007's "How it works today" section still describes GitLab as the only
  writer with a push mirror; worth a dated "Before this decision" heading.
- 0007's build notes say to store the commit bytes before the first push
  and re-send them on retry; `land_glue.rs` rebuilds them from the lease
  each time. The lease fixes every input, so the SHA is the same; fine,
  but the decision text and the code tell different stories.
- `standards/reviewers.toml` says `forge/ci/gate` counts auto-reviewer
  approvals; on GitHub it is `forge/merger` (`hub.rs`).
- `forge/ci/gate.py` and `audit_scope.py` are still Python (on the
  shrinking list in `standards/python-files.toml`).
- Forge keeps its issues in `forge/docs/issues/`, while the issue standard
  says `<project>/issues/`; several domains do the same.

## Already tracked

- The push mirror that 0007 said would turn off at cutover:
  [forge-push-mirror-stays-off](../issues/forge-push-mirror-stays-off.md).
- Only the gate writes main, and the dormant `Gate` ruleset
  (`GATE_APP_ID = None`): [forge-only-gate-writes-main](../issues/forge-only-gate-writes-main.md)
  and the human task [github-gate-ruleset](../issues/human/github-gate-ruleset.md).
- 0006's prebuilt tools and `forge/ci/tools.lock` (not built yet): the
  `ci-speed-phase-*` issues.
- 0003's `security@` address, `security.txt` and a `SECURITY.md` that
  still says "there is no bounty" against risk decision 0001:
  [forge-phase-1-risk-domain](../issues/forge-phase-1-risk-domain.md).
- `chores forge render` (0001 point 1): [forge-phase-0-forge-render](../issues/forge-phase-0-forge-render.md).
- Turning the reviewer live: [reviewer-enable-live-approvals](../issues/reviewer-enable-live-approvals.md).

## Not checked

- Anything on GitLab (protected branches, Maintainers, service accounts,
  CI settings): the sandbox has no GitLab token. 0005's GitLab half and
  0007's "only gate and Jim are Maintainers" are unverified.
- Ruleset bypass lists: the read token can't see them.
- 0002 (hosting direction) is a direction with nothing to build yet.
