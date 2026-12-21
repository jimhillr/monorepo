# The jimhillr icon set

Our own line icons, drawn in the look of the public jimhillr site, in place
of emoji, Unicode symbols (☰ ⋮ ✓ ← ☾) and dated icon fonts. Jim asked,
2026-12-12: "many of our apps use dated material UI iconography. Can we
create our own iconography in design system based on our www aesthetic?"
Why we draw our own rather than adopt a library is
[design_system 0003](decisions/0003-own-icon-set.md).

The live sheet of every icon, named, is `icons.html` on the
[preview site](https://jimhillr-design-system.pages.dev/icons.html), and
each theme panel there shows every icon in that theme.

## The rules

| Part | Rule |
| --- | --- |
| Grid | 24 by 24 units, drawn inside the 2 to 22 box so round caps never clip. |
| Stroke | 1.75 units, `currentColor`, round caps and joins, no fill. Heavier (2.25) in gamey, stadium and accessible mode. |
| Corners | Rounded, 2 to 2.5 units on boxes, like the site's cards. |
| Accent | At most one detail per icon in the theme's accent (the coral of the jimhillr sunrise), through the `ds-icon-accent` (stroke) or `ds-icon-accent-fill` (dot) class. In accessible mode and Windows high contrast it turns the text color, so no icon depends on a second color. |
| Shapes | Plain `path`, `circle`, `rect`, `line` and `polyline` with absolute coordinates on the grid. Nothing that loads, links or runs (no `href`, `url(`, `style`, `script` or `on...`), and no text. The crate's tests enforce it. |
| Size | `1.25em` by default, so an icon matches the text beside it; `--ds-icon-size` sets another. |
| Originality | Every icon is drawn here. Never copy another set's paths (Material, Feather, Lucide and the like), a logo or a trademark. |

The jimhillr mark itself (the `jimhillr` icon, the sun rising over the
hill) ties the set to the [favicon system](favicons.md).

## Accessible names

An icon beside words that already say what it means is decorative: give it
no label and it is hidden from screen readers (`aria-hidden`). An icon that
is the only content of a button or link needs a label, named for what it
does there ("Close the menu"), not what it shows ("cross"). Never use an
icon alone where a word would be clearer; most controls keep their text.

## Using it

Dioxus apps:

```rust
use design_system_dioxus::{Icon, IconName};

rsx! {
    button { Icon { name: IconName::Edit } "Edit" }
    button { Icon { name: IconName::Close, label: "Close the menu" } }
}
```

Static sites built in Rust use the dependency-free `design_system_icons`
crate, which returns the same markup as a string:

```rust
use design_system_icons::{IconName, svg};

let html = svg(IconName::ExternalLink, None);
```

Icons draw correctly without any stylesheet. With the design system's
`base.css` (which includes [`css/icons.css`](../css/icons.css)) themes
restyle them: stroke weight, line ends and the accent color.

## Animals

The animals (eel, otter, owl, fox, turtle, bee, cat, dog, frog and whale)
are Blue Eel's learner pictures, the ones a young learner taps to find
their own session (`sparkhill/tracing/src/avatars.rs`). They follow the
same rules, so they sit in the set rather than in Blue Eel, and any app
may use them. Faces are drawn from the front and whole animals from the
side, simply enough that a child knows each one at 24 pixels. The eel
peeks out of the sea floor, so it never reads as a snake.

## Adding an icon

1. Draw it on the grid in the right file under
   [`icons/src/glyphs/`](../icons/src/glyphs/), following the rules above.
2. Add one line to the `icons!` list in
   [`icons/src/lib.rs`](../icons/src/lib.rs): its variant, kebab-case name
   and a plain description of the picture.
3. Run `mise run ci` here, and check it on the preview sheet at 16 and
   24 pixels next to its neighbours before opening the PR, with a
   screenshot in the PR description.

## Moving apps over

Each app's swap is an issue file in its own `issues/` folder named
`icons-jimhillr-set` (Blue Eel's is `sparkhill/issues/blue-eel-icons-jimhillr-set.md`), and
[`issues/icon-glyph-check.md`](../issues/icon-glyph-check.md) adds the
check that keeps new emoji and symbol icons out.
