---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
replaced_by: [forge/issues/deploys-5-every-other-deploy.md]
---

AR-02 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). The deploy step in `.github/workflows/mise-projects.yml` runs `mise run deploy` with `CLOUDFLARE_API_TOKEN` in the environment, so a project's `build.rs`, dependencies and own `mise.toml` run holding a token that can replace every Worker in the account and read its secrets. The reviewer bot approves product-plane agent PRs with no person, so that code may be code nobody read. Split it: build in a job with no secrets and upload the bundle; a second job downloads it and runs only a pinned `wrangler` on that bundle, with no `[build]` command, from `main`'s shared task files. Do the same for the Android keystore in `nightly-downloads.yml`: sign in a job that runs only the signer. Add a workflow test that no step with a deploy secret runs a project task. $0.

The release already builds with no token (SEC-008, PR [#1719](https://github.com/jimhillr/monorepo/pull/1719)). What is left, one runner for build and deploy, goes with [deploys from our own runner](../../forge/issues/deploys-5-every-other-deploy.md) (Jim, 2026-12-26); the Android keystore is in [side-effects-secret-steps-build](../../risk/issues/side-effects-secret-steps-build.md).
