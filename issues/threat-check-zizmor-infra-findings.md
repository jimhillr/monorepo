---
kind: fix
priority: priority
tags: [agent-generated]
epic: Threat check
order: 95
added: 2026-11-27
---

Clear the 20 SEC-005 (zizmor) findings the daily workflow audit reports, so
pane's "Threats: workflows" light turns green. All 20 are in workflows this
repo owns. Do the 7 high ones first.

Checked on 2026-12-24: an outsider can't exploit any of the 7. The two
`workflow_run` workflows run only code from `main`, and a fork's pull
request gets no secrets, so it can't mint an App token.

**High: 7**

- `github-app` (5): the `actions/create-github-app-token` steps in
  `infra-apply.yml` (2), `infra-drift.yml`, `infra-mint.yml` and
  `infra-plan.yml` mint a token with every permission the installation has.
  Add `permission-<name>` inputs for exactly what each step needs. This
  narrows token scopes, so it needs Jim's second approval and its own
  `credential-change` PR (decision 0010).
- `dangerous-triggers` (2): `pane-redeploy.yml` and `pane-report.yml` start
  on `workflow_run`. Neither checks out or runs pull request code:
  `pane-redeploy.yml` follows two workflows that have no pull request
  trigger, and `pane-report.yml` skips pull request runs and passes the
  run's fields through `env`. Replace the trigger if a simpler one works;
  otherwise ignore each file in `.github/zizmor.yml` with that reason.

**Medium: 13**

- `template-injection` (12): `${{ matrix.stack }}` inside `run:` in
  `infra-apply.yml` (6), `infra-drift.yml` (3) and `infra-plan.yml` (3). The
  matrix comes from folder names under `infra/out`. Move it to
  `env: STACK: ${{ matrix.stack }}` and use `"$STACK"`.
- `artipacked` (1): the checkout in `evals-fire-drill.yml` keeps its
  credentials. Set `persist-credentials: false`, or ignore it with a reason
  if the job pushes.

Run `bash standards/scripts/workflows-check.sh --all` to see them.
