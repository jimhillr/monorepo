# 0029. The admin's page is a bundle of its own, and a flag reaches fans at build time

- Status: Proposed; accepted by Jim's approval of the pull request that adds
  it
- Date: 2026-12-28
- Builds on: [standards 0044](../../../standards/docs/decisions/0044-one-app-per-product.md),
  [standards 0051](../../../standards/docs/decisions/0051-no-automatic-sign-in-redirect.md)
  and [auth_sdk 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)

## Context

The people who run Bear Down need a page inside the app. Fans need no account,
and what they load must not grow for it. The fans' pages are static files and
one WebAssembly app.

## Decision

1. **`/admin` is a Dioxus app of its own** (`bear_down/admin`), copied into the
   site as `admin.html` and `admin/assets/`. Splitting one bundle
   (`--wasm-split`) broke Blue Eel's sign-in
   ([#2000](https://github.com/jimhillr/monorepo/pull/2000)).
2. **It has its own Content Security Policy.** Only `/admin` may reach
   `account.jimhillr.com`; Web Analytics and Turnstile are blocked there.
3. **Auth0 sends people back to `/admin` alone**, so no other page handles a
   sign-in.
4. **A fan's page never asks about flags.** A flag that is on for everyone is
   read from `GET /v1/flags` by the deploy, which writes what it means into
   the pages. So turning one on reaches fans with the next deploy, not at
   once. The first flag that may be on for everyone adds that step; today's
   only one, `runway_bar`, may not.
5. **Nobody but the owner can get in yet.** Someone without access is told so,
   and can't ask for it, until Bear Down can
   [delete an account](../../issues/delete-my-account.md).

## Consequences

- Fans' pages stay as they were: a browser test checks that the home page
  calls neither Auth0 nor `/v1/flags`.
- The theme is in two folders, because `asset!` takes only its own crate's
  files; a test keeps them equal.
- A release builds a second WebAssembly bundle, about two minutes.
