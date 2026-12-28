# Contributing to bear_down/admin

## Getting Started

Set up the tools as in [`../web/CONTRIBUTING.md`](../web/CONTRIBUTING.md), from
this folder, then:

```bash
mise run dev   # http://localhost:8081/admin, with hot reload
mise run test  # Rust tests, then the Playwright tests
mise run ci    # everything CI checks
```

Signing in works only on the live site: Auth0 sends people back to
`https://bear-down.jimhillr.com/admin` and nowhere else. The Playwright tests
sign in with a pretend one.

Test every UI change. What the page shows is a Rust test in
`src/views/tests.rs`; what needs a browser (the sign-in, the content security
policy, axe) is in `tests/`.
