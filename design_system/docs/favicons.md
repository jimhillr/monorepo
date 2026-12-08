# The jimhillr favicon system

Every project has its own icon, and every icon is plainly a jimhillr one:
a scene on the jimhillr hill. The frame is the same everywhere; only the
picture in the sky changes. Jim asked for "a fun favicon for every one of
our projects", then "even better if they all had some common ideas that go
back to jimhillr. Like a design system for favicons" (2026-12-08).

## The parts

```mermaid
flowchart LR
  spec["&lt;project&gt;/docs/favicon.toml<br/>motif, sky, ink, accent, art, outputs"] --> lib["design_system_favicon<br/>(check and compose)"]
  plane["&lt;project&gt;/docs/project.toml<br/>plane"] --> lib
  lib --> svg["docs/favicon.svg<br/>and .svg outputs"]
  lib --> bin["favicons binary<br/>(resvg)"]
  bin --> raster[".png and .ico outputs<br/>in the app's public folder"]
  lib --> chores["chores favicons<br/>(FAV-001, FAV-002)"]
```

What every icon shares, fixed by the system:

| Part | Rule |
| --- | --- |
| Grid | 32 by 32 units. Motifs are drawn on it and scale to every size. |
| Tile | A square with 7-unit rounded corners in browser tabs, and square corners in PNGs, because home screens round them their own way. |
| The hill | The same gentle hill across the bottom of every tile (`M0 26.5C6 22 26 22 32 26.5V32H0Z`), its top 23 units down. It is the jimhillr mark: the jimhillr project's own icon is the sun rising over it. |
| Hill colour | The project's plane: meadow green `#5fae4e` for product, heather `#8a6fc4` for shared, clay `#b9875a` for dev ([planes](../../standards/docs/planes.md)). So you can tell a product from tooling at a glance. |
| Motif | The project's own picture, standing on the hill or in the sky above it, roughly in the box from (5, 4) to (27, 23). Bold shapes and strokes of at least 1.5 units for anything that must read at 16 pixels. |
| Ink | The motif's main colour, warm white `#fffaf0` unless set. It needs 3:1 contrast with the sky (WCAG non-text contrast), and the check enforces it. |

What each project chooses, in `<project>/docs/favicon.toml`:

```toml
motif = "a steaming pot"      # what the picture shows; the SVG's <title>
sky = "#9c4a2f"               # the tile's colour
ink = "#fffaf0"               # optional
accent = "#f6d7a7"            # optional second colour
art = '''
<path d="M8 14H24V18.5A3.5 3.5 0 0 1 20.5 22H11.5A3.5 3.5 0 0 1 8 18.5Z" fill="{ink}"/>
'''

# Copies an app serves, relative to the project. The extension picks the
# format: .svg, .ico (16, 32 and 48 pixels) or .png with a size.
[[output]]
path = "web/public/favicon.svg"

[[output]]
path = "web/public/apple-touch-icon.png"
size = 180
```

`art` is plain SVG shapes: `path`, `circle`, `ellipse`, `rect`, `line`,
`polyline`, `polygon` and `g`. Nothing that loads, links or runs anything
(no `href`, `url(`, `style`, `script` or `on...` attributes), so an icon can
never carry more than a drawing. `{ink}`, `{accent}`, `{sky}` and `{hill}`
are replaced with the colours. Keep the art original: no logos, team
marks or someone else's characters.

A project without a `docs/project.toml` names its plane in the spec
(`plane = "dev"`). An app inside a project that needs its own icon adds an
`[[extra]]` table with a `name` and the same keys, and gets
`docs/favicon-<name>.svg` (Blue Eel inside sparkhill does this).

## Choosing a sky

Neighbouring projects should not share a sky. Light skies with a dark ink
(homer, my_lang, standards, telemetry, tofu_state) are as welcome as dark
ones; the contrast check is the only limit. The current set, at 96, 32 and
16 pixels, is easiest to compare by opening each `docs/favicon.svg`.

## Making and checking them

- Run `mise run favicons` in `design_system` after editing any
  `favicon.toml`. It writes `docs/favicon.svg` and every output, and only
  rewrites files that changed. Never edit a generated file by hand.
- `chores favicons` runs in `mise run //:audit` on every PR:
  - **FAV-001**: every project (a top-level folder with a `mise.toml`) has a
    `docs/favicon.toml` that parses, names a plane and follows the rules above.
  - **FAV-002**: every generated SVG matches its spec, and every PNG and ICO
    output exists.
- design_system's `ci` runs `favicons check`, which also compares the PNG
  and ICO bytes.

So a new project gets an icon by writing one small file, and the audit
won't let it ship without one.

## Wiring an icon into a site

Link the SVG and the touch icon, and serve the ICO at `/favicon.ico` for
browsers that ask for it without a link:

```html
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
```

The root `.gitignore` hides every `public` folder, so commit a new output
there with `git add -f`; the audit reports it missing on CI otherwise.

Dioxus apps put the outputs in `public/`, which `dx` copies to the site's
root; a Dioxus app without an `index.html` adds the same two links with
`document::Link`.

## Code

- [`favicon/`](../favicon/src/lib.rs): the spec, the rules and the SVG
  composer. No rendering dependencies, so `chores` can use it.
- [`favicons/`](../favicons/src/main.rs): the `favicons render|check`
  binary, which rasterizes with [resvg](https://github.com/linebender/resvg)
  (MIT or Apache-2.0, pure Rust).
