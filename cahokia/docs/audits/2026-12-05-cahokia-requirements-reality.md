- Actor: cahokia
- Audit: requirements-reality
- Target: cahokia

# Cahokia: requirements against reality (2026-12-05)

## Since last look

This actor's only earlier look was the [risk audit of 2026-11-29](2026-11-29-cahokia-risk.md).
Since then the native apps gained sign-in (CAHO-008, CAHO-009, both with
passing ci evals) and the web app gained the jimhillr account button
(#1047). Worse in one way: CAHO-003, a must, has been not-met on the badge
since 2026-12-01, for an eval fault rather than a broken site. None of the
risk audit's issues are closed yet; one of them
([web-sign-out-and-signed-in-state](../../web/issues/web-sign-out-and-signed-in-state.md))
is half done and is rewritten here to what is left.

## Scope

Every requirement in [requirements.md](../requirements.md) and every eval
in [evals.toml](../../evals.toml), checked against the code on `main`
(c1c737f), the tests each eval selects (with the selector rules in
`evals/model/src/evals.rs` and `evals/cli/src/run.rs`), the results on the
`evals-results` branch (`results/cahokia/2026-1{1,2}.jsonl`,
`verdicts.json`) and `evals check`. Also the routes and pages each app
ships, looking for features no requirement covers, and the user guide's
claims.

Verdicts today: CAHO-001, 004 and 005 met; CAHO-003 not-met; CAHO-002,
007, 008 and 009 unknown (no production-stage results); CAHO-006 unknown
(no evals). Coverage 33%, musts 1 of 2.

## Findings

### 1. CAHO-003 has been red since 2026-12-01 for a string the bundle no longer has

`home-page-live` (http, cd) looks for
`dev-jdadpn4pckxevrv5.us.auth0.com/authorize` in the shipped assets. It
passed until 2026-12-01 04:30 and has failed on every deploy since
12:36 that day (commit 065abd44), 17 runs, the last on c1c737f at
07:28 today. The cause is `auth_sdk::auth0::Auth0Urls::from_domain`,
which now builds the authorize URL with `format!("https://{host}/authorize")`,
so the literal is gone from the wasm. Sign-in itself works: the
`sign-in-config` Playwright smoke tests, which follow the real redirect on
the live site, pass in the same runs. A must that is red for days for the
wrong reason hides a real break when one comes.
Issue: [home-page-live-eval-checks-a-string-the-bundle-lost](../../issues/home-page-live-eval-checks-a-string-the-bundle-lost.md) (priority).

### 2. The issuer eval has not run since 2026-11-30

`issuer-trailing-slash` selects `test_auth0_domain_has_trailing_slash`,
which no longer exists; the test is now `test_auth0_urls_built_from_domain`
in `web/src/main.rs`. Because CI runs are partial, `collect` skips an eval
with no matching test instead of recording an error, so the eval's last
result is 2026-11-30 and the only trace is an EVL-003 warning. The same
gap hides eight other evals in bogan and cookbook today.
Issues: [issuer-eval-names-a-renamed-test](../../issues/issuer-eval-names-a-renamed-test.md),
[evals/renamed-test-silently-drops-an-eval](../../../evals/issues/renamed-test-silently-drops-an-eval.md).

### 3. CAHO-006 has tests but no eval

`evals.toml` says "CAHO-006 has no evals yet", but
`shows_the_shared_family_tree_page` in each of `web`, `desktop` and
`mobile` checks that the app's page is the shared `ui::FamilyTreePage`.
One cargo eval turns an unknown into a checked requirement.
Issue: [caho-006-eval-from-the-existing-tests](../../issues/caho-006-eval-from-the-existing-tests.md).

### 4. Four pages promise features that do not exist

The header links Home, About, History and Explore, which describe the
ancient city. Explore lists "Virtual tours of Monks Mound", "Artifact
galleries", "Archaeological findings" and "More features coming soon!";
nothing builds them and no requirement or issue mentions them. Home says
"Discover your ancestors!" but doesn't link the tree, which only the
sidebar reaches. This is Jim's call (drop them, or give them a
requirement).
Issue: [ancient-city-pages-need-a-purpose](../../issues/ancient-city-pages-need-a-purpose.md).

### 5. Coverage is stuck at 33%

Five of nine requirements are "unknown". CAHO-007's browser tests (21
passing) run only in ci, though they only read the page and could run as
`@smoke` against production after each deploy. CAHO-002 (pure layout
logic) and CAHO-008/009 (native apps with no production) can't get a
production result as the standard stands; see Smaller notes.
Issue: [production-evals-for-the-tree](../../issues/production-evals-for-the-tree.md).

### 6. Keyboard use is shipped and documented with no requirement

`ui/src/family_tree.rs` handles arrow keys, `+`/`-`, `0`, Tab and Enter,
and the user guide documents them. CAHO-007's accept line doesn't, and
only Escape and `people_are_buttons_for_keyboard_users` are tested.
Issue: [keyboard-tree-requirement](../../issues/keyboard-tree-requirement.md).

### 7. Web sign-in state shipped without a requirement or test

After #1047 the web navbar shows the name and Sign out, and sign-in
returns the user to the page they left (`return_route`), as the user guide
says. CAHO-003's accept line covers neither, and `account_state` and
`return_route` are `wasm32`-only, so `cargo test` never runs them.
Issue: rewrote [web-sign-out-and-signed-in-state](../../web/issues/web-sign-out-and-signed-in-state.md).

## Smaller notes

- `cahokia/README.md` still carries the Dioxus workspace template
  (`your_project/`, `views/blog.rs`, `navbar.rs`).
  Issue: [readme-drop-the-dioxus-template](../../issues/readme-drop-the-dioxus-template.md).
- Playwright evals without `grep` select `@req:CAHO-00N`, and Playwright
  puts a parent `describe`'s title in its children's names, so the CAHO-007
  tests nested under "Family tree page @req:CAHO-001" also count for
  CAHO-001's `family-tree-page`. Harmless today; worth knowing before
  reading its counts.
- CAHO-001's accept line still says the sample family shows "until a user
  enters their own family", which no feature allows yet; fine as intent.
- CAHO-008 and CAHO-009 don't mention the "Sign-in isn't set up in this
  build yet" state the user guide describes, though it is tested.
- `evals check` lists cahokia only for EVL-003 (finding 2); no EVL-004 or
  EVL-006 findings.

## Already tracked

- CAHO-004's accept line vs the Cloudflare Insights hosts in the CSP:
  [web/issues/csp-eval-checks-exact-allowlist](../../web/issues/csp-eval-checks-exact-allowlist.md).
- No privacy requirements for a family's own data:
  [family-data-privacy-requirements](../../issues/family-data-privacy-requirements.md).
- Threat model out of date after native sign-in:
  [threat-model-refresh-after-native-sign-in](../../issues/threat-model-refresh-after-native-sign-in.md).
- Android sign-in: [mobile/issues/native-sign-in-phase-5b-android-callback](../../mobile/issues/native-sign-in-phase-5b-android-callback.md).
- Making EVL-004 an error, the model for finding 2's evals issue:
  [evals/issues/evl-004-an-error](../../../evals/issues/evl-004-an-error.md).

## Not checked

- The live site itself: `*.pages.dev` is blocked from the audit sandbox,
  so production behaviour comes from the cd results on `evals-results`,
  not a fresh walk.
- The desktop and mobile apps were not built or run; their claims were
  checked against code and their ci results.
- The tests were not rerun; the latest ci results (2026-12-05) were used.
