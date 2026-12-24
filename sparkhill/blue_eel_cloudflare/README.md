# sparkhill/blue_eel_cloudflare

Deploys the Blue Eel web app (`../blue_eel`) to Cloudflare Pages at
<https://blue-eel.jimhillr.com> (Pages project
`jimhillr-blue-eel`). It holds no application code, only the wrangler
and mise config. The app is static files (its letter patterns are bundled),
so it needs no Pages Functions; it is deployed the way
[decision 0001](../docs/decisions/0001-static-site-on-cloudflare-pages.md)
deploys the website, in its own Pages project (see that decision's
2026-12-20 status note). Its request-time calls go to the API Worker in
[`../blue_eel_manage_worker`](../blue_eel_manage_worker/README.md).

- `mise run release` runs the web app's own `release` task, `dx bundle`,
  which writes the site to `../blue_eel/dist/public`, then `split_check`
  (`src/split.rs`), which fails if splitting the wasm could have lost text
  the app uses, then `site_files`
  (`src/site.rs`) adds `robots.txt`, `sitemap.xml` and `llms.txt` (web
  standard WEB-105, WEB-202, WEB-206) and the route pages below, each with
  its own canonical link and `og:url` (WEB-103, WEB-108).
- `mise run deploy` runs `release`, creates the Pages project within the free
  tier budget (`standards/scripts/free-tiers.sh pages-project`) and uploads
  the site with `wrangler pages deploy`. It needs `CLOUDFLARE_API_TOKEN` and
  `CLOUDFLARE_ACCOUNT_ID`, the repo's existing Cloudflare secrets.
- After each deploy, the deploy job runs the web app's `@smoke` Playwright
  tests against the live site (`SMOKE_DIR = "../blue_eel"` in `mise.toml`,
  `standards/scripts/evals.sh smoke`), and the `cd` evals in `../evals.toml` read
  their report.
- `mise run ci` checks this config (`tests/config.rs`): the Pages name, the
  output directory, free-plan settings only and a page copy for every
  route.

Why it's named: it is `blue_eel` plus `_cloudflare`, the project that
deploys Blue Eel to Cloudflare, so it isn't confused with `../cloudflare`,
which deploys the Spark Hill website.

The Pages name is `jimhillr-blue-eel`, the app's own name (Jim,
2026-12-06), rather than `jimhillr-sparkhill`, because that one already
serves the sparkhill website (`../cloudflare`). The old Pages project it
replaced is retired in `standards/resources.toml`. `release` also writes the page to
`letter.html`, `word.html`, `capital.html` and `congratulations.html`, so
each of the app's routes loads directly with 200, and to `404.html`, so
any other address answers a real 404 (web standard WEB-106) and the app
shows its wrong-page screen. Without a `404.html` Pages would serve
`index.html` with 200 for every path. `tests/config.rs` checks the copies
match the routes in `../blue_eel/src/main.rs`; add a new route to both.

Caching follows WEB-305: `_headers` makes every page, `version.json` and
the manifest revalidate, and gives the fonts and icons, whose names stay
the same across builds, a day. `release` then adds a year-long,
`immutable` rule for each wasm and JavaScript file dx named with its
content hash, one rule per file, because Pages joins the values of every
rule that matches a path, so a `/assets/*` rule would also catch the fonts.
A new route needs its own revalidate rule too; `tests/config.rs` checks it.

CI deploys on every push to `main` that touches this project or the web app
(`# affected-by: ../blue_eel` in `mise.toml`), and Weekly CD rebuilds it every
week, like the other `cloudflare` projects.
