# pane_web

Pane's web app: one place to review the monorepo (see the
[review dashboard plan](../docs/plans/2026-11-review-dashboard.md)). It loads
`/data/snapshot.json`, which the release builds with
[`pane_snapshot`](../snapshot), and shows it with a left nav that folds into
one column under 720 px.

The left nav is grouped by domain (Work, Review, Health, Cost,
Infrastructure, Design, Projects), and a filter bar above every page
(`src/scope.rs`) chooses planes and one or many projects
([pane decision 0007](../docs/decisions/0007-projects-first.md)). The rule
is `pane_model::scope`: `WithSnapshot` hands each page the snapshot already
narrowed to the projects shown, so a page's lists, counts and sums need no
filter code of their own. A page about one thing by its address (a
project, a document, a deck) uses `WithWholeSnapshot`, so a filter never
hides it. Pull requests aren't in the snapshot's lists, so Approve,
Acknowledge and Today's count of auto-approved ones ask `use_shown`
(`src/shown.rs`) which to show: the merged ones' folders are in the
snapshot (`landed`), and the rest come from
`GET /api/github/folders/<n>,<n>`, asked only once something is chosen. A
list whose data has no project yet shows everything and says so with
`NotNarrowed`. The choice is kept in `localStorage` as
`pane.scope.v1`; nothing chosen is everything.

The choice is also in the address (`?plane=product&project=bear_down`, each
field as often as needed; `pane_model::scope_address`), so a link opens pane
narrowed. An address with the fields wins over the stored choice and isn't
stored; from then on the address follows the bar. `src/address.rs` puts it
in every address the router goes to. Link to a page of pane with its `Link`,
not the router's, so a copied link has it too.

| Route | Page |
| --- | --- |
| `/` | Today: counts, human issues waiting on Jim oldest first, **Projects** (`src/rollup.rs`: a row per project shown with its plane, status, the worst of its snapshot signals and its own health checks and why, and open TODOs and FIXes, worst first), and what is new since the last visit (human issues, deliverables, TODOs and FIXes; see below) |
| `/approve` | Approve: green PRs waiting on Jim's review, clear ones first, each with its summary, attention badges and an "Approve on GitHub" link to its review form, then red-labelled PRs and stacks. It asks pane's Worker, which reads GitHub with a read-only token; when that fails it shows the last list that loaded (`pane.pulls.v1`) and its age. The rules are `pane_model::queue` ([decision 0014](../../standards/docs/decisions/0014-faster-pr-approvals.md)) |
| `/acknowledge` | Acknowledge: opens on the second pass, the merged PRs no person approved (from the gate's `Approved-by:` trailers on `main`), each with its approver and the rule its review names (`pane_model::approvals`, rules cached in the same store); a switch shows every PR merged since the first visit, newest first, with its summary and attention badges, until Jim acknowledges it (one or all, kept in `localStorage` as `pane.acks.v1`); "Flag for follow-up" opens GitHub's editor with a `fix` issue file for it. Rules in `pane_model::acks` ([decision 0014](../../standards/docs/decisions/0014-faster-pr-approvals.md)) |
| `/projects` | Every project, priority first, with type, status, README summary and open items |
| `/projects/<path>` | One project, such as `/projects/pane`: status, type, README summary, live URL, sub-projects, latest plan, decision and retro, its latest review and its scorecard counts, its deliverables, its open TODOs and FIXes (sub-projects included), and its Money: this month's revenue, direct cost, shared cost and net, its services and plans, and its own cost and revenue lines from `docs/cost.toml` |
| `/money` | Money (`src/money.rs`): this month's revenue, direct cost, shared-cost share and net for each project with any, a totals row, the total net for the last 12 months as a bar chart (and as a table), and each vendor's monthly radar budget against projects' spend. Every number links to its line in `docs/cost.toml` or to `standards/radar/radar.json` on GitHub. Below, **Free tiers** and **Vendor billing** (`src/job_reports.rs`) show the job engine's daily reports from `GET /api/v1/jobs/<job>`, with when each was read and a **Run now** button (`src/run_now.rs`) |
| `/system` | System (`src/system.rs`): the map of every plane, project and part the repo deploys, drawn as SVG and as a list from `/data/system-map.json`, which loads only here. The query holds the view: `at` (the level, such as `dev/pane`, or `all` for the planes; without it the filter bar's choice picks the level, `pane_model::system_map::scoped`), `vendor` and `open` (a part or arrow). **Flag this** (`src/system/flag.rs`) turns a note about a part or an arrow into a finished issue file to copy ([pane decision 0005](../docs/decisions/0005-system-map.md)) |
| `/work` | Every `TODO` and `FIX` from issue files and code comments, FIXes first, filterable by project, kind, where it sits (priority, backlog, polish, other, code comments) and tag, each linking to its line on GitHub |
| `/human-issues` | Each open human task (a file in `issues/human/`), oldest first, with its project, its age, what it unblocks and a link to the file on GitHub, then the settings made by hand that are due another look (`src/settings.rs`, which Today counts in one line; [standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md) point 7) |
| `/deliverables` | Live sites (`DEPLOY_URL`), game downloads (`RELEASE_TAG`), review decks, and plans, decisions and retros |
| `/plans` | Plans and decisions: every decision, plan and retro of the projects shown, the Design domain's documents |
| `/docs/<path>` | One plan, decision or retro rendered from its Markdown (`src/markdown.rs`), with a link to the file on GitHub |
| `/reviews` | The review rotation from `docs/reviews/README.md`, newest first: date, project, the deck's slides and PDF, its scorecard's ratings counted (such as 2 Good · 4 Fair · 1 Poor), and its pull request |
| `/review/<folder>` | One review deck, such as `/review/2026-11-25-cookbook`: its slides in the page (arrow keys, `f` or the Full screen button), its PDF, its pull request for comments, `deck.md` on GitHub, and its scorecard as a table (area, rating, why) |
| `/health` | Health checks: every repo health check by domain with its project, its traffic light, why it has it and a link to the run, from `GET /api/v1/checks` ([pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md)), with **Run now** for a check on our own runner and **Run on GitHub** for one still there ([pane decision 0006](../docs/decisions/0006-start-checks-from-pane.md)) |
| `/add` | Placeholder naming the phase that fills it in |

It uses the [design system](../../design_system/README.md)'s professional
theme: `design_system_dioxus::Stylesheets` loads the tokens, and
`assets/main.css` uses only `--ds-` tokens, so accessible mode (which follows
the device) makes its text bigger. The `SchemeToggle` beside the brand
switches light and dark; pane offers no other theme, and puts back a theme
or accessible mode saved by the old Appearance picker.

The page ends with the standard `SiteFooter`: About, Privacy, Help (into
the [user guide](../docs/user/README.md)) and Source, with the snapshot's
commit and how long ago it was taken above them. Pure
helpers for the pages (dates, ages, sorting, counts, filters, GitHub links)
are in `src/view.rs` with unit tests.

"New since your last visit" is in `src/visits.rs`. Items have no ids or
dates, so pane keeps a short hash of each one it showed (kind, project and
text, or a document's path) with the snapshot's commit, in `localStorage`
under `pane.visits.v1`. It keeps two visits: reloads of the same snapshot
keep comparing with the visit before, and a newer snapshot moves the last
visit into its place. Without `localStorage` the page still works and says
nothing is marked new. A changed line of text counts as new.

Each Project page has a Requirements section (`src/requirements.rs`): the
Requirements light (red until one requirement is met, then the worst
`must` verdict, with coverage, from
`pane_model::signals::requirements`), then every requirement of its
top-level project with its verdict and reasons, and each eval's latest
result with its evidence link and its last ten runs as dots, newest first.
The data comes from the `evals-results` branch, which the `eval-results`
task copies into `target/evals-results/` for the snapshot; without it the
section says the snapshot was built without eval results. The page also
reads `/api/v1/jobs/requirements`, which our job runner makes from the
branch every 6 hours ([operate/job_runner](../../operate/job_runner/README.md)),
and shows it instead when it is newer, so new verdicts need no rebuild.

Documents are rendered with `pulldown-cmark`. Raw HTML in a document is
shown as text, `javascript:`, `vbscript:` and `data:` links are dropped, and
relative links point at the file on GitHub at the snapshot's commit. Every
GitHub link uses that commit, so line numbers match what pane shows.

To try it locally with real data, run `mise run release` (it builds the
snapshot into `public/data/` first), or run `pane_snapshot` once and then
`dx serve`:

```bash
cargo run -p pane_snapshot -- --out public/data/snapshot.json
dx serve --platform web --package pane_web
```

"Pane" evokes a window pane — a transparent surface through which you view the world — making it an apt metaphor for a web interface that presents information clearly and directly to the user.

## Tests

`cargo test` runs the unit tests in `src/view.rs` and `src/visits.rs`. The Playwright tests in
`tests/` check the app in Chromium: the home page loads the snapshot, the
main nav opens every page, a project page opens and shows its sections (the Requirements section with
a fixed set of verdicts and runs in `tests/requirements.spec.ts`),
Today shows what is new against a stored older visit (and works without
`localStorage`), the Reviews page opens a deck as slides with its PDF, pull
request and full screen (locally the slides are stubbed, since `dev` doesn't
build the decks), and no page logs a console error. They start the app with `mise run dev`, which builds the snapshot
first, and run in CI as part of `mise run ci`.

```bash
npm ci
npm test            # every test, in Chromium
npm run smoke       # only the @smoke tests, recording video, screenshots and traces
BASE_URL=https://jimhillr-pane.jim-hill-r.workers.dev npm run smoke   # against the live site instead
```

## Prerequisites

Before running this project, you need to have:
- Rust toolchain installed (visit [rustup.rs](https://rustup.rs))
- Dioxus CLI (`dx`) installed

### Installing Dioxus CLI

Install the Dioxus CLI tool:

```bash
cargo install dioxus-cli
```

## Running in Development Mode

To run the application locally in development mode with hot-reload:

```bash
dx serve
```

This will:
- Start a local development server (typically at `http://localhost:8080`)
- Enable hot-reload, so changes to your code will automatically refresh the browser
- Provide detailed error messages and debugging information

### Development Server Options

You can customize the development server behavior:

```bash
# Serve on a specific port
dx serve --port 3000

# Open the browser automatically
dx serve --open

# Enable verbose logging
dx serve --verbose
```

## Building

To build the project for production:

```bash
mise run release
```

This first runs [`pane_snapshot`](../snapshot) to write
`public/data/snapshot.json` (a snapshot of the whole repo at the current
commit, with the time it was taken), then `dx bundle`, which copies it into
the bundle as `/data/snapshot.json`. Next, `mise run reviews` builds every
review deck in [`docs/reviews/`](../../docs/reviews) to HTML and PDF with
[`review-decks.sh`](../../standards/scripts/review-decks.sh), into
`public/reviews/<folder>/` (`deck.html`, `deck.pdf` and the deck's images),
so the site serves them under `/reviews/<folder>/`. That step needs Node and a
Chrome or Chromium (set `CHROME_PATH` if Marp can't find one); `dev` skips it.
It ends with [`check_decks`](../snapshot/src/decks.rs), which fails when a
deck has a script `public/_headers` doesn't allow: decks run only Marp's own
two scripts, listed by hash. After a Marp update, put the hash it prints in
`public/_headers`.
`public/` is gitignored, so neither the snapshot nor the decks are ever
committed. The deck page embeds `/reviews/<folder>/deck.html` (Marp's own
slideshow) in an iframe; its route is `/review/<folder>`, not
`/reviews/<folder>`, so it never shadows the built files. The output will be in the `dist/` directory and ready for
deployment.

**Note:** The `Dioxus.toml` configuration disables wasm-opt (by setting level to 0) to avoid SIGABRT errors during release builds. This is a known issue where wasm-opt can crash on certain builds.

To build the project using cargo directly:

```bash
cargo build
```

To check the project without building:

```bash
cargo check
```

## Project Structure

```
pane/
├── src/
│   ├── main.rs      # App, routes and pages
│   ├── scope.rs     # The filter bar: planes and projects
│   ├── address.rs   # The filter in the address and in every link
│   ├── shown.rs     # Which pull requests the filter shows
│   ├── rollup.rs    # Today's row per project
│   ├── view.rs      # Pure helpers for the pages, with unit tests
│   └── markdown.rs  # Renders plans, decisions and retros
├── tests/           # Playwright tests (smoke.spec.ts)
├── Cargo.toml       # Rust dependencies and project metadata
├── Dioxus.toml      # Dioxus build configuration
├── mise.toml        # Tools and standard tasks (mise run ci, dev, ...)
└── README.md        # This file
```

## Dependencies

This project uses Dioxus 0.7 for building web applications with Rust, and
`pulldown-cmark` (HTML only, no default features) to render documents.

## Status

Phases 0 and 1 of the plan: the shell, the Today, Projects and Project, Work, Human issues and Deliverables pages, and smoke tests. Pane redeploys on every push to `main` (`# deploy-on-every-push` in `../cloudflare/mise.toml`). Pane is becoming one place to review the whole
monorepo; see the plan in
[../docs/plans/2026-11-review-dashboard.md](../docs/plans/2026-11-review-dashboard.md)
and the phased issues in [../issues/](../issues/).
