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
| [src/record.rs](src/record.rs) | The run record (point 7): `runs/<date>-<book>/run.toml` with every item's flow, prompt, input hashes and each try's seat, verdict and result hash. |
| [src/scaffold/](src/scaffold/) | The scaffold step: read `books.json` and the kit's SVG, split it into layers, compose the layered 21:9 SVG, render the picture and masks (resvg). |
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

Batch, ingest, stitch, check and book come next, one per
`v4-art-*` to-do in [../issues/](../issues/).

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
  behind (tag it `front`).
- **Missing figures:** characters named in the book's `cast` and `humans`
  with no layer on the spread. Not always wrong: not everyone is in every
  spread.

The kit doesn't save SVGs or tag layers yet:
[../issues/v4-art-kit-tags-layers.md](../issues/v4-art-kit-tags-layers.md).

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
verdict = "unchecked"   # waiting, unchecked, pass, fail or refused
result_sha256 = "..."
```

A refusal counts as a failed try, and its reason is kept in `note`.
