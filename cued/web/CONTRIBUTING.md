# Contributing to cued/web

## Getting Started

```bash
cd cued/web
mise install
mise run dev    # builds the app and serves it with its Worker at http://127.0.0.1:8787
mise run ci     # fmt, clippy, each page's Rust tests, then the browser tests
```

Each page in [`src/pages/`](src/pages/) is a function of the Worker's answer,
so its tests render it with made-up data (`src/testing.rs`).

[`tests/cued.spec.ts`](tests/cued.spec.ts) runs the app in Chromium, phone
and desktop, against the real Worker with a local database, and checks each
screen with axe. Only the sign-in page is played.
