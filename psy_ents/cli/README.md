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
| [src/commands/](src/commands/) | The command line, one module per subcommand. |

## Commands

- `psy-ents art fake --book <slug> --date <YYYY-MM-DD> [--flow whole]
  <picture.png>...`: sends each picture through the fake seat, writes the
  tinted results to `target/psy-ents/pictures/` and the run record to
  `target/psy-ents/runs/`. A dry run of the plumbing; it never writes into
  `psy_ents/v4/`.

Scaffold, batch, ingest, stitch, check and book come next, one per
`v4-art-*` to-do in [../issues/](../issues/).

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
