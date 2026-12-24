# versions_trial

A one-off trial for phase 1 of
[deploy decision 0004](../../docs/decisions/0004-deploy-deliver-distribute.md)
([to-do](../../issues/three-d-10-prove-versions-on-a-worker.md)): does
Cloudflare let us put a version in production with no traffic, check it
there, move traffic in steps and move it back in seconds?

It uses one throwaway Worker,
[`jhr-sv-s1-gqkcz6yj`](../../docs/resources/jhr-sv-s1-gqkcz6yj.toml), and
one throwaway database,
[`jhr-db-s1-6h6j0wx1`](../../docs/resources/jhr-db-s1-6h6j0wx1.toml), with
made-up rows. No product, no customer data, no secret. The research note
that writes up the results deletes this folder.

## How it runs

Agents hold no Cloudflare token, so the trial runs where deploys do: Push
Main runs `mise run release` (builds the Worker and the `trial` program with
no secrets) and `mise run deploy`, which runs the program. It makes the
Worker and database, tries each claim, prints one notice per claim on the
run's page, and deletes both, also when a claim fails. It refuses any name
that isn't an `s1` resource ID ([`plan.rs`](src/plan.rs)).

A run takes about 25 minutes, mostly waiting for crons. It gives up after 50
and cleans up, well inside the job's 90. It starts only when neither name
exists, so it deletes only what it made, and two runs can't clash. A run
cancelled half way leaves both behind, and the next one stops and says so.

It runs only when a change to it (or to the tasks it shares) lands on
`main`. Weekly CD calls its deploy too, and there it does nothing.

Its job runs beside the other projects' deploys and in no shared queue, so
nothing waits for it.

## What it tries

| Question | How |
| --- | --- |
| Can a version be uploaded before the Worker exists? | `wrangler versions upload` first of all |
| Does an upload serve anyone? | 30 plain requests right after it |
| Can the add migration go before the upload? | Applied with `a` on all traffic; `a` still answers, then `b` reads the new column |
| Do the Version URL and the override header reach a version at 0%? | Both, on the Worker's `workers.dev` host, before and after `b` joins the deployment |
| How fast and how exact is a split? | 90/10, then 200 plain requests |
| Do a page and its script come from one version? | 50 pages at 50/50 with no key, 50 with a `Cloudflare-Workers-Version-Key` each |
| Which version does a cron run? | A cron every minute at 50/50 writes the version it ran on |
| Does an upload change the crons? | `b` is uploaded with another schedule |
| How fast is a switch, and a shift back? | Seconds until 20 answers in a row are from the wanted version |
| Can the last 100 versions be deployed? | 101 uploads, then the newest, the 100th and the 101st |
| Can Version URLs be turned off for one Worker? | `preview_urls = false`, then `wrangler triggers deploy` |

Queue consumers aren't tried: no project uses a Queue, and the deploy token
has no Queues permission. Requests go one at a time, about 1,000 in all, so
this counts answers and is not a load test (PERF-201).

## Cost

$0: one Worker, one cron and one small database for about half an hour,
inside what the account already includes.
