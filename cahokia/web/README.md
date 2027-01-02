# web

The Cahokia genealogy app in the browser, built with Dioxus and served from
Cloudflare Pages by the [cloudflare](../cloudflare/README.md) crate. It is
named for the platform it targets: each Cahokia platform crate (`web`,
`desktop`, `mobile`) is named after where it runs. Pages every platform
shows come from the shared `ui` crate; this crate adds the web routes, the
sidebar and Auth0 sign-in through `auth_sdk`. See
[CONTRIBUTING.md](CONTRIBUTING.md) to build and test it.

## Pages

| Route | What it shows |
| --- | --- |
| `/` | Home page. |
| `/about` | About Cahokia. |
| `/history` | History of Cahokia. |
| `/explore` | Things to explore. |
| `/family-tree` | `ui::FamilyTreePage`: the sample family from `core::sample`, drawn with `ui::FamilyTreeView`. Linked from the header, the home page and the menu. The desktop and mobile apps route the same path to the same page. |

## Pages before the app

Release writes every page into its own HTML file, so it shows at once, also
without JavaScript, and an unknown address is a real 404. After `dx bundle`,
`web site dist/public` (`src/site.rs`, built for the machine rather than the
browser) draws each route with the same components as the app and adds its
title, description and canonical link. It also links the stylesheets in the
app's order, preloads the main font and the wasm, and writes `theme.js`, which
applies the saved theme before the first paint.

The page sits in `#first-paint` with its buttons turned off. When the app has
drawn the same page, it takes the copy away in one step
(`src/first_paint.rs`). `dx serve` has no copy: the browser tests put one in,
and the `@smoke` tests read the real ones on the live site. Specs import
`test` from `tests/app.ts`, which waits for the app.

A new route needs its file in `pages()` in `src/site.rs`; a test fails without
it. A new stylesheet needs `with_static_head(true)` and a place in `SHEETS`;
the release fails without them.

## Sign-in

Nothing is asked of Auth0 until someone presses **Sign in**, or comes back
from its sign-in page (`src/account.rs`), or has signed in to Cahokia on this
browser before. Then a hidden frame asks whether they still are, from any
jimhillr app ([auth_sdk decision 0011](../../auth_sdk/docs/decisions/0011-open-signed-in.md),
`tests/already-signed-in.spec.ts`). For everyone else nothing is asked, so the button works as soon as the
page does, and a visit never waits for a second host or shows its errors. When
Auth0 doesn't answer, the button turns red and pressing it tries again.
`tests/auth-login.spec.ts` checks this against a pretend Auth0
(`tests/pretend-auth0.ts`), and `tests/auth-config.spec.ts` presses the
button against the real one.

## Release size

`[profile.release]` in `../Cargo.toml` builds the wasm for size. Measured on
2027-01-01 after wasm-opt, in bytes; the budget for both files together is
600 KB compressed (WEB-304):

| Build | Wasm | Wasm, gzip | JavaScript, gzip |
| --- | --- | --- | --- |
| No release profile | 3,203,409 | 873,596 | 16,210 |
| For size | 1,419,926 | 549,240 | 14,907 |

`strip` is `"debuginfo"`, not `true`: without the symbols wasm-bindgen refuses
the file. `tests/release_profile.rs` checks the profile.

## Notes

- Signing in with a real account works only on the live site
  ([CONTRIBUTING.md](CONTRIBUTING.md#build)).
