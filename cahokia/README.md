# cahokia

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/cahokia.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

Cahokia is a genealogy app: people, their relationships and life events,
drawn as a family tree you can pan, zoom and focus on one person's lineage.
It runs on the web, desktop and mobile from one Dioxus codebase. The data
model and layout maths are in [core](core/README.md), the shared pages and
components in [ui](ui/README.md), one crate per platform adds its entry
point, and [cloudflare](cloudflare/README.md) deploys the web app. Sign-in
uses Auth0 through `auth_sdk`. How to use it is in the
[user guide](docs/user/README.md); how to build and test it is in
[CONTRIBUTING.md](CONTRIBUTING.md).

## Crates

| Crate | What it holds |
| --- | --- |
| [core](core/README.md) | People, relationships and life events, the tree's layout, and the maths of zoom and lineage. No UI. |
| [ui](ui/README.md) | The components and pages every app shares, such as the family tree. |
| [web](web/README.md) | The website: its pages, header, menu, footer and Auth0 sign-in. |
| [desktop](desktop/README.md) | The Windows, macOS and Linux app: the home page and the family tree. |
| [mobile](mobile/README.md) | The iOS and Android app, with the same two pages. |
| [cloudflare](cloudflare/README.md) | Deploys the website. |

To run an app while you work on it, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Theme

Every Cahokia app uses the shared [design system](../design_system/README.md),
earthy by default (`ui::DEFAULT_THEME`), and offers its appearance picker (in
the web menu, and at the foot of the desktop and mobile pages). The CSS in
`ui/assets` and each app's `assets` uses only `--ds-` tokens.
`web/tests/design-system.spec.ts` runs axe on the web pages in all 20
combinations of theme, light or dark, and accessible mode.
