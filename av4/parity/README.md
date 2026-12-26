# av4_parity

The side-by-side test suite. It plays one plan of made-up input on AV4
release 5.12.8 and on version 6, and lists what each showed and saved
that the other did not. The design is
[decision 0003](../docs/decisions/0003-side-by-side-test-suite.md); the
differences that are meant are in
[parity differences](../docs/parity-differences.md).

It is a test tool. It is not part of the app customers install.

```bash
cargo run -p av4_parity -- plan 2026 plan.jsonl          # a short plan for seed 2026
cargo run -p av4_parity -- plan 2026 plan.jsonl --full   # about ten hours a program: 17,700 steps, 94 database copies
cargo run -p av4_parity -- plan 2026 plan.jsonl --hours 10 --seconds-a-step 1.2   # sized from a measured run
cargo run -p av4_parity -- rehearse plan.jsonl results   # play it with no program
cargo run -p av4_parity -- compare old-results new-results report.md pictures.html
cargo run -p av4_parity -- shrink plan.jsonl 9000 short.jsonl   # what step 9000's difference depends on
```

`compare` ends with status 1 when anything differs.

A plan is sized by how long it may run (Jim, 2026-12-25: a run can take
as long as ten hours). `--full` assumes two seconds a step. Every run
writes what a step really took into its `run.json` (`seconds_a_step`),
so a short first run gives the number for `--seconds-a-step`, and the
real plan then fills the hours it is given. More hours are more rounds:
more data, more presses of everything, and a database copy each round.

On Windows there are two more, which start the real program. **Neither
has been run yet**: they were written where the demo cannot run.

```bash
av4-parity map AV4.exe map-folder                      # write down every window as it is
av4-parity run AV4.exe new.av4db plan.jsonl results    # play a plan on the program
```

## The first run on Windows

Not tried yet; these are the steps the first try will follow, and the
first try will correct them. A built `av4-parity.exe` for Jim is its own
[to-do](../issues/parity-package-for-jim.md); until then it is built on
the Windows computer with `cargo build -p av4_parity --release`.

1. Install the 5.12.8 demo. Start it once by hand, make a new, empty
   database in a folder made for the test, and exit. Never point a test
   at a real database.
2. `av4-parity map "C:\path\to\AV4.exe" map`. The program starts, each
   window opens and closes by itself, and the `map` folder gets one
   `.json` and one `.png` a window. Send the folder back: it holds the
   program's own windows and no data.
3. `av4-parity plan 2026 plan.jsonl`, then
   `av4-parity run "C:\path\to\AV4.exe" test.av4db plan.jsonl results-1`.
   Leave the mouse and keyboard alone while it runs. Do it twice
   (`results-2`) and send both folders: comparing the two shows what
   differs with no port involved.

To stop a run, close the program; the run ends at its next step and
keeps what it had.

## What works today

Making a plan, playing it on a stand-in, and comparing two results
folders, the database copies included. The driver for release 5.12.8 on
Windows is written and builds, and waits for its first run; data steps
and version 6 are not driven yet. See the `parity-*` to-dos in
[`../issues/`](../issues/).

## How it is split

| File | What it holds |
| --- | --- |
| `src/rng.rs` | The suite's own random numbers, so a seed gives the same plan everywhere |
| `src/made_up.rs` | Made-up customers, products, order lines and amounts |
| `src/screens.rs` | Every window of 5.12.8 and what can be pressed on it, with what is never pressed and why |
| `src/plan.rs` | The steps, the generator, and the plan's file |
| `src/driver.rs` | What a driver is: the hands and eyes for one program |
| `src/rehearsal.rs` | A driver with no program behind it, for the tests and for trying the suite out |
| `src/choose.rs` | The choices a driver makes that need no window: matching captions, answering a message box |
| `src/classic.rs` | Windows only: the driver for release 5.12.8, and the window map. Unproven |
| `src/win32.rs` | Windows only: the Windows calls, and the workspace's only `unsafe` code |
| `src/run.rs` | Plays a plan through a driver and writes the results folder |
| `src/dump.rs` | A database copy as plain rows, whether 5.12.8 or version 6 wrote it |
| `src/differences.rs` | The differences the comparer forgives |
| `src/compare.rs` | Compares two results folders and writes the report |
| `src/disk.rs` | The only file that touches the file system (`../clippy.toml`) |

## A results folder

| File | What it holds |
| --- | --- |
| `run.json` | Which program, the plan's fingerprint, how many steps were played |
| `plan.jsonl` | The plan that was played |
| `log.jsonl` | One line a step: the open windows and their words, and every message box |
| `pictures/000123.png` | The screen at step 123 |
| `stages/03.av4db` | The database file at the third stage |

Everything in it is made up by the plan. Nothing in it comes from a
customer's file.
