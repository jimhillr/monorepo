# sparkhill/blue_eel_cloudflare

Builds the release of the Blue Eel web app (`../blue_eel`): its bundle with
the security headers, route pages and search files it is served with. Blue
Eel's Worker, [`../blue_eel_manage_worker`](../blue_eel_manage_worker/README.md),
serves that bundle as static assets at <https://blue-eel.jimhillr.com>, and
its `release:assets` task runs `release` here. This project deploys nothing
and holds no application code. It used to deploy the bundle to a Cloudflare
Pages project of its own, retired on 2026-12-24
([resources](../../standards/resources.toml)).

- `mise run release` runs the web app's own `release` task, `dx bundle`,
  which writes the site to `../blue_eel/dist/public`, then `split_check`
  (`src/split.rs`), which fails if splitting the wasm could have lost text
  the app uses, then `site_files`
  (`src/site.rs`) adds `robots.txt`, `sitemap.xml` and `llms.txt` (web
  standard WEB-105, WEB-202, WEB-206) and the route pages below, each with
  its own canonical link and `og:url` (WEB-103, WEB-108).
- After each of the Worker's deploys, the deploy job runs the web app's
  `@smoke` Playwright tests against the live site (`SMOKE_DIR` in the
  Worker's `mise.toml`), and the `cd` evals in `../evals.toml` read their
  report.
- `mise run ci` checks this config (`tests/config.rs`): the bundle the
  Worker serves, the headers and a page copy for every route.

Why it's named: it is `blue_eel` plus `_cloudflare`, what Blue Eel needs to
be served from Cloudflare, so it isn't confused with `../cloudflare`, which
deploys the Spark Hill website.

`release` also writes the page to
`letter.html`, `word.html`, `capital.html` and `congratulations.html`, so
each of the app's routes loads directly with 200, and to `404.html`, so
any other address answers a real 404 (web standard WEB-106) and the app
shows its wrong-page screen. `tests/config.rs` checks the copies
match the routes in `../blue_eel/src/main.rs`; add a new route to both.

Caching follows WEB-305: `_headers` makes every page, `version.json` and
the manifest revalidate, and gives the fonts and icons, whose names stay
the same across builds, a day. `release` then adds a year-long,
`immutable` rule for each wasm and JavaScript file dx named with its
content hash, one rule per file, because Cloudflare joins the values of every
rule that matches a path, so a `/assets/*` rule would also catch the fonts.
A new route needs its own revalidate rule too; `tests/config.rs` checks it.

CI checks this project when it or the web app changes
(`# affected-by: ../blue_eel` in `mise.toml`), and the Worker, which names
both on its own `affected-by` lines, deploys on the same pushes to `main`.
