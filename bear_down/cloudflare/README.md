# bear_down/cloudflare

Deploys the bear_down site to Cloudflare Pages at
<https://bear-down.jimhillr.com>.

- `mise run release` bundles the web app into `../web/dist/public`, with the admin's page
  ([`../admin`](../admin/README.md)) beside it at `/admin`, and
  builds the CLI (`bear_down_cli`). With `RELEASE_REUSED=1` it starts from a
  bundle already there. It needs no secrets.
- `mise run deploy:data` runs that CLI binary (never cargo) to write the
  season simulation into the bundle (the CLI downloads nflverse `games.csv`):
  `rooting.json`, every team's guide, every past week (kept, with
  `--archive-keep`, when release reused the bundle), the prerendered
  `index.html`, the record and the odds in D1. Without
  `CLOUDFLARE_API_TOKEN` it skips D1 and says so.
- `mise run deploy` runs `deploy:data`, creates the Pages project within the
  free tier budget (`standards/scripts/free-tiers.sh pages-project`) and
  uploads the site with `wrangler pages deploy`. It needs
  `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`, and compiles nothing:
  CI runs `release` first in a step with no secrets (SEC-008 in
  [security.md](../../standards/docs/security.md#checks)).


CI deploys on every push to `main` that touches bear_down, and Weekly CD
rebuilds it every week so the odds stay fresh: each deploy runs `release` and
`deploy:data`, so it downloads the latest results, reruns the
simulation and recomputes the banner. See
[decision 0009](../docs/decisions/0009-cloudflare-pages-nightly-cd.md).

On NFL game days,
[bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml)
redeploys it once a game the live guide lists has gone final. Each deploy
from `main` that passes its `cd` evals saves `../web/dist` in the Actions
cache (`RELEASE_CACHE` in [mise.toml](mise.toml)); a game-day run restores
the latest one when no commit since it affects bear_down, skips CI, the
app bundle and the CLI's compile (release keeps the binary in `../web/dist/cli`),
and simulates only the guides and any past week a final just
completed: about 20 seconds of data on 4 cores, 40 when a week completes,
instead of 6 minutes. It is still a deploy of the same `main` commit.

## Smoke tests after deploy

After CI deploys, it runs the `@smoke` Playwright tests of
[bear_down/web](../web/README.md) (`SMOKE_DIR` in [mise.toml](mise.toml)) in
desktop Chromium against `DEPLOY_URL`, and the `cd` evals in
[evals.toml](../evals.toml) read their results
([After deploy](../../standards/docs/evals.md#after-deploy)). Run them by hand
from this directory with `mise run smoke`, or from `bear_down/web`:

```bash
BASE_URL=https://bear-down.jimhillr.com npx playwright test --grep @smoke --project chromium
```
