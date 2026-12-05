# Libraries actor: pattern drift in how apps get their theme

- Actor: libraries
- Audit: pattern-drift
- Target: design_system
- Concern: every way a project gets its colours, type, spacing and theme
  switching today (the design system's crates, copied CSS, inline styles,
  its own maths), and which should be the pattern.
- Date: 2026-11-29

## Since last look

First run of this actor; no earlier libraries report exists. The
quality actor covered error types across the repo today
(`standards/docs/audits/`, quality pattern-drift), including
`design_system/issues/typed-errors.md`, so error handling is left out here.

## Scope

- `design_system/`: README, plan
  (`standards/docs/plans/2026-11-design-system.md`), `dioxus/src/lib.rs`,
  `palette/src/lib.rs`, `js/theme.js`, `css/elements.css`,
  `tokens/modes.toml`, `dist/tokens.css`, `mise.toml`, `Cargo.toml`s and
  issues.
- The check: `standards/scripts/design-check.sh` (DS-001, DS-002), run
  against the tree (passes).
- Every consumer: pane/web, bear_down/web and `design/`, cookbook/web,
  cahokia (web, desktop, mobile, ui), controlled_chaos; and the projects not
  yet on it: sparkhill/webapp, sparkhill/website, blueeel, profiles/jimhillr
  (on hold, read only), design_system/preview.
- Each web app's CSS, `index.html`, `_headers` CSP and Playwright tests.

## The patterns today

| How a project gets its look | Who | Verdict |
| --- | --- | --- |
| `design_system_dioxus` `Stylesheets` with linked files (`Delivery::Files`), `data-theme` on `<html>` in `index.html`, app CSS on `--ds-` tokens | cookbook/web, cahokia/web | **The pattern.** Strict `style-src 'self'`, right default from first paint, colours and type both follow the theme and accessible mode. |
| Same crate, but app CSS uses tokens for colour only | pane/web, bear_down/web | Drift: accessible mode's bigger text doesn't reach them. |
| Same crate, but theme and app CSS inlined (`app_css`, `style { }`) | bear_down/web | Drift: keeps `style-src 'unsafe-inline'`. |
| `design_system_palette` constants | controlled_chaos | The pattern for games, but it copies the contrast maths the palette lacks. |
| Inline `style:` strings with hex colours, Dioxus 0.6 | sparkhill/webapp, blueeel | Not adopted; the crate needs 0.7. |
| Copied `reset.css` plus own theme (Tailwind build in sparkhill) | sparkhill/website, profiles/jimhillr | Not adopted; tracked as phase 5. |
| Copies dist files at build time | design_system/preview | Fine: same project. |

The why, in athenaeum's terms: a deep module hides its details behind a
small interface (Ousterhout, `athenaeum/resources/code_quality/`). The
crate is deep for colour (one component, no files to copy), but an app
that hard-codes type sizes or inlines CSS leaks those details back out, and
each app that copies the test loop or the contrast maths adds a shallow
copy (QUAL-211, third copy).

## Findings

1. **The raw-colour check can't see inline styles.** DS-001 reads `.css`
   files only and DS-002 only Bevy constructors. sparkhill/webapp keeps its
   colours in Rust `style:` strings (`practice.rs:212`,
   `settings_panel.rs:7`, `:59`, `:117`), so adopting it as phase 5 plans
   would pass the check unchanged. Issue:
   [raw-colour-check-reads-rust-and-html](../../issues/raw-colour-check-reads-rust-and-html.md).
2. **design_system's CI never compiles the browser path.** The `web`
   module, wasm `use_theme` and the `Files` default are behind
   `cfg(target_arch = "wasm32")`; `ci` runs host-only `clippy`, `build`
   and `test`, and the rust tool has no wasm target. Issue:
   [ci-builds-the-browser-path](../../issues/ci-builds-the-browser-path.md).
3. **Accessible mode's bigger text misses pane and bear_down.** Accessible
   mode raises the `--ds-text-*` tokens (base 1rem to 1.125rem,
   `tokens/modes.toml`), not the root size. pane's `main.css` and
   bear_down's `style.css` each have 15 raw `rem` font sizes and no
   `--ds-text` use (cookbook uses `--ds-text` on 21 lines; cahokia has no raw sizes). Issues:
   [check-raw-type-sizes](../../issues/check-raw-type-sizes.md),
   [pane type-sizes-from-tokens](../../../pane/issues/type-sizes-from-tokens.md),
   [bear_down type-sizes-from-tokens](../../../bear_down/issues/type-sizes-from-tokens.md).
4. **bear_down still inlines its CSS.** `app_css: Some(THEME_CSS.into())`
   and `style { {STYLE} }` in `web/src/main.rs:93-94`, so its CSP keeps
   `style-src 'unsafe-inline'`; it also has no `index.html` with
   `data-theme`. cookbook and cahokia run `style-src 'self'`. Issue:
   [link-styles-as-files](../../../bear_down/issues/link-styles-as-files.md).
5. **The 20-combination axe test is copied, and missing in two apps.**
   cookbook and cahokia each have an 87-line `design-system.spec.ts` that
   already differ in structure; pane and bear_down have none, and no test
   covers a custom theme. Issue:
   [shared-theme-matrix-test](../../issues/shared-theme-matrix-test.md).
6. **controlled_chaos copies the contrast maths.** `contrast`,
   `luminance` and `readable_on` in `src/theme.rs:136-160` repeat
   `design_system_model::color::contrast_ratio`, because the palette has no
   maths; it also indexes `text_px[2]` by hand. Issue:
   [palette-contrast-helpers](../../issues/palette-contrast-helpers.md).
7. **A custom theme's name is written twice.** `design/theme.toml` and
   `bears()` in `bear_down/web/src/main.rs:26`; and `design_system/mise.toml`
   lists `../bear_down/design` by hand, so a second app theme wouldn't
   rerun design_system's CI. Issue:
   [generate-app-theme-name](../../issues/generate-app-theme-name.md).
8. **Blue Eel can't use the crate.** sparkhill/webapp is on Dioxus 0.6;
   `design_system_dioxus` needs 0.7.2. The phase 5 issue says "link
   `dist/` CSS", which won't change inline styles. No upgrade issue exists.
   Issue:
   [webapp-dioxus-0-7-for-design-system](../../../sparkhill/issues/webapp-dioxus-0-7-for-design-system.md).

## Smaller notes

- `attributes_match_theme_js` in `dioxus/src/lib.rs` tests the Rust copy
  of `js/theme.js` only; nothing runs the JS against the same cases. One
  difference already: a `data-ds-themes` value with a leading space makes
  the JS accept any theme, while Rust trims it. The shared matrix test
  (finding 5) could load a saved choice through both.
- Most of the crate's public items (`TOKENS_CSS`, `BASE_CSS`, `THEME_JS`,
  `font_faces`, `head_script`, `use_theme`, `set_theme`, `Choice`) have no
  user outside the crate (QUAL-105). `head_script` is what the README says
  to inline for no flash, but no app does; they set `data-theme` in
  `index.html` instead. Either trim the surface or document why each stays.
- pane's CSP also allows `style-src 'unsafe-inline'` though it links its
  CSS; worth checking whether anything still needs it (pane is dev plane).
- `AGENTS.md` says `dioxus` in cahokia is "deliberately pinned to an older
  version", but cahokia is on 0.7.2 like pane, cookbook and bear_down. The
  pin note is stale or needs saying what it pins.
- blueeel (separate from Blue Eel's live app in `sparkhill/webapp`) is a
  single `main.rs` with inline hex colours on Dioxus 0.6; phase 5 lists it,
  but it may be a candidate to retire rather than adopt.
- The plan says each app with a custom theme runs the contrast check in
  its own CI; bear_down doesn't. design_system's CI covers it through the
  `affected-by` line, so nothing is unchecked today.

## Already tracked

- Phase 5 adoption for blueeel, sparkhill and profiles:
  [issues/design-system-phase-5-link-dist.md](../../../issues/design-system-phase-5-link-dist.md).
- No user guide: [write-user-guide](../../issues/write-user-guide.md).
- Preview doesn't show custom themes:
  [fix-preview-custom-themes](../../issues/fix-preview-custom-themes.md).
- A production eval for DSGN-002:
  [dsgn-002-production-eval](../../issues/dsgn-002-production-eval.md).
- Typed errors in design_system: the quality actor's
  `design_system/issues/typed-errors.md` (in today's inbox).
- Cookbook paint before wasm: `cookbook/issues/web-paint-before-wasm.md`
  (in today's inbox).

## Not checked

- The live sites: this audit read the code and config, and didn't load
  pages to measure computed sizes; the type finding comes from the CSS and
  `tokens/modes.toml`.
- Desktop and mobile builds of cahokia (inline delivery by design).
- starcraft and profiles (on hold).
- The contrast maths and generated outputs themselves; CI checks them and
  `design-check.sh` passes on this tree.
