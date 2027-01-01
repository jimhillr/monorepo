# 0002. Version 4 art: a Rust pipeline around Flow, with Jim running each batch of pictures

- Status: Accepted (Jim, 2026-12-22 20:16 UTC: "approved the manual
  process per book.")
- Date: 2026-12-22
- Deciders: Jim
- Number: project-local (psy_ents). Decision
  [0001](0001-picture-book-series.md) is the picture book series.
- Asked by: Jim, 2026-12-22: "Let's just use our current art strategy for
  v3, but begin working on an automated method for having you call out to
  flow, in parallel, for v4. I used flow with nano banana for the AI art
  test. I think we may even want to have multiple iteration flows, where
  we iterate on the cast, the diagrams, text, etc.. and then build a
  pipeline to stitch them all together and a final pass to clean up any
  harsh lines are errors. So the goal is to have a software pipeline that
  builds the book from our md files and vector graphics by passing various
  pieces through nano banana stiching them and passing it again and so on
  until we are happy with the result and our pipeline." Then, on how the
  pipeline reaches the model: "I have a google AI Pro subscription. I
  don't want to use anything beyond that. I don't really want to set up a
  google cloud project account."
- To-dos: the `v4-art-*` issue files in [../../issues/](../../issues/),
  epic `Version 4 art pipeline`.
- Leaves alone: version 3, which keeps the code-drawn art.

## Context

Versions 1 to 3 draw every picture with a code kit (SVG, rendered by a
browser). On 2026-12-22 Jim ran a pilot by hand in Flow with Nano Banana
on spread 2 of Go Climbing, three ways:

- **A, light cleanup** of the version 2 picture: changed little.
- **B, full repaint** with the picture as layout: looked the most
  painted, but invented a rope up to the kite and dropped Miss Willow's
  glasses.
- **C, repaint with a cast sheet** attached as a reference: kept the
  characters and the rope right. The best result.

What the pilot taught us: the model keeps the scaffold's poses and
places exactly, removes arrows and labels when it repaints, keeps a
small otter, and returns 2720 x 1530 (16:9) while our spread is two
square pages (2:1). Words painted by a model can't be trusted to spell a
science word right, so words stay vector.

A full version is about 20 books of about 15 pictures (12 spreads,
covers and the Meet the Psy-Ents page), about 300 pictures.

### Why a person runs the model

- Jim uses only his Google AI Pro subscription: no Google Cloud project
  and nothing billed beyond it.
- That rules out the Gemini API and Vertex AI. Both bill each call to a
  Google Cloud project, which the subscription does not include.
- Google publishes no API for Flow. The services that drive Flow from code
  sign in to a person's Google account, which would act as Jim (he never
  allows that) and likely breaks Google's terms (Jim, 2026-12-12: never
  pick an option that breaks a vendor's terms).

So the pipeline does everything except press Generate: it prepares each
batch of uploads and prompts, Jim runs them in Flow, and the pipeline
takes the pictures back, checks them, stitches them and builds the book.

## Decision

### 1. One Rust admin CLI drives every step

`psy_ents/cli` (binary `psy-ents`, the project's one admin CLI under
"Admin CLIs" in [standards/docs/rust.md](../../../standards/docs/rust.md#admin-clis))
runs the pipeline as subcommands, each reading and writing files:

```mermaid
flowchart LR
  accTitle: Version 4 art pipeline
  accDescr: Manuscripts and vector scaffolds become batches of uploads and prompts; Jim runs each batch in Flow; the pipeline takes the pictures back, stitches, checks and loops, then adds the vector layers and builds the book.
  M[Manuscript md + books.json] --> S[Scaffold: layered SVG per spread]
  S --> B[Batch: uploads + prompts]
  B --> J[Jim runs the batch in Flow]
  J --> I[Ingest: match each picture to its item]
  I --> X[Stitch in code]
  X --> V{Checks + review}
  V -- fail --> B
  V -- cleanup needed --> B
  V -- pass --> L[Add arrows, eggs, powers, words as vector]
  L --> P[Book PDFs]
```

| Step | Command | In | Out |
| --- | --- | --- | --- |
| Scaffold | `psy-ents art scaffold` | manuscript (`books.json`, staging notes) and the drawing kit's SVG | one SVG per spread with named layers: `scene`, one layer per character, `diagram`, `calm` (where the verse goes), `arrows`, `eggs`, `powers`, `words`, plus masks |
| Batch | `psy-ents art batch --flow cast\|whole\|scene\|figures\|diagram\|clean` | scaffolds, approved cast sheets, earlier results | a numbered folder per item (the picture to upload, the reference pictures, the prompt to paste) and one page listing them in order |
| Ingest | `psy-ents art ingest <folder>` | the pictures Jim downloaded from Flow, in any order and with any names | each picture matched to its item by comparing it with the item's scaffold (the model keeps the layout, so the match is clear); tries kept side by side |
| Stitch | `psy-ents art stitch` | plate, figures, insets, masks | one paint layer per spread |
| Check | `psy-ents art check` | every result and its scaffold | a verdict per item, a contact sheet per book, and the next batch: only what failed or still needs a pass |
| Book | `psy-ents art book` | final paint layers | spreads with the arrow, egg, power and words layers in vector, then the PDFs |

The flows are the iteration loops Jim named:

- **Cast:** one sheet per character (front, side, three poses), approved
  once and attached as a reference to every later item.
- **Whole, scene, figures, diagram:** the painting passes (point 2).
- **Clean:** the stitched picture goes back once more to fix seams,
  harsh lines and mistakes and change nothing else.
- **Text:** read here as the words layer. Its placement iterates in code
  (where the calm area is, how big), and words are never painted by the
  model. Cover title lettering may get its own painted flow later if Jim
  wants it.

### 2. Two recipes, compared on one book

- **Whole:** pilot C as a pipeline step. The whole scaffold and the cast
  sheets go in one upload, then a cleanup pass only where checks ask for
  one.
- **Pieces:** scene, figures and diagrams painted apart and stitched,
  then the cleanup pass, which hides the seams.

Because every upload is Jim's time, Whole is the default: about 15
uploads a book plus reruns. Pieces is used for a spread that Whole keeps
getting wrong, so one bad figure can be repainted alone. The first book
is built both ways and Jim picks. The recipe is a setting per spread.

Outcome, 2027-01-01: Whole painted 276 of the 280 pages of the 20 books,
and the last 4 are being painted again. Go Climbing was never built as
Pieces, and no clean pass was run.

### 3. Checks and the loop

- **Code checks** on every result: size and shape; the calm area stays
  low in detail; every egg is still found at its place after cleanup (or
  is put back on top); figures stay inside their masks (an edge overlap
  score against the scaffold); cleanup changed little outside the seams.
- **Review:** an agent looks at each spread against a checklist from the
  manuscript and cast notes (who is there, right count of fingers and
  limbs, glasses, ropes, no painted text, nothing scary) and writes a
  verdict into the run record. A spread that fails goes into the next
  batch with a note on what was wrong; after 3 tries it goes to Jim with
  the tries side by side.
- **Jim approves each book** from its contact sheet. Approved paint
  layers and cast sheets are kept; a later run repaints only what
  changed.

### 4. Shape: paint wide, crop to the spread

Flow answers in fixed shapes, 16:9 the widest that worked: a 21:9 upload
came back squeezed into 16:9 and made everyone too wide (2026-12-24). The
pipeline sends the scaffold on a 16:9 canvas with the spread in the middle
and crops to 2:1 with bleed, so nothing that matters sits near a cut.

### 5. One port, so a seat can change later

Batch and ingest sit behind an `ImageSeat` trait: an item (prompt,
reference pictures, picture to edit, shape) goes out, a picture comes
back. Today's seat hands the item to a person. A seat that calls a model
by itself can be added later without changing the other steps; that would
be a new decision with its own cost, since Jim wants nothing beyond his
subscription.

| Seat | How | State | Money |
| --- | --- | --- | --- |
| SaaS A | Flow with Nano Banana, run by Jim | `designed` | $0 beyond Jim's Google AI Pro plan |
| SaaS B | The Gemini app with the same model, run by Jim, for when Flow is down or its monthly allowance runs out | `named` | $0 beyond the same plan |
| Self-hosted | An open-weight editing model with Apache 2.0 weights (FLUX.2 klein 4B or Qwen-Image-Edit 2511) on a rented GPU, called by the pipeline itself | `named`, off | GPU hours; needs Jim's OK |

A fake seat that tints its input is used by the tests, so CI never needs
a person or a model.

### 6. No keys, no accounts for agents

The pipeline holds no Google credential and never signs in anywhere.
Pictures move as files: Jim downloads each batch (from this project's
shared files today), runs it in Flow, and drops the results back. Only our
own drawings go to Flow: no photos and nothing about a real person.

### 7. Files and where they live

- The pipeline's code and settings are ordinary files under
  `psy_ents/cli/` and `psy_ents/v4/pipeline.toml`.
- Each run writes `psy_ents/v4/runs/<date>-<book>/run.toml`: every item's
  flow, prompt, input and result hashes, try count and verdict. Small
  text, committed, so a picture can be traced to how it was made.
- Approved cast sheets, paint layers and PDFs are big files, kept in Git
  LFS on our own store
  ([forge decision 0021, PR 1901](https://github.com/jimhillr/monorepo/pull/1901)).
  Batches and tries that weren't picked stay outside git.

## Options considered

| Option | Jim's time per version | Money | Notes |
| --- | --- | --- | --- |
| A. **Pipeline around Flow, Jim runs each batch (chosen)** | About 20 batches of about 15 to 25 uploads, plus approving each book | $0 beyond AI Pro | Uses only his subscription |
| B. Drive Flow through a third-party service signed in as Jim | Minutes | Service fee on top | Acts as Jim and likely breaks Google's terms: ruled out |
| C. Gemini API or Vertex AI from the pipeline | Approving books | About $150 to $300 a version, billed to a Google Cloud project | Jim doesn't want a Cloud project or anything beyond AI Pro |
| D. A model on Cloudflare Workers AI or a rented GPU | Approving books | Pay per picture or GPU hour | Not the model the pilot proved; kept as the self-hosted seat |

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (one series, one book at a time) | $0 beyond Jim's Google AI Pro plan | Flow's monthly allowance on AI Pro (to measure in the first book); then Jim's time, about 30 to 60 minutes a book | Build: about 5 to 7 thread-days over the to-dos. Each book: one short thread to make the batch, review and stitch |
| 5x (five series or five times the runs) | $0 | Flow's allowance runs out; books queue across months | Review grows with books; code checks carry most of it |
| 100x | $0 cannot hold: a seat that calls a model by itself (a new decision) | Jim's time | Review must be mostly code checks |

## Downsides

- Every picture costs Jim time. The pipeline keeps batches short, only
  resends what failed, and makes each upload one copy and one paste.
- Flow's allowance on AI Pro may not cover a full version in a month;
  the first book measures it.
- Pictures made mostly by a model may not be covered by copyright the
  way the words and layout are, and book stores may ask that AI-made art
  be disclosed. Settle both before selling a book (a to-do).
- Nano Banana marks its output with an invisible SynthID watermark. That
  is fine for us, and we keep it.
- The model refuses some prompts, especially ones with children. A
  refusal counts as a failed try; we never word prompts to get around a
  safety filter.
- Stitched pieces can look pasted even after cleanup. The first book
  compares Whole and Pieces before we commit to either.
