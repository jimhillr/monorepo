---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 70
added: 2026-12-14
---

Start the odds computation when a game goes final, from Bear Down itself, instead of on GitHub's clock ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 7, seat b). This folds in the old game-day trigger issue (Jim, 2026-12-14: "Ya fold it in").

**The plan is written:** [2026-12-odds-compute-on-final](../docs/plans/2026-12-odds-compute-on-final.md) (trigger, the Container, how it writes D1 with no credential, the retry while nflverse catches up, cost at 5x and 100x) and its [vendor register row 23](../../reliability/docs/vendors.md#23-compute-for-bear-downs-odds). Work it phase by phase, one PR each:

1. **Done (2026-12-21):** `bear_down compute serve` in the CLI (`cli/src/compute/`) and the Container image (`cli/Dockerfile`), tested against a fixture `games.csv` ([Running the CLI](../docs/rooting-json.md#the-odds-container)). No deploy.
2. **Done (2026-12-21):** the `Oddsmaker` Durable Object in the live Worker (`live/src/oddsmaker.rs`, `live/src/glue/oddsmaker.rs`): hand-off from `Scoreboard` on a final, pending set and retry schedule, the container call, the answer checks and the D1 batch through the `DB` binding, behind `ODDS_SEAT = "off"`. Tested natively, including a real `compute serve` answer run through the checks and the batch on SQLite.
3. **Done (2026-12-21):** turned on. The `[[containers]]` entry for `Oddsmaker` in `live/wrangler.toml` (`standard-4`, `max_instances = 1`) and `ODDS_SEAT = "container"`; the image built in Push Main CI/CD's release step with no secrets and pushed to Cloudflare's registry by the deploy (`release:container` and `deploy` in [cloudflare-worker.toml](../../standards/tasks/cloudflare-worker.toml)); Containers Write on the deploy tokens in [infra/docs/secrets.toml](../../infra/docs/secrets.toml), applied by Infra Mint after Jim approves its run; FT-007 and the Container rows in [limits.toml](../../standards/radar/limits.toml) and [free-tiers.md](../../standards/docs/free-tiers.md); [cost.toml](../docs/cost.toml); [vendor register row 23](../../reliability/docs/vendors.md#23-compute-for-bear-downs-odds)'s Container seat `on`. Until the mint has run, a deploy ships the Worker without its Container and with the seat off, and warns; the next deploy of `bear_down/live` (any landing that touches it, or Weekly CD on Sunday morning) adds it.
4. **Left: measure the first Sunday with the Container on.** From the `Oddsmaker`'s counts (`GET /infoz` and its storage) and the D1 rows' times: time from each final to new odds in D1, how long nflverse's `games.csv` took to show it, how many tries found nothing, and Container vCPU and GiB-hours against `container_*` in `cost.toml`. Then tune the retry steps (`live/src/oddsmaker.rs`), update the user guide's timing (its "How fast the odds update after a final" section, [rooting-guide.md](../docs/user/rooting-guide.md#how-fast-the-odds-update-after-a-final)), and delete this file. Checked before turning it on (2026-12-21): the image built and ran locally (15.6 MB, `--read-only`, `/livez` and `/infoz` answer) and `wrangler deploy --dry-run` accepted the deploy's copy of the config. The whole path under `wrangler dev` wasn't run: the agent sandbox reaches the internet only through a proxy that `wrangler dev`'s own image build can't pass, and nothing local makes a game go final. So the first deploy is the first end-to-end run: check the Oddsmaker's counts after the first final.

**Jim approved (2026-12-19)** Workers Paid for this Container ("Yes, use the Container", then "Lets just go container" over a plain Worker).

**If Jim declines,** the fallback: a dev-plane Cloudflare Worker cron (free plan, $0 now, at 5x and at 100x; the free plan allows 5 cron triggers per account, the tightest limit) that, every 10 minutes in the game windows, calls GitHub's `workflow_dispatch` for bear-down-gameday.yml with `actions: write` on this one repository, a token minted per call from secret management (never stored), declared and approved in pane. Ruled out there: the live scores Worker dispatching GitHub on a final (product plane calling a dev-plane service), GitLab pipeline schedules (about 570 CI minutes a month against a 400-minute budget).

When either lands, keep the workflow's own schedule as the fallback, and update the user guide's timing (its "How fast the odds update after a final" section lists the windows).
