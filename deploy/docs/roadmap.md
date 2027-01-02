# deploy roadmap

Dates are targets. Hard cost cap: $0, on Workers Free and forges' free minutes. Each phase's gate is checkable through `deploy conformance` (decision 0001, plan section 8).

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| Interim (now) | Nov 2026 | The merge gate lands each commit on both forges' `main` (forge decision 0007), and GitHub's existing `push-main` and `weekly-cd` deploy it: one deploying host, as the plan's option A requires. The GitLab push mirror that moved GitHub `main` before the gate is gone (2026-12-05, [runbook](../../standards/docs/runbooks/gitlab-to-github-deploy-mirror.md)). | Ends when phase 2 is live |
| 0. Local, nothing live | Dec 2026 | Done: the lease Durable Object, the deploy steps and conformance cases 1 to 7 under `wrangler dev` ([deploy/service](../service/README.md)). Left: a Free-plan CPU test with our biggest build. | Cases 1 to 7 green locally. The biggest build deploys within Free limits, or falls back to option B. |
| 1. Stopgaps and contract | Dec 2026 | Done: the gate's landing events carry their order and changed files, and a local deploy Worker takes them from the event hub's signed delivery. Left: `targets.toml`, and a per-project `concurrency` group on `push-main` on the current primary. | Events received by a local deploy Worker (done), sorted by the real `targets.toml` |
| 2. App deploys live | Jan 2027 | First step done: the service is on `deploy.jimhillr.com`, keeping each bundle Push Main builds ([to-do](../../forge/issues/deploys-2-keep-the-checked-bundle.md)). Then: `jimhillr-deploy` on Workers Free, holding the app deploy token. Forge stops rendering app deploy jobs. pane reads deploy records. Auto-rollback with pins. | Jim approves the deploy and the token move (decision 0010) |
| 3. Infra under CD | Jan to Feb 2027 | CD dispatches infra plans on MRs and applies on main to the primary forge's runner, under the lease. `tofu_state` accepts writes only from the lease holder. Nightly reconcile. Gradual Workers deploys. | Cases 8 to 11 green |
| 4. Credential level | Spring 2027 | The credential level and Infra Mint leave GitHub, with the forge OIDC token exchange | Jim approves (decision 0010) |
