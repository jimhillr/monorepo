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
3. **Done (2026-12-21):** turned on. The `[[containers]]` entry for `Oddsmaker` in `live/wrangler.toml` (`standard-4`, one instance; on Durable Object scheduling since 2026-12-22, so both are in the start call and the resource record) and `ODDS_SEAT = "container"`; the image built in Push Main CI/CD's release step with no secrets and pushed to Cloudflare's registry by the deploy (`release:container` and `deploy` in [cloudflare-worker.toml](../../standards/tasks/cloudflare-worker.toml)); Containers Write on the deploy tokens in [infra/docs/secrets.toml](../../infra/docs/secrets.toml), applied by Infra Mint after Jim approves its run; FT-007 and the Container rows in [limits.toml](../../standards/radar/limits.toml) and [free-tiers.md](../../standards/docs/free-tiers.md); [cost.toml](../docs/cost.toml); [vendor register row 23](../../reliability/docs/vendors.md#23-compute-for-bear-downs-odds)'s Container seat `on`. Until the mint has run, a deploy ships the Worker without its Container and with the seat off, and warns; the next deploy of `bear_down/live` (any landing that touches it, or Weekly CD on Sunday morning) adds it.
4. **Left: measure the finals with the Container on,** from Thursday 2026-12-24 (Texans at Eagles, final near 04:30 UTC on Friday) through Sunday 2026-12-27. Read `odds_tally` in `GET /infoz` on the API host: `waits` is the time from each final to its odds in D1 and whether the Container or the game-day workflow wrote them, `unchanged` the tries that found nothing, and `container_seconds` times 4 vCPU and 12 GiB is the usage to hold against `container_*` in `cost.toml`. Then tune the retry steps (`live/src/oddsmaker.rs`), update the user guide's timing (its "How fast the odds update after a final" section, [rooting-guide.md](../docs/user/rooting-guide.md#how-fast-the-odds-update-after-a-final)), and delete this file. Checked before turning it on (2026-12-21): the image built and ran locally (15.6 MB, `--read-only`, `/livez` and `/infoz` answer) and `wrangler deploy --dry-run` accepted the deploy's copy of the config. The whole path under `wrangler dev` wasn't run: the agent sandbox reaches the internet only through a proxy that `wrangler dev`'s own image build can't pass, and nothing local makes a game go final. So the first deploy is the first end-to-end run: check the Oddsmaker's counts after the first final.

**Jim approved (2026-12-19)** Workers Paid for this Container ("Yes, use the Container", then "Lets just go container" over a plain Worker).

The game-day workflow keeps its own schedule as the fallback only until the Container has carried a full Sunday; then [retire-gameday-workflow](retire-gameday-workflow.md) deletes it.
