---
kind: fix
priority: priority
tags: [agent-generated]
epic: Threat check
order: 95
added: 2026-11-27
replaced_by: [operate/issues/jobs-infra-drift.md, deploy/docs/issues/deploy-phase-3-tofu-dispatch.md, secrets/issues/mint-in-pane-3-every-write-through-pane.md, secrets/issues/mint-in-pane-4-service-mints-roots.md]
---

Clear the last 6 SEC-005 (zizmor) findings, all high and all `github-app`, so
pane's "Threats: workflows" light turns green. Checked again on 2026-12-26:
an outsider can't exploit them, because a fork's pull request gets no
secrets and so can't mint an App token.

Each `actions/create-github-app-token` step below mints a token with every
permission its App's installation has. Add `permission-<name>` inputs for
exactly what the step needs. This narrows token scopes, so it needs Jim's
second approval and its own `credential-change` PR (decision 0010).

- **Read App, 3 steps:** `infra-plan.yml`, `infra-drift.yml` and the plan
  job of `infra-apply.yml`. The App has only Administration: read and
  Metadata: read
  ([runbook](../../standards/docs/runbooks/github-app-infra-read.md)), so
  `permission-administration: read` should do.
- **Credentials App, 3 steps:** the `apply-credentials` job of
  `infra-apply.yml`, `infra-mint.yml` and `infra-bootstrap-admin.yml`. The
  App has Secrets, Environments, Variables and Administration: write
  ([runbook](../../standards/docs/runbooks/github-app-infra.md)). Work out
  what each uses. `infra-bootstrap-admin.yml` sets one environment secret.
- **Variables has no input.** The action's v3.4.0 `action.yml` lists none,
  and `infra-mint.yml` says so. If Infra Mint writes a variable, narrowing
  it needs a newer version of the action, or an ignore in
  `.github/zizmor.yml` with that reason.
- **Asking for a permission the installation lacks fails the step,** so a
  wrong guess stops every plan or mint. The PR's own Infra Plan run proves
  the read App; the credentials App is proven only by a run on `main`.

Run `bash standards/scripts/workflows-check.sh --all` to see them.

**Wait for the moves (Jim, 2026-12-26):** drift, apply, bootstrap and mint are all leaving GitHub, and their findings go with them, so don't narrow tokens in workflows we are about to delete. Work [the drift move](../../operate/issues/jobs-infra-drift.md) first. The one finding left at the end is `infra-plan.yml`'s read App, if the plan still runs in a forge's CI then.
