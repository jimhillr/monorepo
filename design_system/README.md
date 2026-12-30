# design_system

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/design_system.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

One design system for every app in the monorepo: seven themes (jimhillr, the
default, then earthy, airy, professional, colorful, gamey 8-bit and
stadium), each in light and dark, each with an accessible mode on top. That
is 28 combinations, and CI proves
every one meets WCAG 2.2 contrast (AA, or AAA in accessible mode) before it
merges.
Apps can also define their own theme that extends a standard one, for
example a Chicago Bears theme for bear_down.

The plan, with the reasons behind each choice, is
[design_system/docs/plans/2026-11-design-system.md](docs/plans/2026-11-design-system.md).
The latest contrast results are in [docs/contrast.md](docs/contrast.md).

## Status

Phase 1 (the source and the check) is done: the token files, the model and
CLI, the generated CSS, JSON and Rust outputs, custom app themes, the
contrast check, the Dioxus picker with self-hosted fonts, and the preview
site at <https://jimhillr-design-system.pages.dev>. Phases 2 to 4 are done
too: pane, bear_down (with its Bears theme), cookbook, cahokia and
controlled_chaos use it, and the audit keeps raw colours out of them. Phase 5
(sparkhill and profiles) is next.

## Using it

Apps read **semantic tokens** only: CSS custom properties named `--ds-...`.

```html
<html data-theme="professional">
  <link rel="stylesheet" href="design_system/dist/tokens.css">
  <link rel="stylesheet" href="design_system/dist/base.css">
```

```css
.card {
  background: var(--ds-color-surface-raised);
  border: var(--ds-border-width) solid var(--ds-color-border);
  border-radius: var(--ds-radius-md);
  padding: var(--ds-space-4);
  box-shadow: var(--ds-shadow-1);
}
```

Three attributes on `<html>` pick the combination:

| Attribute | Values | Without it |
| --- | --- | --- |
| `data-theme` | `jimhillr`, `earthy`, `airy`, `professional`, `colorful`, `gamey`, `stadium`, or an app theme | `jimhillr` once `Stylesheets` or `theme.js` runs; set it in `index.html` for first paint |
| `data-scheme` | `light`, `dark` | follows `prefers-color-scheme` |
| `data-a11y` | `on`, `off` | on when `prefers-contrast: more` |

`prefers-reduced-motion` turns motion off in every mode, and Windows high
contrast (`forced-colors: active`) swaps the colour tokens for system colours.

**Dioxus 0.7 apps** use the `design_system_dioxus` crate, which embeds
the CSS, the fonts and the theme script, so nothing is copied:

```rust
use design_system_dioxus::{Stylesheets, ThemePicker};

rsx! {
    Stylesheets { default_theme: "professional" }
    ThemePicker {}
}
```

`ThemePicker` is a labelled form (theme; colours: system, light or dark;
accessible mode: system, on or off) that saves the choice in `localStorage`.
`Stylesheets` applies the saved choice once the app starts. To apply it
before first paint, also inline `design_system_dioxus::head_script(...)` in
the app's `index.html`.

Every app ends its page with the standard `SiteFooter`: a labelled list of
links (About, Privacy, Help, Source, or any `FooterLink::new`), "{app}
by jimhillr" and the copyright line with the current year. An app with a
footer of its own puts `Copyright {}` in it, and a page without Dioxus uses
`design_system_copyright` ([the rules](../standards/docs/copyright.md)). Privacy is required (decision 0001); link `/privacy` once the
app serves one. Appearance controls don't belong in it: accessible mode
and reduced motion follow the device, and an app that wants a light/dark
switch puts the one-tap `SchemeToggle` in its header (Jim, 2026-12-05). It
flips between light and dark, follows the device until tapped, and keeps
the saved theme and accessible mode.

```rust
use design_system_dioxus::{FooterLink, SiteFooter};

rsx! {
    SiteFooter {
        app: "Bear Down",
        links: vec![FooterLink::about("/about"), FooterLink::privacy("/privacy")],
    }
}
```

`AccountButton` is the jimhillr account control every product with sign-in
puts in its header: a small round avatar. Signed out it is an outlined person
with a small "Sign in" beside it; its accessible name is "Sign in with
jimhillr" and its tooltip "One jimhillr account works in every jimhillr
app.". Signed in it shows the person's initial, which opens a small menu with
their name, "Signed in with your jimhillr account" and "Sign out". Loading
grays the avatar; a sign-in error turns it red, with the message as its
tooltip and read out as a status. It takes an `AccountState` and two
callbacks, so it works with `auth_sdk` or any other provider
([plan](../standards/docs/plans/2026-11-jimhillr-account.md)). The
signed-in menu carries the `ph-no-capture` class (`NO_RECORD_CLASS`), so
session replay never records the person's initial or name, which is often
an email address.

`PersonaBanner` is what every page shows while an admin or tester has a
persona on ([auth_sdk decision 0007](../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
item 5): a status banner with the text it is given (from
`auth_sdk_access_ui::wire::flags::banner_text`) and a **Stop** button. It
can't be dismissed; the only way to hide it is to stop the persona.

`ConsentProvider` asks for consent where an app needs it
([decision 0001](docs/decisions/0001-privacy-and-consent.md) point 5).
Wrap the app in it with the text of its `docs/privacy.toml`
(`manifest: include_str!("../../docs/privacy.toml")`) and its Privacy
link. When no entry needs consent it shows nothing. Otherwise, on a first
visit with no Global Privacy Control or Do Not Track, a banner floats over
the foot of the screen (so nothing on the page moves) with **Accept**,
**Reject** and **Choose**, equally prominent and nothing ticked, and saves
the answer under `jimhillr.consent.v1` with the manifest's consent hash.
`use_consent(Purpose::Experiment)` reads it and changes when the visitor
answers; `consent_given` reads it outside the provider. `PrivacyChoices`
is the panel to change or withdraw the answer (Bear Down puts it in its
footer); withdrawing a purpose removes the storage keys its manifest
entries name. `ConsentScript` loads a vendor's script only after consent
for its purpose. The preview site shows the banner in every panel.

In the browser (wasm) the picker and `Stylesheets` read and write the
choice with `web-sys`, not an inline script or `eval`, so they work under a
strict Content Security Policy like cookbook's and cahokia's
(`script-src 'self' 'wasm-unsafe-eval'`). Such an app can't inline the head
script either, so it puts `data-theme` and `data-ds-default` with its default
theme on `<html>` in its `index.html`; the page has the right default from
first paint, and a saved choice applies as soon as the app starts. Pages without Dioxus inline `js/theme.js` the same
way, with `data-ds-default` (and optionally `data-ds-themes`) on `<html>`.

In the browser `Stylesheets` also links its CSS as files instead of an
inline `<style>`: `fonts.css` (in the `design-system-fonts` asset folder,
next to the fonts it names), then `tokens.css`, the app's theme and
`base.css`, all served from the app's own `/assets/`. So the app's Content
Security Policy needs only `style-src 'self'`, with no `'unsafe-inline'`
(static Cloudflare Pages can't send a per-request nonce, and a hash would
change with every build). An app with a custom theme passes it as a file
too, `app_stylesheet: THEME_CSS.to_string()` with
`const THEME_CSS: Asset = asset!("/assets/theme.css")`; the older
`app_css: Some(include_str!(...).into())` still works but is always inlined,
so it needs `'unsafe-inline'`. Desktop, mobile and the server-side render
keep one inline `<style>`; `delivery: Delivery::Inline` (or `Files`)
overrides the default. An app that links the sheets itself, such as Blue
Eel's look mode, which adds and removes them at run time, gets the bundled
addresses of `tokens.css` and `base.css` from `sheet_urls()`.

**Games and native UI** use the `design_system_palette` crate, which has every
value as a constant and no dependencies:

```rust
use design_system_palette::{GAMEY, Scheme};
let t = GAMEY.tokens(Scheme::Dark, false);
let bg = bevy::color::Color::srgba_u8(t.bg.0, t.bg.1, t.bg.2, t.bg.3);
```

**Other tools** can read `dist/tokens.json`, in the W3C Design Tokens (DTCG)
format.

### Tokens

| Group | Tokens |
| --- | --- |
| Surfaces | `--ds-color-bg`, `-surface`, `-surface-raised`, `-border` (decorative), `-border-strong` (controls); `--ds-color-hero` with `-on-hero` (a page's lead band) |
| Text | `--ds-color-text`, `-text-muted`, `-link` |
| Roles | `--ds-color-accent`, `-accent-hover`, `-accent-soft` (tinted tiles), `-on-accent`, `-focus`; `-success`, `-warning`, `-danger`, `-info`, each with `-on-<status>` |
| Health | `--ds-health-good`, `-watch`, `-critical`, `-unknown`: the runway bar's strip, 3:1 against every surface |
| Data | `--ds-color-data-1` to `-data-8`, a categorical palette |
| Type | `--ds-font-body`, `-font-heading`, `-font-mono`, `-font-display`; `--ds-text-xs` to `-text-3xl`, fluid `--ds-text-display` and `-text-stat`; `--ds-leading-body`, `-leading-heading`; `--ds-weight-body`, `-weight-strong`, `-weight-display`; `--ds-tracking-display`, `-tracking-eyebrow` |
| Space and shape | `--ds-space-0` to `-space-8` (4 px grid); `--ds-radius-sm`, `-md`, `-lg`, `-xl`, `-pill`; `--ds-shadow-1` to `-3`; `--ds-border-width`; `--ds-blur-glass` |
| Interaction | `--ds-focus-width`, `-focus-offset`, `--ds-target-min`, `--ds-motion-fast`, `-motion-slow`, `--ds-ease`, `-ease-spring` |

### Display primitives

`base.css` also has a few classes for public-facing, consumer-style pages.
They read only `--ds-` tokens, so they work in every theme, but they are
tuned for `stadium`:

| Class | What it is |
| --- | --- |
| `.ds-masthead` | Sticky top bar with a frosted, translucent background (solid in accessible mode, `prefers-contrast: more` and `prefers-reduced-transparency`) |
| `.ds-hero` | The page's lead band: `--ds-color-hero` with `-on-hero` text, `--ds-radius-xl` |
| `.ds-display` | Big condensed display type for headlines and wordmarks |
| `.ds-num` | Tabular numerals; add `.ds-stat` for a scoreboard-sized number |
| `.ds-eyebrow` | Small uppercase tracked label above a headline or stat |
| `.ds-pill` | Compact rounded badge on `--ds-color-accent-soft`; `data-tone="accent"` for a filled one |
| `.ds-segmented` | Segmented control; the selected child has `aria-pressed="true"`, `aria-selected="true"` or `aria-current` |

### jimhillr components

The look of the public jimhillr site ([jimhillr/www](../jimhillr/www/README.md)),
which every app gets by default with the `jimhillr` theme (Jim, 2026-12-08:
"all of our apps look like that by default unless we override the theme").
They read only `--ds-` tokens, plus the jimhillr mark's fixed colours
(`--ds-mark-sun`, `-meadow`, `-ink`), which stay the same in every theme
like the favicon system's hill:

| Class | What it is |
| --- | --- |
| `.ds-btn` | Pill button on the accent. `data-tone="ghost"` (outlined), `"sun"` (the mark's sun, for hero bands); `data-size="sm"` or `"lg"`; `data-kind="sponsor"` adds a heart |
| `.ds-card` | Raised, rounded card that lifts a little on hover |
| `.ds-grid` | Responsive grid of cards (a `ul`) |
| `.ds-app-icon` | An app's favicon-system icon at 64 px with a soft shadow |
| `.ds-pill[data-tone]` | Status badges: `success`, `info`, `warning`, `danger`, `neutral` |
| `.ds-band` | Full-width band in the hero colour, for a call to action |
| `.ds-sunrise` | The jimhillr hero: night sky to warm horizon, the sun rising behind the hill, all CSS |
| `.ds-tile`, `.ds-tile-number` | Numbered promise or feature tile, warmed with the sun |
| `.ds-icon` | An icon from the [jimhillr icon set](docs/icons.md), drawn inline in the text colour |

An app that names no theme gets `jimhillr`: `Stylesheets {}` defaults to
`DEFAULT_THEME`, and `theme.js` falls back to it. Cookbook (earthy), Bear
Down (bears) and the others that name a theme keep theirs.

## Icons

Apps draw icons from the jimhillr icon set: original line icons on a
24-unit grid in the jimhillr look, with one detail in the theme's accent,
instead of emoji or Unicode symbols. Dioxus apps use `Icon { name:
IconName::Menu }` from `design_system_dioxus`; static sites use the
dependency-free `design_system_icons` crate. The rules, accessible names
and how to add an icon are in [docs/icons.md](docs/icons.md).

## Words

Every text people read is a message in a Fluent file, so it can be
translated: `tr!(msg::DS_FOOTER_BY, app = "Bear Down")` from
`design_system_i18n`. How an app adds its own is in
[docs/i18n.md](docs/i18n.md#using-it-in-an-app).

## Testing a screen in Rust

A Dioxus app tests its screens without a browser on the pretend device,
the `design_system_pretend_device` dev-dependency: it renders the screen,
answers its JavaScript from a table, presses and fills it by its words
and reads it by role and name. See its
[README](pretend_device/README.md).

## Runway bar and graceful degradation

`RunwayBar` is a 4-pixel strip across the top of an app's header that
shows the app's health: green, yellow, red, or neutral when nobody knows
([design_system 0004](docs/decisions/0004-runway-bar-and-graceful-degradation.md)).
Pressing it opens a short explainer with links to the app's own money page
and the sponsor portal; Escape, a second press or **Close** closes it.
Every state is on the preview site's `runway.html`. The rules (DEG IDs)
are in [docs/degradation.md](docs/degradation.md).

```rust
use design_system_dioxus::{RunwayBar, Support, note_answer};

rsx! {
    header { class: "ds-masthead",
        RunwayBar { app_on: RUNWAY_BAR, support: Support::new("Bear Down"), report: report() }
        // the app's own header, its controls at least 8 pixels below the strip
    }
}

// In the app's API client, after each answer:
note_answer(status, health_header, &error_body);
```

**Who sees it.** Everyone, when two flags are both on: `BAR_ON` in
`health/src/switch.rs` for every app together, which a test holds off until
the `sponsor` project is `live`, and the app's own `app_on`, a constant in
its code. Chosen people can preview it at any time: the app declares a
`runway_bar` flag in its `authz/flags.toml`, its admin turns it on for them
on the Flags page, and the app passes `preview: true`, as Blue Eel does. An
app that never shows the bar keeps `app_on` false. While hidden, the bar
draws and requests nothing.

An app whose router has the money page passes `on_money: move |()| { nav.push(..); }`,
so the link doesn't reload the app and lose a sign-in kept in memory. An app
that doesn't link `base.css` copies `css/health.css` and sets the tokens it
uses, as Blue Eel's classic look does (`sparkhill/blue_eel/src/health.rs`).

It requests and stores nothing itself. The app asks its product's own API,
`GET /v1/health` (`HEALTH_PATH`), once and only while the bar shows, and
passes `HealthReport::from_api(&body)` as `report`, since only the app holds
the sign-in or site pass that API wants. Until it answers, or when it
can't, the strip is neutral. `note_answer` turns it red at once when an answer says
`x-jimhillr-health: critical` or is the host's daily limit error. An API
on another origin must send `Access-Control-Expose-Headers:
x-jimhillr-health`, or the browser hides the header.

A page without Dioxus or JavaScript gets the same bar from
`design_system_health::bar_html`, a `<details>` with the level at build
time. Its look is `css/health.css`, part of `base.css`.

The dependency-free `design_system_health` crate (`health/`) holds the
levels, the bar's words, the money and capacity thresholds, the modes and
feature classes, what `GET /v1/health` answers and its reader (a missing,
broken or 3-day-old report is `unknown`), the `x-jimhillr-health` header and the
shared 503, 429 and 403 answers. Workers and every Dioxus app can use it;
CI builds it for `wasm32-unknown-unknown`.

## Seasonal touches

`SeasonalTouch` marks the season or a special day: a few snowflakes, petals,
suns or leaves (sparks, hearts, bursts or bats on New Year, Valentine's Day,
Independence Day and Halloween) fall inside the app's header as it opens and
rest on its lower edge
([decision 0006](docs/decisions/0006-seasonal-touches.md)). All eight are on
the preview site's [`seasons.html`](https://jimhillr-design-system.pages.dev/seasons.html).

```rust
header { class: "ds-masthead",
    SeasonalTouch { on: seasonal_touches }
    // the app's own header
}
```

Put it first in the header and pass the app's per-user flag as `on`; leave it
off pages where people concentrate, as Blue Eel does while a learner writes.
It is still within 5 seconds, at rest from the start with reduced motion, and
gone in accessible mode. It reads only the device's date. On a colored header
set `--ds-seasonal-ink` and `--ds-seasonal-accent`. An app that doesn't link
`base.css` copies `css/seasons.css`. Another fixed day is a variant in
`seasons/src/lib.rs` and a shape in `seasons/src/shape.rs`.

## Favicons

Every project's icon comes from the jimhillr favicon system: the same
rounded tile and jimhillr hill (coloured by plane), with the project's own
motif in the sky. A project describes its motif in `docs/favicon.toml`, and
`mise run favicons` renders the SVG, PNG and ICO files. The rules, the
checks (FAV-001, FAV-002) and how to wire an icon into a site are in
[docs/favicons.md](docs/favicons.md).

## Custom app themes

An app writes `<app>/design/theme.toml`, naming the standard theme it
`extends` and overriding only what it needs:

```toml
name = "bears"
label = "Chicago Bears"
extends = "colorful"

[primitives]
navy = "#0b162a"
orange = "#c83803"

[light.color]
accent = "orange"
text = "navy"

[dark.color]
bg = "navy"
accent = "#ff8f5c"        # the brand orange is only 3.5:1 on navy

[accessible.light.color]
accent = "#a32e02"        # 7.1:1 on white, for AAA
```

It may override primitives, semantic colours, fonts, radii and shadows, but
not spacing, target sizes, focus rings or anything accessible mode turns off.
`schemes = ["light"]` makes a light-only theme, `offer_standard = false`
hides the standard themes from the app's picker, and `rust = true` also
writes `design/theme.rs` for a game. `mise run render` here writes the app's
`design/theme.css` (load it after `tokens.css`), and the check covers every
`*/design/theme.toml` in the repo with the same rules as the standard themes.

### Variants

An app theme may add variants, such as one per sports team, switched with
`data-variant="<id>"` on `<html>` alongside `data-theme`:

```toml
[variants.gb]
label = "Green Bay Packers"

[variants.gb.light.color]
accent = "#926602"         # Packers gold, darkened to 4.7:1 on the page
hero = "#203731"

[variants.gb.accessible.light.color]
accent = "#6d4c03"         # 7.2:1 for AAA
```

A variant may set its own `primitives` and only the accent and hero colours
(`accent`, `accent-hover`, `accent-soft`, `on-accent`, `focus`, `link`,
`hero`, `on-hero`) in each scheme and accessible scheme; it resolves on top
of its theme, so anything it leaves out is the theme's. The check runs every
pair on every variant in every combination, `docs/contrast.md` gets a table
of the pairs its colours are in, and `theme.css` gets a
`[data-theme="<app>"][data-variant="<id>"]` block per combination. Set every
accent colour in each combination a variant has, or the theme's own accent
shows through where you didn't. bear_down's 31 team variants are the example.

## Layout

```text
tokens/
  base.toml          spacing, type scale, radii, motion: shared by all themes
  modes.toml         what accessible mode changes
  pairs.toml         which foreground sits on which background, and the minimum ratio
  themes/*.toml      the seven themes: primitives, then [light.color] and [dark.color]
css/elements.css     element defaults, after the reset, in dist/base.css
css/health.css       the runway bar, in dist/base.css
css/seasons.css      the seasonal touch, last in dist/base.css
js/theme.js          applies the saved theme choice; inline it in <head>
model/               design_system_model: parse, resolve, contrast maths
cli/                 design_system_cli: render and check
palette/             design_system_palette: the values as Rust constants (generated)
dioxus/              design_system_dioxus: Stylesheets, ThemePicker, SchemeToggle, SiteFooter, Copyright, AccountButton, PersonaBanner, ConsentProvider, RunwayBar, SeasonalTouch, use_theme for Dioxus 0.7
i18n/                design_system_i18n: translated text, falling back to en-US, with message ids and arguments checked at compile time; the shared components' words are in locales/en-US/ (docs/i18n.md)
i18n_build/          design_system_i18n_build: the build script half, one Rust constant per message
privacy/             design_system_privacy: the standard privacy page as static HTML, from docs/privacy/policy.md and an app's docs/privacy.toml
privacy_inbox/       the Email Worker behind privacy@jimhillr.com: keeps each request, answers at once, lists open ones to pane (its own project, decision 0005)
health/              design_system_health: runway bar levels, words, no-JavaScript HTML, thresholds, modes, the health API's answer and its reader, and the 503/429 answers (no dependencies)
seasons/             design_system_seasons: which season or special day a date is in, and its shape (no dependencies)
copyright/           design_system_copyright: the copyright line, its holder and a year that stays current, for apps, Workers and pages built ahead (no dependencies)
dioxus/assets/       tokens.css and base.css (generated copies of dist/), linked in the browser
dioxus/assets/design-system-fonts/
                     Atkinson Hyperlegible and Press Start 2P (SIL OFL), latin subsets, and fonts.css
preview/             the preview site (its own project, deployed to Cloudflare Pages)
dist/                tokens.css, base.css, tokens.json (generated, committed)
docs/contrast.md     every checked pair (generated, committed)
```

## No raw colours in adopted apps

Once a project uses the design system, `mise run //:audit` fails on a raw
colour in its CSS (DS-001: `#hex`, `rgb()`, `hsl()`, `oklch()` and the other
colour functions) or a Rust colour built from literals (DS-002:
`Color::srgb(0.1, ...)`, `Srgba::hex("...")`). The check is
`standards/scripts/design-check.sh`. A project counts as adopted when it
depends on a `design_system` crate (`design_system_copyright`, the words of the
copyright line, doesn't count), has a `design/theme.toml`, or has an
`# affected-by: ../design_system` line in its `mise.toml`, which is how an
app that only links `dist/` opts in. A line that truly needs an exact colour
ends with the comment `ds-allow-raw-colour` and a reason.

Everything under `dist/`, `dioxus/assets/*.css`, `palette/src/generated.rs`
and `docs/contrast.md` is generated: edit the TOML, then run `mise run render`. CI fails if they
don't match.

The fonts live in `dioxus/assets/design-system-fonts/` rather than a
top-level `fonts/` (as the plan sketched), and `dioxus/assets/` holds copies
of the dist CSS, because Dioxus's `asset!` only reads files inside the crate
that uses it. Other stacks copy them from there, as the preview does.
