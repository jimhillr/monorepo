---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
order: 60
added: 2026-12-15
---

Make every job run prebuilt, pinned binaries in a way that doesn't depend on GitHub (Jim, 2026-12-15: "As a part of our migration off of github, can we ensure things are running binaries."). Today the only prebuilt tool is `chores`, stored as a GitHub release and trusted through a GitHub attestation (forge decision 0006 amendment), and about 15 call sites still compile a shared CLI at run time ([ci-minutes-prebuilt-clis](ci-minutes-prebuilt-clis.md)). The forge-neutral shape, building on [forge decision 0006](../docs/decisions/0006-prebuilt-ci-tools.md):

1. **Built** by one `chores tools build` command (static musl, `--locked`, reproducible), run after a merge that touches a tool path. It runs on a forge runner for now: the job engine's free seat has no cargo or shell ([operate decision 0003](../../operate/docs/decisions/0003-job-engine.md) option A), so the build moves to its Containers or self-hosted seat when one is on. Jim chose Container steps for jobs that need an OS (2026-12-20, [plan](../../operate/docs/plans/2026-12-off-github-actions.md)), so the build can move there.
2. **Stored** keyed by the tool's tree SHA on main, in an R2 bucket made through `infra` and written only by the build's minted, short-lived token, with each forge's own registry as the second seat (decision 0006 point 4). Nothing reads GitHub Releases.
3. **Trusted** by its sha256 in `forge/ci/tools.lock` on main, reviewed like any change (decision 0006 point 6). A hash pin is forge-neutral and post-quantum safe, so it replaces the GitHub attestation, which is GitHub-only and classical ECDSA.
4. **Fetched** by `chores tools fetch`, which checks the pin before it runs anything. Only the first fetch of `chores` itself is `curl` plus `sha256sum -c`, read from the same pin file.
5. **Jobs that hold write keys** (Infra Mint and Apply, deploys, retire, the gate) switch last and only to pinned binaries. Until `tools.lock` lands they keep compiling from main's source, because a downloaded binary in a job with credentials is the AR-01 hole.
6. **Retire** `tools-chores.yml`, its releases and the attestation checks once every call site fetches from the pin, and point agent sessions and hooks at the same binaries (decision 0006 point 9).

Steps 1 to 4 are [ci-speed-phase-1](../docs/issues/ci-speed-phase-1-chores-tools.md) with R2 as the store; do them there and close this file when steps 5 and 6 are done.
