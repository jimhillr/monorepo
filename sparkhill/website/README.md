# sparkhill_website

The Sparkhill website, built with Perseus and Rust as a static export and
deployed to Cloudflare Pages by [`../cloudflare`](../cloudflare) at
<https://sparkhill.jimhillr.com>. It has no server: the Perseus engine
only runs at build time
([decision 0001](../docs/decisions/0001-static-site-on-cloudflare-pages.md)).

Why it's named: it is Spark Hill's website, the public page for Spark
Hill's reading tutoring, so the crate is `sparkhill_website`.

- `mise run dev` exports the site and serves the static files, rebuilding on
  changes (`perseus export -s -w`).
- `mise run release` writes the release export to `dist/exported`, which
  `../cloudflare` uploads. It also writes the 404 error view to
  `dist/exported/404.html`: without one, Cloudflare Pages answers every
  unknown URL with the home page and status 200.
- `mise run ci` checks formatting, lints, the build and the tests.
- `mise run e2e` makes the release export and runs the Playwright smoke
  tests in `e2e/` on it at desktop and phone widths. `e2e/serve.mjs` serves
  `dist/exported` the way Cloudflare Pages does, so the tests load the same
  files the deploy uploads. `ci` and `test` run it too.
- After each deploy, the tests tagged `@smoke` (home page, Contact Us,
  wrong address) run again in desktop Chromium against
  <https://sparkhill.jimhillr.com> (`SMOKE_DIR` in
  `../cloudflare/mise.toml`, "After deploy" in
  [standards/docs/evals.md](../../standards/docs/evals.md)), keeping each
  failing test's video, screenshot and trace. By hand:
  `BASE_URL=https://sparkhill.jimhillr.com npx playwright test --grep @smoke --project desktop`.

Files in `static/` are served at `/.perseus/static/`, so stylesheets and
templates link them there (a root path such as `/fonts/x.ttf` 404s). The
Niramit font in `static/fonts/` is under the SIL Open Font License
(`Niramit-OFL.txt`).

Perseus 0.4.2 doesn't really hydrate the export: its client builds the page
before it enters its hydration context, so it renders new nodes and
replaces every exported one about 50 ms after load. Anything that holds an
exported node (the browser's own scroll to a URL's `#section`, a script)
loses it then. `scroll_to_url_section` in `src/templates/index.rs` redoes
that scroll, and the e2e test "a section link still lands on its section
when the app replaces the page" checks it. The flake it fixed shows only in
Chromium's headless shell, the browser CI runs, not in full Chromium.

The same redraw swaps the page's own head (the `head` function) each time
the address changes, so the icon, the font preload and the stylesheets
live in the HTML shell instead (`shell` in `src/templates/index.rs`, set
with `.index_view` in `src/main.rs`), which Perseus never swaps. In the
page's head they were removed and fetched again on every section link
click: the page went unstyled for a moment, came out shorter, and the
scroll stopped short of the section. Images carry their `width` and
`height` so the page keeps its layout while they load. The e2e tests check
that a section ends at the top of the window, not just on screen, and "a
section link keeps the stylesheets it has".

The home page's one address is `/en-US/`. `_redirects` has Cloudflare
Pages answer `/` with a `301` there (WEB-103), because the page Perseus
exports for `/` is empty until its script runs. `e2e/serve.mjs` follows
the same file, so the tests see the redirect too.

Search engines and agents get what
[web.md](../../standards/docs/web.md) asks of a public site, all from
`src/site.rs`: the page's canonical link (WEB-103) and its `WebSite` and
`Organization` JSON-LD (WEB-205) in its head, and `robots.txt` (the AI
crawler stance, WEB-105 and WEB-206), `sitemap.xml` (WEB-105) and
`llms.txt` (WEB-202) at the export's root. A Perseus plugin writes the three
files into `dist/exported` once `perseus export` succeeds, so they are made
at build time, never by hand; the sitemap's `lastmod` is the build date
that `build.rs` sets.
