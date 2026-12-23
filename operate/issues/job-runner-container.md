---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 15
added: 2026-12-23
---

Build the job engine's Linux step: one small private Worker in a new `operate/job_runner/` that starts a Cloudflare Container from a pinned image, runs one command, and stores its exit code and log in R2 ([off-Actions plan](../docs/plans/2026-12-off-github-actions.md), "Linux steps for the job engine", Jim chose A on 2026-12-20; [private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), "Where we are (2026-12-23)": this is the critical path to a private repository).

Shape, following Bear Down's odds Container (`bear_down/live/src/oddsmaker.rs`, `bear_down/cli/Dockerfile`) and the container image standard (decision 0050):

1. **Image:** distroless or scratch, holding a static Rust `job-runner` binary and only the tools a step names (first: `git` and `gitleaks` for [jobs-security-scans](jobs-security-scans.md); OpenTofu next for [jobs-infra-drift](jobs-infra-drift.md)). Pinned by digest in the resource record. No shell.
2. **Port:** `POST /run {step, sha, inputs}` over a service binding only (`workers_dev = false`, no route). The runner checks out `sha` read-only through a minted, read-only forge token for that run, runs the step's fixed argv (steps are an allow-list in code, never a command string), writes `runs/<id>/log.txt` and `runs/<id>/result.json` to R2, and returns the exit code. Timeout per step.
3. **Credentials:** none standing. A step that needs one gets it minted per run from secret management by name (decision 0010 for new tokens).
4. **IaC and records:** resource record with a resource ID (NAM-202), `cost.toml` (container vCPU, memory and disk minutes against [limits.toml](../../standards/radar/limits.toml) FT-007 rows), `threat.toml` surface, vendor register row, `/version.json` and status routes, deploy through Push Main like other Workers (until phase 5 moves deploys onto this runner itself).
5. **Proof:** a dry-run step (`git log -1` on a given sha) run once live, its log read back from R2.

The same port is what the [Containers CI seat](../../forge/issues/private-github-containers-seat.md), the [tool builds](../../forge/issues/prebuilt-binaries-off-github.md) and the [deploys](../../forge/issues/private-github-phase-5-deploys-off-runners.md) use later, with bigger images. Keep the binary and port generic enough for them, but build only the first step here. Done when the dry-run step ran live and `jobs-security-scans` can call the runner.
