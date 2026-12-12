# Contributing to auth_sdk/access_ui

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd auth_sdk/access_ui
mise install
mise run ci
```

## Rules

- Word everything for a non-engineer: emails and level names, never
  account IDs, relation names or error codes. Every sentence lives in
  `wire` or beside its component, and a test reads it.
- The server decides; the page only shows what it said. Never let the
  page send anything the server trusts as a fact about a person (an
  email, a name): approving reads the email from the stored request.
- Never link off the app's origin, and never to a forge (AGENTS.md,
  "Applications never link to GitHub").
- Styles use only the design system's tokens and live in
  `assets/access.css`, never inline, so apps keep a strict CSP.
- Never log a `sub` or an email.
