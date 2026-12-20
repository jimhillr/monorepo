# Contributing to sparkhill_website

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd sparkhill/website
mise install
```

This installs what `mise.toml` names:
- Rust toolchain (rustc, cargo, rustfmt, clippy) with the wasm32 target
- Perseus CLI 0.4.2, wasm-bindgen and wasm-opt, for the static export
- Node 24, for the Playwright smoke tests in `e2e/`

### Build

To build the project:

```bash
cargo build
```

To export the site and serve the static files, rebuilding on changes:

```bash
mise run dev
```

The whole home page is the Perseus template in `src/templates/index.rs`;
`static/` holds only the CSS, images and favicon it links to.

### Test

To run the Rust tests (the template's tests render the page and check its
links, ids and images):

```bash
cargo test
```

To run the Rust tests and then the Playwright smoke tests:

```bash
mise run test
```

`mise run e2e` runs only the smoke tests: it installs the npm packages,
exports the site with `mise run release` (into `dist/exported`, with its
404 page), installs Playwright's Chromium, and loads the export, served
by `e2e/serve.mjs` as Cloudflare Pages serves it, at desktop and phone
widths. It saves a JSON report in `target/evals-reports/`. Outside CI, a
tool it can't install skips the tests with a note; in CI it fails.

To run all CI checks (formatting, linting, build, the Rust tests with
their evals report, and `mise run e2e`):

```bash
mise run ci
```
