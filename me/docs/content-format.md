# Content format

The site's words live in two Markdown files in `content/`. `src/content.rs`
reads them; anything it doesn't recognize becomes paragraph text.

| Line | Means |
| --- | --- |
| `# Title` | The page's title (once, at the top). |
| `## Section` | A section: on the home page a row of cards, on the resume a heading. |
| `### Item` | A card or a resume entry inside the section above. |
| `Key: value` | A field of the item (or page) above. The key is one capitalized word. |
| `- text` | A bullet of the item above. |
| anything else | Paragraph text; blank lines separate paragraphs. |

## Fields

| Field | Where | Means |
| --- | --- | --- |
| `Description` | page | The page's meta description (70 to 160 characters). |
| `Roles` | resume page | The line under the name, also the JSON-LD `jobTitle`. |
| `Icon` | home card | The card's picture: the name of an `[[extra]]` in `docs/favicon.toml`, drawn by the jimhillr favicon system (`design_system/docs/favicons.md`) into `assets/icons/<name>.svg`. Run `mise run favicons` in `design_system` after editing it. |
| `Link` | home card | Makes the card's title a link. Never a GitHub link. |
| `Organization` | resume entry | Shown after the role. |
| `Years` | resume entry | Shown on the right. |
| `Note` | resume entry | A muted line under the heading. |

The home page's first paragraph is the tagline under the name, and the
second is the line under it.

The `## My Projects` section has no items of its own: the build fills it
with the six most complete apps (`src/apps.rs`), ranked by stage, then
`rank`, then name. A product-plane project is in when its
`docs/project.toml` says `showcase = true` (Jim's free app suite, also on
the public jimhillr site) or `profile = true` (this site only, as Blue
Eel is); the build fails if either is set outside the product plane or
without a `docs/public.toml`. Each card comes from that file (format in
`jimhillr/www/README.md`) and its icon from `docs/favicon.svg` or
the listing's `icon`. To change a card, edit that product's file; a change to it
redeploys this site (the `affected-by` lines in `mise.toml`).
Each file is also served as-is at `/index.md` and `/resume.md` (WEB-203).
