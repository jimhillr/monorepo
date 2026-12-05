---
kind: todo
priority: priority
added: 2026-11-28
unblocks: "forge conformance case 5, and approved MRs passing the jimhillr-gate job"
runbook: forge/docs/runbooks/forge-gate-read-token.md
---

# forge-ci: the self-checking gate job and its read token

## Requirement

1. In `jim.hill.r/forge-ci`, replace `gitlab-ci.yml` with the contents of `forge/conformance/gitlab-ci.yml`. Only the `jimhillr-gate` job changes.
2. In `jim.hill.r/forge-sandbox`, go to Settings > Access tokens and create a project access token named `forge-gate-read`, with the **Reporter** role, only the `read_api` scope, and a 365-day expiry. Then in Settings > CI/CD > Variables, add it as `GATE_READ_TOKEN`: masked, not protected, not expanded.
3. To prove an approved MR passes, open the sandbox MR "[gate] case 5 standing MR" and tap **Approve**. Then tap Retry on its `jimhillr-gate` job, or let a running gate retry it.

## Why it can't be automated

forge-ci and project variables need Maintainer, and the agent's token is Developer on purpose. Conformance case 4 proves the agent can't change them. Only Jim's approval may count, so the positive check needs his tap.

## Runbook

[The gate's read token and forge-ci](../../runbooks/forge-gate-read-token.md): about 5 minutes, $0. Step 1 (forge-ci) was done on 2026-11-28.
