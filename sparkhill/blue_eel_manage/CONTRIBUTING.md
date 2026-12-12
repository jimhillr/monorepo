# Contributing to sparkhill/blue_eel_manage

## Getting Started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd sparkhill/blue_eel_manage
mise install
```

This installs Rust with the wasm32 target and the Dioxus CLI (`dx`).

### Build and test

```bash
mise run ci      # fmt, clippy, build, cargo test
mise run dev     # dx serve on http://localhost:8080
```

The pages are checked without a browser: `src/views.rs` renders them with
`dioxus-ssr`. Keep logic out of the components (in `access.rs`,
`glyph.rs` and `letters.rs`) so `cargo test` covers it.

### Rules for this app

- Who may use the app is decided by the server
  (`../blue_eel_manage_worker`), never by the page. Never show a letter
  before `/api/me` has said `tune`.
- Draw letters only through `sparkhill_tracing`, never from copied path
  data, so the app can't disagree with Blue Eel. Name the lettering
  version wherever letters show.
- Use design-system tokens in `assets/manage.css`. The letters keep the
  contact sheets' ink and paper, each line marked `ds-allow-raw-colour`.
- Keep `public/_headers` and the `<meta>` CSP in `src/main.rs` in step; a
  test checks it. No inline scripts or styles.
- Never link to GitHub or any forge from a page.
- After `mise run render` in `design_system` changes
  `../blue_eel/design/theme.css`, copy it to `design/theme.css`.
