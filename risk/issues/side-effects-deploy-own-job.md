---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 3: build-time code contained"
order: 30
added: 2026-12-19
replaced_by: [forge/issues/deploys-5-every-other-deploy.md]
---

Deploy in a job of its own. Since SEC-008, `mise run deploy` builds nothing, but it still runs on the same runner, in the same job, right after `mise run ci` and `mise run release` ([mise-projects.yml](../../.github/workflows/mise-projects.yml)). A compromised build script there can leave something behind for the deploy step: a file in `$GITHUB_ENV` or `$GITHUB_PATH` (such as `NODE_OPTIONS` or a fake `wrangler` first on the PATH), a changed `node_modules`, or a changed bundle. Move the deploy into a second job that downloads only the built folder as an artifact, installs wrangler from its pinned version, and gets the environment and its secrets; the build job gets none. Keep the release cache, the deploy-only skip and the cd evals working. Layer 3 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-3-build-time-code-cant-reach-secrets-deploy-split-sandbox).

Replaced by [deploys from our own runner](../../forge/issues/deploys-5-every-other-deploy.md), which never share a machine with project build code. Jim, 2026-12-26, chose to wait for that rather than split a job we are about to delete, and to fix [the infra steps](side-effects-secret-steps-build.md) now.
