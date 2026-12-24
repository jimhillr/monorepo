# psy_ents/cli

`psy-ents` (package `psy_ents_cli`): the Psy-Ents admin CLI. It is the
Rust pipeline that builds the version 4 picture books around Flow
([decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md)): it
prepares each batch of uploads and prompts, Jim runs them in Flow with
his Google AI Pro plan, and the CLI takes the pictures back, checks them,
stitches them and builds the book. It holds no Google credential, calls
no model and never signs in anywhere.

Run it with:

```bash
cargo run --quiet --manifest-path psy_ents/cli/Cargo.toml -- <command>
```

## What is here

| File | What it does |
| --- | --- |
| [src/seat.rs](src/seat.rs) | The `ImageSeat` port (decision 0002 point 5): an `Item` (flow, prompt, picture to edit, references, shape) goes out, a `Reply` comes back: a picture, handed off to a person, or refused. |
| [src/fake_seat.rs](src/fake_seat.rs) | `FakeSeat`: tints its input, one tint per flow, so tests and CI never need a person or a model. It can be told to refuse an item. |
| [src/person_seat.rs](src/person_seat.rs) | The person seats: SaaS A (Flow) and SaaS B (the Gemini app). Each item becomes a numbered folder for Jim; the picture comes back through ingest. |
| [src/record.rs](src/record.rs) | The run record (point 7): `runs/<date>-<book>/run.toml` with every item, keyed by flow and id (`scene/spread-02`), and its prompt, input hashes and each try's seat, verdict and result hash. |
| [src/scaffold/](src/scaffold/) | The scaffold step: read `books.json` and the kit's SVG, split it into layers, compose the layered 21:9 SVG, render the picture and masks (resvg). |
| [src/batch.rs](src/batch.rs) | The batch step: which layers each flow uploads, the prompts, the batch page. |
| [src/ingest.rs](src/ingest.rs) | The ingest step: match a returned picture to its item by layout, and the side-by-side sheet of tries. |
| [src/stitch.rs](src/stitch.rs) | The stitch step: lay a returned picture back on the paint canvas, composite pieces through masks, find the seams, and measure how much a clean pass changed away from them. |
| [src/check.rs](src/check.rs), [src/locate.rs](src/locate.rs) | The code checks on a returned picture, and finding a figure or egg of the upload in it. |
| [src/review.rs](src/review.rs), [src/contact.rs](src/contact.rs) | The review: the checklist, the verdict file, where each item stands, the next try's prompt; and the contact sheet. |
| [src/bind/](src/bind/) | The book step: verse panels, covers and end pages as vector, the powers and eggs taken from the scaffold, the three page orders, and the PDFs (krilla). |
| [fonts/](fonts/) | Fredoka Medium and Bold ([license](fonts/Fredoka-OFL.txt)), built into the CLI so every step draws and measures the same letters on any machine. |
| [src/commands/](src/commands/) | The command line, one module per subcommand. |

## Commands

- `psy-ents art scaffold --books <books.json> --book <slug> --kit <folder>
  [--spreads 2,5] [--fonts <folder>]`: builds the scaffolds (see
  [Scaffold](#scaffold)) into `target/psy-ents/scaffolds/<book>/`.
- `psy-ents art fake --book <slug> --date <YYYY-MM-DD> [--flow whole]
  <picture.png>...`: sends each picture through the fake seat, writes the
  tinted results to `target/psy-ents/pictures/` and the run record to
  `target/psy-ents/runs/`. A dry run of the plumbing; it never writes into
  `psy_ents/v4/`.
- `psy-ents art batch --flow <flow> --scaffolds <book folder> --date
  <YYYY-MM-DD> --runs <folder> [--spreads 2,5] [--books <books.json>] [--cast <folder>]
  [--from <folder>] [--app flow|gemini]`: makes a batch for Jim (see
  [Batch](#batch)) in `target/psy-ents/batches/` and notes each item as
  waiting in the run record under `--runs` (`../v4/runs` for a real run,
  committed; decision 0002 point 7).
- `psy-ents art ingest --batch <batch folder> --runs <folder> [--app
  flow|gemini] <downloads folder>`: matches the downloaded pictures to their items
  (see [Ingest](#ingest)) and records each as a try. For a clean batch it
  also measures each try against the stitched spread's seams.
- `psy-ents art stitch --scaffolds <book folder> --plate <scene batch>
  [--figures <figures batch>] [--diagram <diagram batch>] [--spreads 2,5]
  [--pick figures:2=3] [--runs <folder>]`: puts a Pieces spread back together (see
  [Stitch](#stitch)) into `target/psy-ents/stitched/<book>/`, ready for
  `psy-ents art batch --flow clean --from <that folder>`.
- `psy-ents art check --batch <batch folder> --scaffolds <book folder>
  --runs <folder> [--books <books.json>] [--settings ../v4/pipeline.toml]
  [--next]`: checks what came back, takes the review's verdicts and makes
  the next batch (see [Check](#check)).
- `psy-ents art book --books <books.json> --scaffolds <book folder>
  [--batch <whole or clean batch>]... [--runs <folder>] [--draft] [--front
  2:right] [--back 1:left] [--clue <egg.svg>]`: makes the three PDFs (see
  [Book](#book)) in `target/psy-ents/books/<book>/`.

## Scaffold

The first step of [decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md).
It reads the book from `books.json` (the manuscript data) and one SVG per
spread from the drawing kit, `<kit>/NN-spread.svg`, and writes:

| File | What it is |
| --- | --- |
| `spread-NN.svg` | The layered SVG on the 21:9 paint canvas, the spread in the middle. Each layer is an Inkscape layer, so it can be opened and switched on and off. The sides are a mirror of the scene, so the model has something to carry on; a hidden `guides` layer marks the calm area and the fold. |
| `spread-NN.png` | The picture the model is sent: the painted layers on white, 3570 x 1530 by default. |
| `masks/spread-NN-<layer>.png` | One mask per layer: white where the layer draws, black elsewhere. |
| `scaffold.toml` | Every spread's files and hashes, each mask's coverage, the drift check, and which characters have no layer. |

Layers, bottom first:

| Layer | Where it comes from | Painted by the model |
| --- | --- | --- |
| `scene` | Everything the kit draws that has no tag | Yes |
| `figure:<name>` | One per character, tagged by the kit | Yes |
| `front` | Scenery in front of the characters (a backpack they ride in) | Yes |
| `diagram` | Zooms, lenses, arrows | Yes |
| `calm` | Where the verse goes, from the manuscript's "words:" note, by the same rule as the version 3 verse panel; drawn as a faint paper wash | Yes, kept quiet |
| `powers` | The magic mirror, star streams | No, put back as vector |
| `eggs` | The hidden things | No, put back as vector |
| `words` | The verse from the manuscript, science words orange, powers purple | No, always vector |

The kit tags what it draws with a `data-layer` attribute (`scene`,
`figure:<name>`, `front`, `diagram`, `calm`, `powers`, `eggs`, `words`);
the tag covers the element and everything in it. A group that holds more
than one layer is copied into each with its transform and filter.
Definitions move to one shared `<defs>`; anything outside the SVG namespace
is dropped.

Two checks are printed and kept in `scaffold.toml`:

- **Drift:** the layered file is rendered without the sides and the
  manuscript layers and compared with the kit's own picture. Above 0.2%
  of pixels, something in front was likely tagged into a layer that stacks
  behind (tag it `front`). Characters stack in the order the kit first
  draws them.
- **Missing figures:** characters the spread's staging note names, with no
  layer on the spread: the kit drew them untagged or not at all. The rest
  of the cast without a layer are listed as not on this spread, which is
  fine unless the note means them without their name ("the ents gasp").

The kit writes its side with `ONLY=svg`
([v3/tools](../v3/tools/README.md#layers-for-version-4)): the spreads and
`clue.svg`, the book step's `--clue`. Go Climbing is tagged; the other
books are in
[../issues/v4-art-tag-other-books.md](../issues/v4-art-tag-other-books.md).

## Batch

Decision 0002 has Jim press Generate and the pipeline do the rest. A batch
is one flow for one book:

| Flow | What each item uploads | References | Items |
| --- | --- | --- | --- |
| `cast` | The character cut out of the spread that shows the most of them, if any (needs `--books`) | None | One per character in the book's `cast` and `humans` |
| `whole` | The scaffold picture | Approved cast sheets of who is in it | One per spread |
| `scene` | The `scene`, `front` and `calm` layers, the rest white | None | One per spread |
| `figures` | The `figure:*` layers, the rest white | Cast sheets | Spreads with someone in them |
| `diagram` | The `diagram` layer, the rest white | None | Spreads with a diagram |
| `clean` | The stitched picture, `<--from>/spread-NN.png` | Cast sheets | One per spread |

Cast sheets are `<--cast>/<character>.png` (`miss-willow.png`); a
character without one is named in the output. Prompts are one line each,
keep the scaffold's poses and places, and never ask for painted words.

The batch folder, `<date>-<book>-<flow>/`, holds:

| File | What it is |
| --- | --- |
| `batch.md` | The page Jim follows: every item in order, its files and its prompt in a block to copy |
| `NN-<item>/upload.png` | The picture to upload first |
| `NN-<item>/ref-K-<name>.png` | The references to upload with it |
| `NN-<item>/prompt.txt` | The prompt, the same words as on the page |
| `batch.toml` | What each folder holds, for ingest |

A second batch of the same flow, book and date is refused, so a batch
that is waiting is never overwritten.

## Ingest

Jim downloads every picture he likes into one folder, with whatever names
the app gives and in any order; JPEG, PNG and WebP are read, so the Gemini
app's downloads work too. Each picture is matched to an item:

1. A file name holding an item's id (`spread-02`, `cast-pip`) wins.
2. Otherwise by layout: the picture and every uploaded picture are
   shrunk to 24 x 12 brightness, what all of the batch's pictures share
   is taken out, and the closest item is picked if it scores at least
   0.3 and beats the next by 0.1. Shapes may differ (Flow answered 16:9
   in the pilot), so the best of stretching and cutting the middle
   counts. A lone item instead needs a plain likeness of 0.5.
3. Anything else goes to `results/unsure/` with its two closest items;
   rename it in the downloads to hold its item's id and ingest again.

Each match is copied to `results/<item>/try-N.<ext>`, and
`results/<item>/side-by-side.png` puts the upload beside every try. The run
record fills the item's waiting try, then adds more tries beside it, and
skips a picture it has already recorded, so ingesting the same folder
twice changes nothing. `--app gemini` records a Flow batch run in the
Gemini app.

Tried on the pilot: Jim's four Flow pictures of Go Climbing spread 2 (A,
B, C and C with words) all matched spread 2 out of the version 2 book's
12 spreads (scores 0.36 to 0.48, next best about 0.2), and the Meet the
Psy-Ents page matched nothing.

## Stitch

The Pieces recipe ([decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md)
point 2) paints the plate (`scene` flow), the figures and the diagram
insets apart. Once their batches are ingested, `psy-ents art stitch` puts
each spread back together:

1. **Back on the canvas.** Each piece's chosen try (the one
   `--pick <flow>:<spread>=<try>` names, else with `--runs` the one the
   review passed, else the latest; every round of a batch counts) is laid back on the 21:9 paint
   canvas, by whichever reading matches its upload's layout better:
   stretched (the app squeezed the whole upload into its shape) or in the
   middle (it painted only the middle; the edges become gaps, white paper,
   for the clean pass to fill). On Jim's pilot pictures, Flow's 16:9
   answers read best stretched (layout 0.91 to 0.93).
2. **Through the masks**, bottom first: the plate everywhere, the figures
   through every `figure:*` mask, the `front` scenery from the plate on
   top of them, then the diagram through its mask. A spread with a figure
   or diagram layer needs that batch, and that batch needs a try for it.
3. **Eggs on top**, rendered alone from the layered scaffold SVG, as the
   kit drew them: the model never paints them.
4. **Seams**: every pixel within 24 pixels of a place where two pieces
   meet.

The output folder holds `spread-NN.png` (what the clean flow uploads),
`seams/spread-NN.png` and `stitch.toml`: each spread's pieces (flow, the
layers it shows through, try, hash, placement and layout score), the
share of the canvas in the seams and in gaps, and whether eggs went on
top.

The clean batch keeps the seams beside it in `seams/`, outside the item
folders so they are never uploaded. When a clean try is ingested, it is
laid back on the canvas and compared with the stitched spread on small
copies (360 pixels tall): the share of pixels where a channel moved by
more than 40, away from the seams, goes into the try's
`changed_outside_seams` in the run record, and the share on the seams is
printed. The [check step](#check) holds it to a limit once one is set. For
scale: by this measure Jim's pilot "light cleanup" (A)
changed 40% of spread 2, mostly a new sky with clouds and a retoned
foreground, against 54% and 68% for the two full repaints.

## Check

`psy-ents art check` is the loop of
[decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md) point 3. Run
it after ingest, review, run it again, and with `--next` it makes the next
batch:

```mermaid
flowchart LR
  accTitle: The check loop
  accDescr: Ingested pictures go through the code checks, then the agent's review; what fails goes into the next batch until it is out of tries and goes to Jim.
  I[Ingested tries] --> C{Code checks}
  C -- fail --> N[Next batch, with what was wrong]
  C -- pass --> R{Agent's review}
  R -- fail --> N
  R -- needs-clean --> K[Clean batch]
  R -- pass --> P[paint/]
  N -- out of tries --> J[Jim, tries side by side]
```

It writes a folder beside the batches, `<date>-<book>-<flow>-check/`:

| File | What it is |
| --- | --- |
| `contact-sheet.png` | Every spread, framed by where it stands: green passed, blue needs a clean pass, yellow to review, gray waiting, red failed |
| `review.md` | Each unsettled picture with what was measured and a checklist from the manuscript and the cast notes |
| `review.toml` | The verdicts. The agent sets `verdict` (`pass`, `fail`, `needs-clean` in the whole flow, `refused` for a try with no picture) and `note`, then runs the same command again. A code check that is plainly wrong is overturned with `pass`. |
| `paint/` | Every passed picture on the paint canvas, for the next step; for the cast flow, sheets named for `art batch --cast` |
| `for-jim/` | For an item out of tries: its upload and every try side by side |

The code checks, with their limits in
[../v4/pipeline.toml](../v4/pipeline.toml) (`[check]`):

| Check | Flows | Fails when |
| --- | --- | --- |
| Size | All | The shorter side is under `min_side` pixels |
| Shape | All but cast | It is `max_squeeze` times wider or narrower than its upload |
| Layout | All but cast | Its layout is less alike its upload's than `min_layout`; whole and clean must also be painted edge to edge |
| Calm area | Whole, scene, clean | More than `max_calm_detail` of it has detail, leaving out what the scaffold itself drew there |
| Figures in place | Whole, figures, clean (and the inset, for diagram) | A figure's patch of the upload isn't found (`min_match`) within `max_shift` of its place |
| Outside the masks | Figures, diagram | More than `max_outside` of the canvas is painted away from the masks |
| Eggs | Clean, of a stitched spread | Never: an egg that isn't found is put back on top from the upload |
| Cleanup drift | Clean | More than `max_clean_change` changed away from the seams. **Not set yet**: it is shown but fails nothing until the first real clean batch sets it. |

`--next` makes nothing while a picture is still to review. It writes
`<date>-<book>-<flow>-2` (then `-3`) with only the items whose every try
failed: the same upload and references, and the first prompt plus what was
wrong. A refusal sends the same words again. In the whole flow, what the
review marked `needs-clean` goes into a clean batch, and since nothing was
stitched its drift is measured over the whole picture. `tries` counts
batches, not pictures: Flow gives several pictures for one upload, and the
upload is what costs Jim time.

The limits come from Jim's pilot on Go Climbing spread 2, with the figures
masked by hand:

| Pilot picture | Calm area detail | Figures found | Verdict |
| --- | --- | --- | --- |
| A, light cleanup | 1.9% | 0.24 to 0.60 | Fails: everyone stands lower than the layout |
| B, full repaint | 0.0% | 0.59 to 0.76 | Passes. The rope it made up to the kite is for the review to catch |
| C, repaint with cast | 0.0% | 0.61 to 0.78 | Passes |
| C with the words set on it | 26.3% | 0.58 to 0.74 | Fails: words in the calm area, and cut to 2:1, so read as only the middle |

No real figures, diagram or clean batch has been through it yet, so
`max_outside` and the egg match are first guesses for the pilot book to
correct.

## Book

`psy-ents art book` takes the pictures the review passed (`paint/` of each
`--batch`'s check folder), lays the vector layers over them and writes:

| File | What it is |
| --- | --- |
| `<book>.pdf` | One 6.75 inch page a sheet for a printer, with 1/8 inch bleed and the trim marked in the file |
| `<book>-spreads.pdf` | Two pages side by side, to read on a screen and review |
| `<book>-booklet.pdf` | Letter paper: print two-sided, flip on the short edge, fold and staple |
| `book.toml` | Each spread's batch, try and hash, and each PDF's hash |

The pages are the version 3 books': front cover, two pages a spread, Meet
the Psy-Ents, More adventures, back cover. The same inputs give the same
bytes.

- **Which picture:** when two batches passed the same spread, the later
  `--batch` wins, so name the clean batch after the whole one. A spread
  with none stops the build. With `--draft` the scaffold's picture stands
  in and the book is named `<book>-draft`.
- **Vector on top:** the words are text in the built-in font, never
  painted. The scaffold's `powers` and `eggs` layers go on as vector too,
  unless they use an SVG filter, which a PDF can't hold: then the spread's
  overlay becomes one 300 dpi picture with a clear background.
- **Covers:** a page of a spread (`2:right`) or a picture file. They have
  no scaffold of their own yet
  ([../issues/v4-art-painted-covers.md](../issues/v4-art-painted-covers.md)).
- **Portraits** on the Meet page are cut from the painted spreads, where
  each psy-ent shows largest and clear of the words.
- `--clue` is a small drawing of one hidden thing for the Meet page; the
  output says when there is none.

A draft of Go Climbing, all 12 spreads, takes about 12 seconds and 13 MB a
PDF. The PDFs stay out of git until a book is approved, then go to Git LFS
([big files](../../standards/docs/big-files.md)).

## Run record

```toml
book = "go-climbing"
date = "2026-12-22"

[[item]]
id = "spread-02"
flow = "whole"
prompt = "..."

[[item.inputs]]
path = "scaffold/spread-02.png"
sha256 = "..."

[[item.try]]
number = 1
seat = "fake"
verdict = "unchecked"   # waiting, unchecked, pass, needs-clean, fail or refused
result_sha256 = "..."
changed_outside_seams = 0.012   # clean tries only
```

A refusal counts as a failed try, and its reason is kept in `note`, as is
what a check or the review found wrong.
