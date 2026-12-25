# operate/job_runner

The job engine's Linux step: one private Worker that starts a Cloudflare
Container from a pinned image, runs **one step from an allow-list** on a
read-only checkout of a commit, and keeps the exit code and log in R2
([off-Actions plan](../docs/plans/2026-12-off-github-actions.md), "Linux
steps for the job engine": Jim chose Container steps on 2026-12-20). It is
the first item on the critical path to a private repository
([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md)).

```mermaid
flowchart LR
  accTitle: How a job runner run flows
  accDescr: A bound Worker or a Cron Trigger calls the job runner Worker, whose one Runner Durable Object starts the Container, which fetches the commit read-only from the forge; the Runner keeps the log and result in R2.
  caller["Bound Worker<br/>(job engine, later CI and deploys)"] -- "POST /run<br/>service binding" --> worker["Job runner Worker<br/>jhr-sv-p1-7fmhtn6d"]
  cron["Cron Triggers<br/>self-test, workflow audit, eval results"] --> worker
  worker --> runner["Runner Durable Object<br/>one run at a time"]
  runner -- "start, POST /run, destroy" --> container["job-runner Container<br/>jhr-cp-p1-2ecdx1a4"]
  container -- "shallow fetch, read-only" --> forge["Forge (CHECKOUT_FROM)"]
  runner -- "runs/&lt;id&gt;/log.txt, result.json" --> r2[("R2<br/>jhr-os-p1-qkefkb4y")]
```

## Calling it

Only a Worker with a `[[services]]` binding to `jhr-sv-p1-7fmhtn6d` can
call it: it has no route, no workers.dev address and no preview URLs.

```http
POST /run
{"step": "git-log", "sha": "<40 hex characters, or the step's branch>", "inputs": {}}
```

The answer, also kept at `runs/<id>/result.json`:

```json
{"id": "20261223T061500123Z-git-log-main", "step": "git-log", "sha": "main",
 "commit": "89b653d…", "exit_code": 0, "timed_out": false,
 "log_key": "runs/20261223T061500123Z-git-log-main/log.txt", "log_bytes": 512,
 "started_at": "…", "finished_at": "…"}
```

- **Steps are code, not commands** ([src/step.rs](src/step.rs)). A step
  names its branch (`main` for most), its checkout depth, its Container
  instance type, its timeout, the inputs it takes and the file it makes, if
  any. Anything else is refused (`400`) before a Container
  starts, and refused again inside the Container. Today there are three:
  `git-log`, the dry run, prints the commit the way `git log -1` does;
  `zizmor` audits every GitHub Actions workflow (SEC-005) and exits with
  [zizmor's code](https://docs.zizmor.sh/usage/#exit-codes); and
  `eval-results` makes the eval results pane shows, from the
  `evals-results` branch.
- **One run at a time.** A second call while a step runs gets `409`.
- **Exit codes.** `0` passed; `124` the step ran past its timeout; `125` it
  never ran (refused, or the checkout failed); anything else is the step's
  own. `error` says why when the Container didn't answer.
- **Self-test.** Every day at 06:15 UTC the Worker runs `git-log` on `main`
  and also writes the result to `runs/self-test.json`.
- **Workflow audit.** Every day at 10:35 UTC it runs `zizmor` on `main` and
  writes `reports/workflow-audit.json`
  ([src/workflow_audit.rs](src/workflow_audit.rs)): the worst finding's
  severity, where the log is, and why if it couldn't finish. Pane's
  Threats: workflows light reads it. To see the findings, run
  `bash standards/scripts/workflows-check.sh --all`.
- **Eval results.** Every 6 hours, at 5 past, it runs `eval-results` on the
  newest commit of `evals-results` and writes `reports/requirements.json`
  ([container/src/eval_results.rs](container/src/eval_results.rs)): the
  same data pane's build puts in its snapshot. Pane shows it when it is
  newer, so new results need no rebuild of pane. Only a run that passed
  replaces the file, so a failed one leaves the last good results.
- **Health.** `/livez`, `/readyz`, `/healthz`, `/startupz`, `/infoz` and
  `/version.json`, on the Worker and on the Container.

## Credentials

None standing. The checkout reads `CHECKOUT_FROM` (in
[wrangler.toml](wrangler.toml)) without a token while the repository is
public. Before it goes private, each run gets a read-only token minted for
it ([to-do](../issues/job-runner-read-token.md)); the Container hands it to
the transport as a credential, never in a URL, and cuts it out of the log.

## Adding a step

1. Add a variant to `Step` in [src/step.rs](src/step.rs) with its name,
   branch, depth, instance type, timeout, inputs and output file.
2. Run it in [container/src/steps.rs](container/src/steps.rs). A step that
   needs a tool (zizmor, gitleaks, OpenTofu) adds that one static binary to
   [container/Dockerfile](container/Dockerfile), from its own build stage or
   a `COPY --from=` of its own image pinned by digest (IMG-001 to IMG-003;
   check that the image's binary is static), and runs it with a
   fixed argv; never through a shell.
3. Declare its Container minutes in [../docs/cost.toml](../docs/cost.toml).

## Building and testing

The rules ([src/run.rs](src/run.rs), [src/step.rs](src/step.rs)) are plain
Rust, so `cargo test` checks them natively; [src/glue.rs](src/glue.rs) is
the workers-rs glue and builds only for wasm. The Container binary is its
own project in [container/](container/), which uses those rules.

```sh
mise run ci                              # the Worker
(cd container && mise run ci)            # the Container binary
cd container && cargo run -- run https://github.com/jimhillr/monorepo.git main
docker buildx build --platform linux/amd64 -f container/Dockerfile .
```

Push Main CI/CD builds the image with no secrets, pushes it to
Cloudflare's registry and deploys the Worker pointing at its digest
([standards/tasks/cloudflare-worker.toml](../../standards/tasks/cloudflare-worker.toml)).
