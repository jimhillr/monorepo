# Agent rules for deploy

These rules cover every deploy of every jimhillr app and service, whichever
workflow or service runs it. The repo-wide rules in
[../AGENTS.md](../AGENTS.md) still apply.

## Every deploy says what it is (Jim, 2026-11-29)

"All deployments should include the deployed sha and time of deploy
somewhere in the app/service so that agents can introspect a live
app/service when debugging issues."

- Every deployed app and service answers `GET /version.json` at its
  production URL with:

  ```json
  {"project": "cookbook/cloudflare", "commit": "<full git SHA>", "deployed_at": "2026-11-29T02:17:19Z", "run": "<CI run URL>"}
  ```

  `commit` is the commit that was deployed (for a rollback, the commit
  rolled back to), and `deployed_at` is when this deploy ran, in UTC.
  `run` is the CI run that deployed it, or empty for a deploy outside CI.
- The shared deploy tasks in `standards/tasks/` do it for you:
  - Pages sites and game web builds (`cloudflare-pages.toml`,
    `bevy-game.toml`) and Workers with static assets
    (`cloudflare-worker-assets.toml`) write `version.json` into the
    folder they upload.
  - Every Worker deploy passes `DEPLOY_PROJECT`, `DEPLOY_COMMIT`,
    `DEPLOY_TIME` and `DEPLOY_RUN` as vars. A Worker without static assets
    (`cloudflare-worker.toml`, such as `telemetry`) must serve them itself
    at `GET /version.json`, as `telemetry/src/lib.rs` and
    `tofu_state/src/lib.rs` do. A new Worker adds that route in its first
    PR.
  - A project with its own deploy task does the same, as `tofu_state`'s
    `deploy:worker` does.
- `/version.json` needs no sign-in, sends `Cache-Control: no-store` where
  the code sets headers, and holds nothing secret: only the public commit,
  the time, the project and the run link.
- Checked after every deploy: `mise-projects.yml` ("Check live
  version.json") and `tofu-state-deploy.yml` fail the deploy job when the
  live `/version.json` doesn't name the deployed commit. An app behind
  Cloudflare Access (pane) can't be read without a sign-in, so its check
  is only a notice.
- The deploy service (decision 0001, phase 2) keeps this rule: it writes
  the same file, or sets the same vars, for every target it deploys.

## Debugging a live app

Read `<production URL>/version.json` first. If `commit` isn't what you
expect, the problem is the deploy, not the code: compare it with main, and
open `run` to see what deployed it.
