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
  cron["Cron Triggers<br/>self-test, workflow audit, licenses, secrets in history, live checks, eval results, infra drift"] --> worker
  worker --> runner["Runner Durable Object<br/>one run at a time"]
  pane["pane<br/>Run now"] -- "POST /start/&lt;job&gt;<br/>service binding" --> worker
  runner -- "start, POST /run, destroy" --> container["job-runner Container<br/>jhr-cp-p1-2ecdx1a4"]
  container -- "shallow fetch, read-only" --> forge["Forge (CHECKOUT_FROM)"]
  runner -- "infra drift only: state, hour-long GitHub token" --> others["State Worker and secret management<br/>(RPC, read-only)"]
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
  starts, and refused again inside the Container. Today there are seven:
  `git-log`, the dry run, prints the commit the way `git log -1` does;
  `zizmor` audits every GitHub Actions workflow (SEC-005) and exits with
  [zizmor's code](https://docs.zizmor.sh/usage/#exit-codes);
  `evals-observe` runs every live site's evals and checks the rules on `main`; `eval-results` makes the
  eval results pane shows, from them, the `evals-results` branch and the
  requirements on `main`; and `infra-drift` compares one `infra` stack's live
  settings with its state, using OpenTofu. `licenses` checks every
  dependency's license on `main` against `standards/licenses.toml` and exits
  with `2` when one breaks a rule. `secrets-history` runs gitleaks over every
  commit on every branch and tag (SEC-001) and exits with `2` when it finds
  a secret.
- **One run at a time.** A second call while a step runs gets `409`. The
  jobs below ask again for up to 10 minutes.
- **Exit codes.** `0` passed; `124` the step ran past its timeout; `125` it
  never ran (refused, or the checkout failed); anything else is the step's
  own. `error` says why when the Container didn't answer.
- **Started by hand.** `POST /start/workflow-audit`,
  `POST /start/licenses`, `POST /start/secrets-history` and
  `POST /start/infra-drift` run what their cron runs, report included, and
  answer `202` at once, because they take minutes
  ([src/start.rs](src/start.rs)). `GET` on the same path answers
  `{"job": "infra-drift", "running": true}` until it is done, then `error`
  if it failed. One at a time (`409`), at most three times a day each
  (`429`). Pane's Run now button calls it
  ([pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md)).
  It is a second `Runner` instance, the starter, whose alarm
  ([alarms.toml](alarms.toml)) does the work.
  The daily workflow audit starts through it too, without using up a
  person's three, so a start that breaks is noticed within 2 days
  without anybody pressing the button.
- **Self-test.** Every day at 06:15 UTC the Worker runs `git-log` on `main`
  and also writes the result to `runs/self-test.json`.
- **Workflow audit.** Every day at 10:35 UTC it asks the starter to run
  `zizmor` on `main`, which writes `reports/workflow-audit.json`
  ([src/workflow_audit.rs](src/workflow_audit.rs)): the worst finding's
  severity, where the log is, and why if it couldn't finish. Pane's
  Threats: workflows light reads it. To see the findings, run
  `bash standards/scripts/workflows-check.sh --all`.
- **Licenses.** Every day at 10:50 UTC it runs `licenses` on `main` and
  writes `reports/licenses.json` ([src/licenses.rs](src/licenses.rs)): each
  problem found, where the log is, and why if it couldn't finish. Pane's
  Licenses light reads it. The rules are
  [chores/license_rules](../../chores/license_rules/README.md); `chores
  licenses` finds the same by hand.
- **Secrets in history.** Every Thursday at 15:10 UTC it runs
  `secrets-history` with the rules on `main` (`.gitleaks.toml`,
  `.gitleaksignore`) and writes `reports/secrets-history.json`
  ([src/secrets_history.rs](src/secrets_history.rs)): each finding's rule,
  file and commit, never the secret, where the log is, and why if it couldn't
  finish. Pane's Secrets in history light reads it. gitleaks reads history
  from a `git log` it starts itself, and the image has no git, so the step
  writes that patch in Rust
  ([container/src/history.rs](container/src/history.rs)) and gitleaks
  finds this program under the name `git`, which prints it. The step fails
  unless gitleaks says it scanned every commit in the patch.
  `bash standards/scripts/secrets-check.sh history` in a full clone finds
  the same by hand. What to do about a finding:
  [security.md](../../standards/docs/security.md#secrets).
- **Live checks.** Every day at 09:25 UTC it runs `evals-observe`: every
  project's `http` evals of what is live and each site's Rust live tests,
  built into the image, so a site that rarely deploys
  still has fresh evidence, and the rule each `rule` eval names, on `main`'s
  files and its newest 150 commits
  ([evals.md](../../standards/docs/evals.md#stages)). It keeps the last 8
  days of results in `reports/evals-observe.jsonl` and then makes the eval
  results again. A site that fails its evals is a result; the step itself
  fails, and keeps nothing, only when not one site's check passes. Pane's Live
  checks light goes red when the newest results are 2 days old.
- **Eval results.** Every 6 hours, at 5 past, it runs `eval-results` on the
  newest commit of `evals-results`, works out every verdict again with the
  live checks in it, and writes `reports/requirements.json`
  ([container/src/eval_results.rs](container/src/eval_results.rs)): the
  data pane's build puts in its snapshot, plus the live checks. Pane shows it when it is
  newer, so new results need no rebuild of pane. Only a run that passed
  replaces the file, so a failed one leaves the last good results.
- **Infra drift.** Every Monday at 15:43 UTC it runs `infra-drift` for each
  stack in `infra/out/` and writes `reports/infra-drift.json`
  ([src/infra_drift.rs](src/infra_drift.rs)): the resources whose live
  settings differ, by name, and why if a stack couldn't be checked. The
  `github` stack also reads whether private vulnerability reporting is on,
  which OpenTofu can't hold. Pane's
  Infra drift light reads it
  ([runbook](../docs/runbooks/infra-drift.md)).
- **Health.** `/livez`, `/readyz`, `/healthz`, `/startupz`, `/infoz` and
  `/version.json`, on the Worker and on the Container.

## Credentials

Only the `infra-drift` step has any, all read only
([runbook](../docs/runbooks/infra-drift.md#its-credentials)). The Runner
gathers them for one run ([src/tofu_glue.rs](src/tofu_glue.rs)) and hands
them to the Container in the ask. A step that holds credentials runs only the
newest commit on `main`, never one a caller names, because anyone can push a
commit to a fork and it can be fetched by its id. The Container gives
OpenTofu exactly the variables [src/tofu.rs](src/tofu.rs) lists for the stack,
and every one is cut out of the log.

The checkout itself has none. It reads `CHECKOUT_FROM` (in
[wrangler.toml](wrangler.toml)) without a token while the repository is
public. Before it goes private, each run gets a read-only token minted for
it ([to-do](../issues/job-runner-read-token.md)); the Container hands it to
the transport as a credential, never in a URL, and cuts it out of the log.

## Adding a step

1. Add a variant to `Step` in [src/step.rs](src/step.rs) with its name,
   branch, depth, instance type, timeout, inputs and output file.
2. Run it in [container/src/steps.rs](container/src/steps.rs). A step that
   needs a tool (evals, zizmor, OpenTofu, gitleaks) adds that one static binary to
   [container/Dockerfile](container/Dockerfile), from its own build stage or
   a `COPY --from=` of its own image pinned by digest (IMG-001 to IMG-003;
   check that the image's binary is static), and runs it with a
   fixed argv; never through a shell.
3. A step that needs OpenTofu (plan and apply next) reuses the ask in
   [src/tofu.rs](src/tofu.rs), and says `true` in `Step::holds_credentials`.
4. Declare its Container minutes in [../docs/cost.toml](../docs/cost.toml).

## Building and testing

The rules ([src/run.rs](src/run.rs), [src/step.rs](src/step.rs)) are plain
Rust, so `cargo test` checks them natively; [src/glue.rs](src/glue.rs) is
the workers-rs glue and builds only for wasm. The Container binary is its
own project in [container/](container/), which uses those rules.

```sh
mise run ci                              # the Worker
(cd container && mise run ci)            # the Container binary
cd container && cargo run -- run https://github.com/jimhillr/monorepo.git main
(cd container && TOFU=<path to tofu> cargo test -- --ignored drift)   # the drift step with the real OpenTofu
(cd container && GITLEAKS=<path to gitleaks> cargo test -- --ignored gitleaks)   # the secrets scan with the real gitleaks
docker buildx build --platform linux/amd64 -f operate/job_runner/container/Dockerfile .   # from the repository's root
```

Push Main CI/CD builds the image with no secrets, pushes it to
Cloudflare's registry and deploys the Worker pointing at its digest
([standards/tasks/cloudflare-worker.toml](../../standards/tasks/cloudflare-worker.toml)).
