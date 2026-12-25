# Research: what Cloudflare Worker versions do on a real Worker

- Date: 2026-12-24
- Asked by: phase 1 of [deploy decision 0004](../decisions/0004-deploy-deliver-distribute.md),
  which rests on Cloudflare's docs until a real Worker shows each claim
- Feeds: decision 0004 (items 3, 7, 8 and its Context),
  [decision 0005](../decisions/0005-safe-to-deliver.md) and
  [the split of deploy from deliver](../../issues/three-d-20-split-deploy-from-deliver.md)
- Evidence: the nine notices on
  [Push Main run 51665425699](https://github.com/jimhillr/monorepo/actions/runs/51665425699).
  The program that made them is at `f6ce1b1e`, in
  `deploy/spikes/versions_trial` ([PR 2120](https://github.com/jimhillr/monorepo/pull/2120))

## Short answer

No claim in the decision's Context proved wrong. A version can sit in
production with no customers, be checked there, take a share of traffic
in under a second and give it back as fast. Three things need care:

1. **The override is not steady at first.** After ten answers in a row
   from the candidate, 3 of the next 30 still came from the old version.
   A smoke check has to read which version answered, and ask again when
   it was the wrong one.
2. **A split breaks pages unless something keeps them whole.** At 50/50, 31
   of 50 pages asked for a script the other version doesn't have. With a
   key per visitor, none did.
3. **A new Worker's first deploy must be `wrangler deploy`.** An upload
   is refused until the Worker exists.

## How it was tried

One throwaway Worker and D1 database (`s1` resource IDs, made-up rows)
on `workers.dev`, from Push Main with Wrangler 4. Version `a` had one
table, one page and one script; `b` added a column and had its own page
and script. Each answer named its version. Requests went one at a time,
so the counts are small and the shares are rough. The run took about 27
minutes, then deleted both resources and checked they were gone.

`$A` and `$B` are version IDs. Every command also had `-c <config>`.

## The decision's claims

| Claim | Holds? | Commands | What happened |
| --- | --- | --- | --- |
| An upload serves nobody | Yes | `wrangler versions upload`, then 30 plain requests | `a` 27, `b` 0, no usable answer 3 (see "Not explained") |
| A Version URL reaches a version that takes no traffic | Yes | `curl <Version URL>/items` | 200 from `b`, in no deployment, reading the production database |
| The override reaches a version at 0% on the Worker's own host | Yes, unsteady at first | `wrangler versions deploy $A@100% $B@0% -y`, then `curl -H 'Cloudflare-Workers-Version-Overrides: <worker>="$B"'` | `b` after 0.3 s; then `b` 27, `a` 3. Plain requests: `a` 30, `b` 0 |
| It needs the version in the deployment | Yes | The same header before `b` was deployed | `a` 10, `b` 0: ignored, with no error |
| A share moves in seconds | Yes | `wrangler versions deploy $A@90% $B@10% -y` | First plain request on `b` after 0.6 s; 200 requests: `a` 184, `b` 16 |
| So does a switch, and a shift back | Yes | `... $A@0% $B@100% -y`, then `... $A@100% $B@0% -y` | All on `b` after 4.8 s; all back on `a` after 0.7 s |
| The last 100 versions can be deployed | Yes, exactly 100 | 101 uploads, then `wrangler versions deploy <id>@100% -y` | Newest and 100th: deployed. 101st: "Version not found" (code 10210), though it had been live |
| A version key keeps a caller on one version | Yes | `curl -H 'Cloudflare-Workers-Version-Key: <key>'` at 50/50 | 30 requests with one key: all on `b` |

Times start when the `wrangler` command ends.

## The open questions

**Cron triggers during a split.** Each run goes to one version, by the
split: at 50/50, `a` ran 8 and `b` ran 4. So a cron can run old or new
code from one run to the next, which the N and N-1 rule has to cover.
Uploading `b` with another schedule changed nothing: only `a`'s schedule
ran. A new schedule takes `wrangler triggers deploy` or `wrangler deploy`.

**Queue consumers during a split.** Not tried: the deploy token has no
Queues permission and no project uses a Queue. Cloudflare's docs, as far
as search shows them, don't say. Until one is tried, a Worker that
consumes a Queue should use `switch`.

**Static assets during a split.** They belong to their version. At 0%,
`b`'s script was a 404 on a plain request and 200 with the override. At
50/50 a page and its script are split separately:

| 50 pages at 50/50, each then loading its script | Pages on `a` / `b` | Scripts that failed |
| --- | --- | --- |
| No key | 25 / 25 | 31 |
| A key per visitor | 26 / 24 | 0 |

So `switch` as the default for apps and sites (item 8) is right.

**Can migrations run before the upload?** Yes. `wrangler d1 migrations
apply DB --remote` added the column while `a` had all traffic. `a` still
answered 200 with its old shape, and `b`, uploaded after, read the new
column.

**Can Version URLs be turned off for one Worker?** Yes.
`preview_urls = false` and `wrangler triggers deploy` took `b`'s Version
URL from 200 to 404. The Worker's own host still answered, and the
override still reached `b` (10 of 10). So checks can rely on the override
alone, with Version URLs off.

**Can a new Worker start with an upload?** No: "You cannot upload a new
version of a Worker that does not yet exist." Its first deploy is
`wrangler deploy`, as the to-do for the split already says.

## Do apps need a version key, and which one adds no tracking?

No. [Decision 0005](../decisions/0005-safe-to-deliver.md) answered this
from the trial's numbers: every app carries the previous version's files
and stays on `switch` (items 1 and 4), so there is nothing to keep
together and nothing is stored on a device. If a product ever needs a
strict canary, its reserve is a cookie with a bucket number from 0 to 99,
off until the risk reviewer agrees for that product (item 5).

The trial shows the header such a key would use works. It sent the header
itself; a zone rule that sets it wasn't tried, and by Cloudflare's docs
can't be on `workers.dev`.

## Not explained

- **3 of 30 plain requests right after the first upload gave no usable
  answer.** The trial counted them but didn't keep their status, so the
  cause is unknown: the upload, the new `workers.dev` host, or the
  network. No later count had any. The split of the deploy tasks should
  watch plain requests during an upload before it is trusted.
- **12 cron runs in 1,131 seconds**, from a schedule of one a minute.
  Cloudflare says a new schedule can take up to 15 minutes to spread
  ([cron triggers](https://developers.cloudflare.com/workers/configuration/cron-triggers/)),
  which would explain it, but the trial can't tell.
- **Our own hosts.** The trial used `workers.dev`, not a `jimhillr.com`
  host.
