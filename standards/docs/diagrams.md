# Diagrams in documentation

How we draw diagrams in plans, decisions, READMEs, user guides and review
decks. Short version: **write diagrams as Mermaid code blocks inside the
Markdown they explain.** Other formats are exceptions with conditions,
listed below.

Every rule has a stable ID so reviews and issue files can cite it. Until
the check in [Rollout](#rollout) lands, the PR reviewer and the
`code-review` rubric enforce them.

## Why Mermaid

Our diagrams have to meet four conditions:

1. **Render on every forge.** Work lives on GitHub, GitLab and Forgejo
   at once (the forge domain's multi-host plan), so a diagram that only
   draws on one host is broken on the others.
2. **Be text.** Agents write most of our docs, so the source has to be
   something an agent can write, read and change. Text also diffs, so a
   reviewer sees what changed in a diagram the same way they see a code
   change.
3. **Need no build step, no server and no vendor.** It costs $0, adds no
   CI minutes and nothing to keep running.
4. **Be something Claude knows well**, per the "prefer what Claude
   supports" rule in [AGENTS.md](../../AGENTS.md).

How the options compare:

| Option | Renders on GitHub | GitLab | Forgejo | Text source | Diffs well | Cost and upkeep | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Mermaid** | Yes, in Markdown | Yes, in Markdown | Yes, in Markdown | Yes | Yes | $0, nothing to run | **Default** (DIA-101) |
| D2 | No | Only through a Kroki server | No | Yes | Yes | A Kroki server or a render step and committed images | Hold |
| PlantUML | No | Only where the instance enables it | No | Yes | Yes | A PlantUML or Kroki server (Java) | Hold |
| Graphviz (DOT) | No | Only through a Kroki server | No | Yes | Fair | A render step and committed images | Hold |
| Excalidraw SVG | Yes, as an image | Yes, as an image | Yes, as an image | JSON inside the SVG | Poorly | $0, hand-drawn in a browser | Fallback (DIA-301) |
| Plain SVG or PNG | Yes, as an image | Yes, as an image | Yes, as an image | No, or unreadable | No | $0 | Only as Mermaid output (DIA-302) |
| ASCII art | Yes | Yes | Yes | Yes | Yes | $0 | No, except file trees (DIA-105) |

D2 and PlantUML lay out large diagrams better than Mermaid, and PlantUML
has more diagram types. Neither is worth losing native rendering on two of
our three hosts. If a diagram is too big for Mermaid to lay out cleanly,
it is too big for a reader too: split it (DIA-202).

## Summary

| ID | Rule |
| --- | --- |
| DIA-101 | Diagrams are Mermaid code blocks in the Markdown file they explain |
| DIA-102 | Use only the stable Mermaid diagram types |
| DIA-103 | No theme, colour or init overrides |
| DIA-104 | Short node IDs, labels in quotes, one statement per line |
| DIA-105 | No ASCII-art diagrams; file trees and tables are fine |
| DIA-201 | A sentence before the diagram says what it shows |
| DIA-202 | One idea per diagram, and keep it small |
| DIA-203 | Words from the glossary, and labels that match the prose |
| DIA-204 | Meaning never rests on colour or position alone |
| DIA-205 | Accessible title and description in the diagram |
| DIA-206 | The diagram changes in the same PR as the thing it shows |
| DIA-301 | Excalidraw only for what Mermaid can't draw, with its scene embedded |
| DIA-302 | Rendered images sit next to their source and are regenerated, never edited |
| DIA-303 | Our sites ship diagrams as pre-rendered SVG, not Mermaid's JavaScript |

## Format

### DIA-101: Mermaid, in the file it explains

Write a diagram as a fenced code block with the `mermaid` language, in
the Markdown file whose text it explains, right after the paragraph that
introduces it. Don't keep diagrams in a separate `diagrams/` folder or a
shared file: a diagram belongs to the doc, the doc belongs to its project
(the docs-in-their-domains rule), and both move together.

````markdown
A merge request passes the gate, then the gate writes `main` on every host.

```mermaid
flowchart LR
  accTitle: How a change reaches main
  accDescr: A merge request goes through CI and the gate, which pushes the same commit to GitHub, GitLab and Forgejo.
  mr["Merge request"] --> ci["CI checks"]
  ci --> gate["Gate"]
  gate --> gh["GitHub main"]
  gate --> gl["GitLab main"]
  gate --> fj["Forgejo main"]
```
````

### DIA-102: Stable diagram types only

Each forge ships its own Mermaid version, and they lag each other. Use
only the types every host has drawn for years:

- `flowchart` (architecture, data flow, decision trees, pipelines)
- `sequenceDiagram` (requests between services, sign-in flows)
- `stateDiagram-v2` (lifecycles, such as an issue or a deploy)
- `erDiagram` (tables and their relations)
- `classDiagram` (types and traits, rarely needed)
- `gantt` (phases of a plan over time)
- `gitGraph` (branching and release flows)

Don't use types marked beta or experimental in Mermaid's docs (such as
`architecture-beta`, `block-beta`, `C4Context`, `sankey-beta`), or new
syntax such as the `@{ shape: ... }` node shapes, until a PR confirms they
render on all three hosts and adds them here. Use a table instead of
`pie`: a reader can't compare slices, and an agent can't read them.

### DIA-103: No theme or colour overrides

Don't add `%%{init: ...}%%` blocks, `themeVariables`, `style` lines or
hard-coded colours. Each host picks a light or dark theme to match the
reader, and a fixed colour that reads well on one is invisible on the
other. A `classDef` that only changes the border (for example dashed for
"planned") is allowed when the text says what it means (DIA-204).

### DIA-104: Write it to diff well

- Give each node a short, stable ID (`gate`, `ci`) and put its label in
  quotes (`gate["Merge gate"]`). Renaming a label then changes one line,
  and labels can hold spaces and punctuation safely.
- One node or edge per line, so a diff shows exactly what moved.
- Indent the body two spaces, like the example above.

### DIA-105: No ASCII art

Box-and-arrow drawings made of `+--+` and `│` characters break when
someone edits them, look different in every font, and screen readers read
them as noise. Redraw them in Mermaid when you touch the file. File trees
in a `text` block and Markdown tables are fine: they aren't drawings.

## Content

### DIA-201: Say what it shows first

Put a sentence before every diagram that states its point ("Every deploy
goes through the lease, so two deploys never overlap."). That sentence is
the caption. It is also the text alternative on hosts that ignore
`accDescr`, and it is what an agent reading the raw Markdown gets
without parsing the diagram. Never write "see the diagram below" as the
only explanation: the prose must make sense without the picture.

### DIA-202: One idea per diagram, and keep it small

A diagram answers one question: how a request flows, what states a deploy
goes through, which project calls which. If it answers two, make two.

Aim for at most about 15 nodes and 20 edges, labels of five words or
fewer, and a diagram that fits a laptop screen without scrolling. Past
that, split it: an overview with one node per part, then one diagram per
part. Mermaid's own hard limits (about 50,000 characters of source and 500
edges by default) are far beyond what anyone can read, so treat them as
breakage, not targets.

Pick the direction that fits the page: `LR` for short pipelines, `TD` for
trees and anything with more than five steps, since docs are read on
phones too.

### DIA-203: Same words as the text

Name things in the diagram exactly as the prose and the
[glossary](glossary.md) do: "merge gate", "shared plane", "management app".
If the text says `jimhillr-deploy`, the node says `jimhillr-deploy`, not
"Deployer". A reader matching the two should never have to guess.

### DIA-204: Don't rely on colour or position

Colour blindness, dark mode, a screen reader and an agent reading the
source all lose colour and layout. Put meaning in labels and edge text
(`-- "on failure" -->`), and say in the caption what any dashed or
highlighted part means.

### DIA-205: Accessible title and description

Start the diagram body with `accTitle:` (a short name) and `accDescr:`
(one or two sentences on what it shows). Mermaid writes them into the
SVG's `<title>` and `<desc>`, which screen readers announce. They can
repeat the caption.

### DIA-206: Keep it true

A diagram that shows how something works changes in the same PR as the
thing it shows, like the text around it. A plan's diagram of the future
says so in its caption ("planned"), and a diagram that no longer matches
anything is deleted, not left to mislead.

## Exceptions

### DIA-301: Excalidraw, only when Mermaid can't draw it

Use [Excalidraw](https://excalidraw.com) only for a picture Mermaid can't
express, such as a sketch of a screen layout, a physical setup, or a
freeform concept drawing in a review deck. Then:

- Export as SVG with **Embed scene** turned on and name it
  `<name>.excalidraw.svg`, so the same file is both the image and its
  editable source, and opens again in Excalidraw.
- Put it next to the doc that uses it (in that doc's folder, or its
  `docs/images/` folder), never in a shared images folder.
- Embed it as an image with real alt text:
  `![Sketch of the week planner on a phone: the days run down the left](images/planner.excalidraw.svg)`.
- Say in the PR why Mermaid didn't fit. A diagram of boxes and arrows is
  never an exception.

Screenshots of real screens are not diagrams; they stay PNG, as the
documentation and web standards say.

### DIA-302: Rendered images next to their source

Where Markdown's Mermaid block can't be used, commit the Mermaid source
as `<name>.mmd` and its rendered `<name>.svg` side by side, and regenerate
the SVG from the source after every change. Never edit a rendered SVG by
hand, and never commit a rendered image without its source. This applies
to:

- Marp review decks, since Marp doesn't render Mermaid blocks.
- Anything printed or exported to PDF.

Render with `@mermaid-js/mermaid-cli` on the Chromium that is already on
the runner and in agent sandboxes, pinned like any other tool.

### DIA-303: Pre-rendered on our sites

A page on one of our own sites that shows a diagram serves it as an
inline or linked SVG rendered at build time (DIA-302), not by loading
Mermaid's JavaScript in the browser. Mermaid's bundle is large and draws
only after the page loads, so client-side rendering would break the
performance budgets in [web.md](web.md), and the diagram would be missing from the
HTML that search engines and agents read (WEB-201).

## Rollout

Today review enforces every rule. The follow-up is a `chores diagrams`
check in `mise run //:audit` for what a script can see: a diagram type
outside DIA-102, an `init` block or `style` line (DIA-103), a block with
no `accTitle` and `accDescr` (DIA-205), no text in the paragraph before
it (DIA-201), node and edge counts over DIA-202's limits (warning), and a
`.svg` in a docs folder with no `.mmd` or embedded scene (DIA-301 and
DIA-302). It is tracked in
[issues/diagrams-check.md](../../issues/diagrams-check.md). Existing ASCII
diagrams are redrawn when a PR touches their file, not in one sweep.
