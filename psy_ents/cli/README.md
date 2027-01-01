# psy_ents/cli

`psy-ents` (package `psy_ents_cli`): the Psy-Ents admin CLI. It is the
Rust pipeline that builds the version 4 picture books around Flow
([decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md)): it
prepares each batch of uploads and prompts, Jim runs them in Flow with
his Google AI Pro plan ([his steps](../docs/runbooks/first-flow-session.md)), and the CLI takes the pictures back, checks them,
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
| [src/scaffold/](src/scaffold/) | The scaffold step: read `books.json` and the kit's SVG, split it into layers, compose the layered 16:9 SVG, render the picture and masks (resvg). |
| [src/batch.rs](src/batch.rs) | The batch step: which layers each flow uploads, and the prompts. |
| [src/cast_sheet.rs](src/cast_sheet.rs) | Several cast sheets on one picture, so a page needs two uploads. |
| [src/key.rs](src/key.rs) | The key to a whole batch: every upload small, with its name under it. |
| [src/batch_page.rs](src/batch_page.rs), [batch_page.html](src/batch_page.html) | The page Jim works from: one file with every picture and prompt inside, and buttons to save and copy them. |
| [src/ingest.rs](src/ingest.rs) | The ingest step: match a returned picture to its item by layout, and the side-by-side sheet of tries. |
| [src/stitch.rs](src/stitch.rs) | The stitch step: lay a returned picture back on the paint canvas, composite pieces through masks, find the seams, and measure how much a clean pass changed away from them. |
| [src/pose.rs](src/pose.rs) | One character alone, whole and large on white, for a cast sheet's upload. |
| [src/check.rs](src/check.rs), [src/locate.rs](src/locate.rs) | The code checks on a returned picture, and finding a figure or egg of the upload in it. |
| [src/review.rs](src/review.rs), [src/contact.rs](src/contact.rs) | The review: the checklist, the verdict file, where each item stands, the next try's prompt; and the contact sheet. |
| [src/bind/](src/bind/) | The book step: verse panels, covers and end pages as vector, the arrows, powers and eggs taken from the scaffold, the three page orders, and the PDFs (krilla). |
| [fonts/](fonts/) | Fredoka Medium and Bold ([license](fonts/Fredoka-OFL.txt)), built into the CLI so every step draws and measures the same letters on any machine. |
| [src/commands/](src/commands/) | The command line, one module per subcommand. |

## Commands

- `psy-ents art scaffold --books <books.json> --book <slug> --kit <folder>
  [--pages 2,5,front,back] [--fonts <folder>]`: builds the scaffolds (see
  [Scaffold](#scaffold)) into `target/psy-ents/scaffolds/<book>/`.
- `psy-ents art fake --book <slug> --date <YYYY-MM-DD> [--flow whole]
  <picture.png>...`: sends each picture through the fake seat, writes the
  tinted results to `target/psy-ents/pictures/` and the run record to
  `target/psy-ents/runs/`. A dry run of the plumbing; it never writes into
  `psy_ents/v4/`.
- `psy-ents art batch --flow <flow> --scaffolds <book folder> --date
  <YYYY-MM-DD> --runs <folder> [--pages 2,5,front] [--books <books.json>] [--cast <folder>]
  [--from <folder>] [--app flow|gemini]`: makes a batch for Jim (see
  [Batch](#batch)) in `target/psy-ents/batches/` and notes each item as
  waiting in the run record under `--runs` (`../v4/runs` for a real run,
  committed; decision 0002 point 7).
- `psy-ents art together --batch <batch> --batch <batch> --out <folder>`: one
  upload and one prompt for several books' batches, so many books take one
  Flow session. Names start with `book-NN-`, with a key for every 16
  pictures. Run ingest on each book's own batch with the same downloads: it
  keeps only that book's pictures.
- `psy-ents art ingest --batch <batch folder> --runs <folder> [--app
  flow|gemini] <downloads folder>`: matches the downloaded pictures to their items
  (see [Ingest](#ingest)) and records each as a try. For a clean batch it
  also measures each try against the stitched spread's seams.
- `psy-ents art stitch --scaffolds <book folder> --plate <scene batch>
  [--figures <figures batch>] [--diagram <diagram batch>] [--pages 2,front]
  [--pick figures:2=3] [--runs <folder>]`: puts a Pieces page back together (see
  [Stitch](#stitch)) into `target/psy-ents/stitched/<book>/`, ready for
  `psy-ents art batch --flow clean --from <that folder>`.
- `psy-ents art check --batch <batch folder> --scaffolds <book folder>
  --runs <folder> [--books <books.json>] [--settings ../v4/pipeline.toml]
  [--next]`: checks what came back, takes the review's verdicts and makes
  the next batch (see [Check](#check)).
- `psy-ents art book --books <books.json> --scaffolds <book folder>
  [--batch <whole or clean batch>]... [--runs <folder>] [--draft]
  [--front 2:right] [--back 1:left]`: makes the three PDFs (see
  [Book](#book)) in `target/psy-ents/books/<book>/`.

## Scaffold

The first step of [decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md).
It reads the book from `books.json` (the manuscript data) and one SVG per
page from the drawing kit, and writes the files below. A page is a spread
(`<kit>/NN-spread.svg`, id `spread-NN`) or a cover (`00-front-cover.svg`
and `13-back-cover.svg`, ids `cover-front` and `cover-back`; `front` and
`back` in `--pages`). A cover sits on the same 16:9 canvas, its square in the
middle, so Jim changes no setting in Flow between pages.

| File | What it is |
| --- | --- |
| `<page>.svg` | The layered SVG on the 16:9 paint canvas, the shape Flow answers in, with the page in the middle. Each layer is an Inkscape layer, so it can be opened and switched on and off. What is left over is filled from the scene so the model has something to carry on: a cover's sides are a mirror of it, a spread's thin strips above and below its edge pulled out; a hidden `guides` layer marks the calm area and the fold. |
| `<page>.png` | The picture the model is sent: the painted layers on white, 2720 x 1530 by default. |
| `masks/<page>-<layer>.png` | One mask per layer: white where the layer draws, black elsewhere. |
| `scaffold.toml` | Every page's files and hashes, each mask's coverage, the drift check, and which characters have no layer. |

Layers, bottom first:

| Layer | Where it comes from | Painted by the model |
| --- | --- | --- |
| `scene` | Everything the kit draws that has no tag | Yes |
| `figure:<name>` | One per character, tagged by the kit | Yes |
| `front` | Scenery in front of the characters (a backpack they ride in) | Yes |
| `diagram` | Zooms, lenses, gauges, and any arrows inside them | Yes |
| `arrows` | The arrows that teach, outside any inset (gravity's pull) | No, put back as vector: the model rubs arrows out |
| `calm` | Where the verse goes, from the manuscript's "words:" note, by the same rule as the version 3 verse panel; on a cover, where the title or the word list goes. Drawn as a faint paper wash | Yes, kept quiet |
| `powers` | The magic mirror, star streams | No, put back as vector |
| `eggs` | The hidden things | No, put back as vector |
| `words` | The verse from the manuscript, science words orange, powers purple; none on a cover, whose words the book step sets | No, always vector |

The kit tags what it draws with a `data-layer` attribute (`scene`,
`figure:<name>`, `front`, `diagram`, `calm`, `arrows`, `powers`, `eggs`, `words`);
the tag covers the element and everything in it. A group that holds more
than one layer is copied into each with its transform and filter.
Definitions move to one shared `<defs>`; anything outside the SVG namespace
is dropped.

Two checks are printed and kept in `scaffold.toml`:

- **Drift:** the layered file is rendered without the filled parts and the
  manuscript layers and compared with the kit's own picture. Above 0.2%
  of pixels, something in front was likely tagged into a layer that stacks
  behind (tag it `front`). Characters stack in the order the kit first
  draws them.
- **Missing figures:** characters the spread's staging note names, with no
  layer on the spread: the kit drew them untagged or not at all. The rest
  of the cast without a layer are listed as not on this spread, which is
  fine unless the note means them without their name ("the ents gasp").

The kit writes its side with `ONLY=svg`
([v3/tools](../v3/tools/README.md#layers-for-version-4)): the spreads, the
two covers. All 20 books are tagged. Redrawn on
2027-01-01, 25 of the 280 pages print the drift check (0.2% to 1.2%) and 6
the missing figures one. None of that stopped a painted page from passing
its review.

## Batch

Decision 0002 has Jim press Generate and the pipeline do the rest. A batch
is one flow for one book:

| Flow | What each item uploads | References | Items |
| --- | --- | --- | --- |
| `cast` | The character alone on white, whole and large, from the page that shows them best (needs `--books`) | None | One per character in the book's `cast` and `humans` |
| `whole` | The scaffold picture | Approved cast sheets of who is in it | One per page |
| `scene` | The `scene`, `front` and `calm` layers, the rest white | None | One per page |
| `figures` | The `figure:*` layers, the rest white | Cast sheets | Pages with someone in them |
| `diagram` | The `diagram` layer, the rest white | None | Pages with a diagram |
| `clean` | The stitched picture, `<--from>/<page>.png` | Cast sheets | One per page |

Cast sheets are `<--cast>/<character>.png` (`miss-willow.png`), or
`<--cast>/<book>/<character>.png` for a book's own people, which goes first:
five books have a Dad. The approved ones are in
[../v4/cast/](../v4/cast/README.md). A character without
one is named in the output; the cast flow asks for those alone, or only for `--who maple,dad`. `--pose lin=spread-02` picks the page a character's drawing is taken from. `--note ben="Ben's helmet has
no brim."` adds a sentence to that character's sheet and every page they are
on, for something a sheet got wrong or a drawing can't show. With a page's
name (`--note spread-07="Sam swims on his front."`) it is said there only. Prompts are one line each,
keep the scaffold's poses and places, and never ask for painted words.

The batch folder, `<date>-<book>-<flow>/`, holds:

| File | What it is |
| --- | --- |
| `upload/`, `prompt-for-all.txt` | Whole and cast flows: what Jim gets, the folder as one zip. It has every page (`spread-02.jpg`) and character sheet (`character-ben.jpg`), or for the cast flow every character's drawing (`cast-ben.jpg`), once, at full size, and `key.jpg`, all of them small with their names, since the Agent sees only an ID for each. The one prompt calls them by those names, for Flow's Agent to work through |
| `batch.html` | One item at a time, for when the one prompt doesn't work. He opens it in a browser: every item in order, with buttons to save its pictures and copy its prompt. The pictures inside are JPEG copies, so a whole book is about 30 MB, not over 100 |
| `NN-<item>/upload.png` | The picture to upload first |
| `NN-<item>/ref-1-<names>.png` | The cast sheets of who is on the page, on one picture, two across: Flow takes only 4 pictures in a prompt, so each item is at most 2 uploads |
| `sheets/` | Each character's sheet, and the joined ones |
| `NN-<item>/prompt.txt` | The prompt, the same words as on the page |
| `batch.toml` | What each folder holds, for ingest |

A second batch of the same flow, book and date is refused, so a batch
that is waiting is never overwritten.

## Ingest

The folder is Flow's whole project, unzipped, or any pictures Jim sent, with
whatever names the app gives and in any order. Folders inside it are read
too, and in the whole flow a copy of what was uploaded is skipped; JPEG, PNG and WebP are read, so the Gemini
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

Cast sheets are matched by name only, by the item's id or the character in
the name Flow gives (`Character_sheet_for_Twig_523e7cff.jpg`): they are new
layouts, so their looks can't tell.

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
   review passed, else the latest; every round of a batch counts) is laid back on the
   16:9 paint canvas, by whichever reading matches its upload's layout better:
   stretched (the app squeezed the whole upload into its shape) or in the
   middle (it painted only the middle; the edges become gaps, white paper,
   for the clean pass to fill). Flow answers in 16:9, the canvas's own
   shape, so its pictures fit as they are.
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
| `contact-sheet.png` | Every page, framed by where it stands: green passed, blue needs a clean pass, yellow to review, gray waiting, red failed |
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
wrong. In the whole flow the upload is the drawing as the scaffold folder has
it now, so when our own drawing was at fault, fix it and scaffold the page
again first. A refusal sends the same words again. In the whole flow, what the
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

The first whole book (run `2026-12-24-01-go-climbing`) moved `max_calm_detail`
from 10% to 15%: pages that were good by eye measured up to 13.7%, all bark
and rock texture that the verse panel covers.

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
| `book.toml` | Each page's batch, try and hash, and each PDF's hash |

The pages are the version 3 books': front cover, two pages a spread, Meet
the Psy-Ents, More adventures, back cover. The same inputs give the same
bytes.

- **Which picture:** when two batches passed the same spread, the later
  `--batch` wins, so name the clean batch after the whole one. A spread
  with none stops the build. With `--draft` the scaffold's picture stands
  in and the book is named `<book>-draft`.
- **Vector on top:** the words are text in the built-in font, never
  painted. The scaffold's `arrows`, `powers` and `eggs` layers go on as vector too,
  unless they use an SVG filter, which a PDF can't hold: then the spread's
  overlay becomes one 300 dpi picture with a clear background.
- **Covers:** the middle square of the passed `cover-front` and
  `cover-back` pictures, with the title, badge and word list set on top.
  `--front` and `--back` put something else there: a page of a spread
  (`2:right`) or a picture file.
- **Portraits** on the Meet page are cut from the painted spreads, where
  each psy-ent shows largest and clear of the words.
- **The clue:** the back cover ends with the book's `hint`, one line about
  one hidden thing. The hidden things themselves are never on the covers or
  the pages after the story (Jim, 2026-12-24).
- **Copyright:** the More adventures page ends with the
  [shared copyright line](../../standards/docs/copyright.md) and the year
  the book is made. `--year 2026` keeps the year of a book made earlier.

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
