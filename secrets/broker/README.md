# secrets/broker

`jimhillr-secrets`, the first slice of the secrets broker
([decision 0001](../docs/decisions/0001-secrets-domain.md)). It swaps an
agent session's `JIMHILLR_AGENT_KEY` for a 1-hour `jimhillr-agt` GitHub App
installation token ([forge decision 0005](../../forge/docs/decisions/0005-machine-identities.md),
[plan section 3](../../forge/docs/plans/2026-11-machine-identities.md#3-how-a-session-gets-a-token)).
Sessions call it through `chores creds`, never by hand.

| Route | Who | What |
| --- | --- | --- |
| `POST /mint` `{"host":"github.com"}` | agent key | `{"token","expires_at"}`, limited to `jimhillr/monorepo` and the agent's permissions |
| `POST /stop` `{"host","reason"}` | agent key | No mints for that host for an hour (stop on any rate limit) |
| `GET /health`, `GET /version.json` | anyone | Liveness and the deployed commit |

## Safety

- The token is limited to one repository and to Contents, Pull requests and
  Issues write, plus reads. No Administration, Workflows, Secrets or
  Environments, so it can't change settings or CI.
- At most `MINTS_PER_HOUR` (30) mints an hour per host, counted in a Durable
  Object, and a stop refuses every mint for an hour.
- Fails closed: with no `AGENT_KEY`, `GITHUB_APP_KEY` or `GITHUB_APP_ID`,
  nothing mints.
- Logs say who minted for which host and when it expires, never a token or
  a key.
- GitLab can't mint short-lived tokens for a service account, so for
  `gitlab.com` the broker hands out the `jimhillr-agt` token it holds as
  `GITLAB_AGT_TOKEN`, after checking with GitLab that it is still active.
  Sessions then hold no GitLab token in an environment variable. Forgejo
  comes later.

## Secrets

Set by Jim in the dashboard only (Worker > Settings > Variables and Secrets,
type Secret): `AGENT_KEY`, `GITHUB_APP_KEY` (the App's `.pem`) and
`GITLAB_AGT_TOKEN` (the `jimhillr-agt` service account token). The App ID
isn't secret, so it is a var in `wrangler.toml`. Runbooks:
[github-apps.md](../../forge/docs/runbooks/github-apps.md) and
[gitlab-service-accounts.md](../../forge/docs/runbooks/gitlab-service-accounts.md).

## Code

[`src/policy.rs`](src/policy.rs) (key check, hourly cap, stop) and
[`src/github.rs`](src/github.rs) (App JWT, token request) are pure and
tested with `cargo test`. [`src/glue.rs`](src/glue.rs) is the workers-rs
glue, built only for wasm.

## Try it locally

```bash
printf 'AGENT_KEY=testkey\nGITHUB_APP_KEY=x\n' > .dev.vars   # git ignores it
wrangler dev --var MINTS_PER_HOUR:1
curl -X POST -H 'Authorization: Bearer testkey' localhost:8787/mint -d '{"host":"github.com"}'
```
