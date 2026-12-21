# forge/probe

The one-week git 429 probe (forge issue
[github-git-429-probe](../issues/github-git-429-probe.md)): a Cloudflare
Worker, `jhr-sv-p1-hqgzc06v` ([record](../docs/resources/jhr-sv-p1-hqgzc06v.toml)),
that proves what GitHub's front door keys its git 429s on, as set out in
[the research](../docs/research/2026-12-git-429-cause.md#the-probe-that-would-prove-it).

It is a deliberate, time-boxed exception to rule 2 of
[forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md)
(no git over HTTPS to github.com from a Worker), approved by Jim on
2026-12-21 ("Run the probe."). The PR that writes up its results deletes
it.

## What one run does

1. Reads Cloudflare's trace page for the site it runs in (`colo`).
2. Asks `checkip.amazonaws.com` (`ADDRESS_URL`: AWS, not Cloudflare, IPv4
   only like github.com) which address the request came from, and httpbin
   (`ECHO_URL`) which headers it carried. httpbin is behind Cloudflare, so
   its address is Cloudflare's internal one, not what GitHub sees; rows
   from before this was deployed on 2026-12-21 (`echo_server` = `cloudflare`, IPv6
   address) used it for the address and don't count. No token goes to
   either host.
3. Asks secret management for a **read-only** agent App token over the
   `SECRETS` service binding (`probe_token`, Contents and Metadata read on
   `jimhillr/monorepo` only). Secret management refuses while github.com is
   stopped there, and the run records why.
4. Sends GitHub **one** `GET /jimhillr/monorepo.git/info/refs?service=git-upload-pack`
   with `Authorization: Basic` (the token), `User-Agent: git/2` and
   `Git-Protocol: version=2`. No request to GitHub can be built without a
   token ([`Token`](src/lib.rs), tested).
5. Asks the address host again, to see whether the address moved.
6. After a limit answer (a 429, or a 403 that says rate limit) only: one
   `GET https://api.github.com/rate_limit`, to see whether the API door is
   open from the same address, then **no run until `Retry-After` has
   passed** (rule 3; 300 seconds if GitHub gives none).

Each run keeps one row: time, trigger, site, both addresses, the trace
page's address, the git answer's status, whether `x-github-request-id` was
there, `retry-after`, `server`, `cf-ray`, content type and the first 100
characters of the body, the API answer, and any error. The headers the echo
host received are kept once a day for timer runs and on every run a
request started.

## When it runs

- **Timer:** the `Probe` Durable Object's alarm, every 10 minutes
  ([alarms.toml](alarms.toml); no Cron Trigger, since the account's are in
  use). About 144 reads of GitHub a day, against GitHub's guidance of 15 a
  second for a repository.
- **Request:** `POST /probe` on secret management, by an agent session
  with the agent key or a session token. The run happens in that
  request's invocation, not in the Durable Object, so its rows show what
  Cloudflare adds to a request a caller started (the research's H7).
- **The week starts with the first `POST /probe`** after both Workers are
  deployed, and ends 7 days later: after that the probe refuses every run
  and clears its alarm, so it sends nothing more even if nobody deletes it.

## Reading the results

`GET /probe` on secret management (agent key or session token) answers the
state, `ends_at`, a summary of every row by address, site and trigger (runs,
200s, front-door 429s with no request id, 429s with one, other answers, runs
that didn't reach GitHub, runs whose address moved), and the latest 200
rows (`?limit=n` for more). That summary is the table the research's
results section needs.

```bash
curl -sX POST "$RELAY/probe"          # start the week, or run once now
curl -s "$RELAY/probe?limit=1000"     # state, summary and rows
```

`$RELAY` is secret management's host; the session's network secret adds
the agent key.

## Routes of its own

Only status routes, on `jhr-sv-p1-hqgzc06v.jim-hill-r.workers.dev`: `GET
/health`, `/livez`, `/readyz`, `/startupz`, `/healthz`, and `/version.json`
(also `/infoz`). CI needs that host: it deploys only projects with a
`DEPLOY_URL` and checks `/version.json` there. No route starts a run. Its two Workers RPC methods, `run_now` and
`rows` ([src/rpc.rs](src/rpc.rs)), are for secret management only.

## Code

[`src/lib.rs`](src/lib.rs) is pure and tested natively (`cargo test`):
request headers, rows, stops, the week, the summary.
[`src/measure.rs`](src/measure.rs) (one run), [`src/glue.rs`](src/glue.rs)
(routes and the Durable Object) and [`src/rpc.rs`](src/rpc.rs) are the
workers-rs glue, built only for wasm.

## Cost

$0 now, at 5x and at 100x: about 150 timer runs a day, each about five
subrequests and one Durable Object write, inside the free amounts. It does
not grow with use, and it stops after a week.
