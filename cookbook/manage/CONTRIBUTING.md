# Contributing to cookbook/manage

## Getting Started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd cookbook/manage
mise install
```

This installs Rust with the wasm32 target and the Dioxus CLI (`dx`).

### Build and test

```bash
mise run ci      # fmt, clippy, build, cargo test
mise run dev     # dx serve on http://localhost:8080
```

The pages are checked without a browser: `src/views.rs` renders them with
`dioxus-ssr`. Keep logic out of the components (in `library.rs` and
`access.rs`) so `cargo test` covers it.

### Rules for this app

- This app is folding into Cookbook
  ([one-app-with-authz](../issues/one-app-with-authz.md)). Its library
  (`src/lib.rs`) is what `../web` shows at `/curators`; add new curator
  pages there, not here.
- Who may use the app is decided by the server (`../manage_worker`), never
  by the page. Never show content before `/api/me` has said "curator".
- Use only design-system tokens in `assets/manage.css`, so the earthy
  theme (the brand) carries over.
- Keep `public/_headers` and the `<meta>` CSP in `src/main.rs` in step; a
  test checks it.
- Content is read through `cookbook_core` and `cookbook_data_md`, the same
  as the public site. Never parse recipe files here.
