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
| `Image` | home card | A file in `assets/images/`. |
| `Link` | home card | Makes the card's title a link. Never a GitHub link. |
| `Organization` | resume entry | Shown after the role. |
| `Years` | resume entry | Shown on the right. |
| `Note` | resume entry | A muted line under the heading. |

The home page's first paragraph is the tagline under the name.
Each file is also served as-is at `/index.md` and `/resume.md` (WEB-203).
