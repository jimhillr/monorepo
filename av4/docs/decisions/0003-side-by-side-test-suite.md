# 0003. One seeded plan, played on both programs, then compared

- Status: Proposed
- Date: 2026-12-26

## Context

The port is done when AV4 version 6 does what release 5.12.8 does
([0001](0001-port-av4-to-rust.md)). Release 5.12.8 has no source, so
reading code cannot settle that. Jim's plan (2026-12-25) is a live test
suite: an automated run that presses every button and menu entry many
times, in a random order, builds up a fairly complex database with
creates, changes and deletes, looks at each screen, takes pictures and
keeps copies of the database at set stages. Jim runs it on both programs
on Windows and sends back the results; we compare, fix and repeat until
nothing differs. It runs once or twice, so it can be far bigger than a
nightly check.

What is fixed:

- The demo of 5.12.8 runs only on Windows, and not in the agent sandbox
  or in public CI. Jim runs it. No Windows machine is rented.
- The original's files hold real customers' data. Nothing from them may
  be an input or end up in a result.
- The repository is Rust only.
- The demo runs in evaluation mode, which (in the 5.8.30 source) stops
  new customers after ten.

## Decision

1. **A plan is a file, made once from a seed.** `av4-parity plan <seed>`
   writes one JSON step a line. Both programs are played from the file,
   never from the seed, so what was pressed and typed is the same by
   construction, and a person can read it. The random numbers are the
   suite's own (SplitMix64, written out in `parity/src/rng.rs`), so a
   seed gives the same plan on every computer and with every release of
   Rust.
2. **Two sorts of step.** *Data steps* are in the representative's own
   terms: add, change and delete customers, products, orders (with odd
   cents, discounts, special prices, notes, back orders, quantities of
   zero and below), payments, stock, expenses, tax rates, and the next
   and previous campaign. *Click steps* name a window and a caption from
   the list of everything pressable in 5.12.8 (`parity/src/screens.rs`,
   from [the windows and menus of 5.12.8](../legacy/menus-5-12-8.md)).
   Every pressable thing is pressed, in a shuffled order, with a look at
   the screen after each press. Version 6 shows the same captions, so one
   plan names the same thing in both.
3. **The database grows through the whole plan.** A plan is rounds; each
   round is data steps, then two windows pressed all over, then a copy of
   the database. Creates are likelier than changes, and changes likelier
   than deletes. A later step only names what an earlier step made. At
   most ten customers are alive at once, so evaluation mode never decides
   a result.
4. **Some things are never pressed**, each with its reason in the list:
   anything that prints on paper (print previews are pressed), anything
   that opens a web site, the Windows help viewer, registration, and the
   File entries that change which database is open (the plan's own steps
   do that).
5. **Everything typed is made up** by `parity/src/made_up.rs`: nonsense
   names from syllables, phone numbers in the 555-01 range kept for
   fiction, email to `example.com`. No customer's file is read.
6. **The runner knows nothing about Windows.** It hands each step to a
   driver and writes down what the driver saw. A driver is the hands and
   eyes for one way of reaching a program. A step a driver cannot do is
   written down and the run goes on; the run stops only when the program
   is gone or stuck, and keeps what it had.
7. **A results folder holds only made-up data:** the plan, a log with
   every window's words and every message box at every step, a picture
   of the screen at each look, and the database file at each stage.
8. **The comparer reads two results folders.** Step by step: whether the
   step could be done, which windows were open, the words on them, and
   each message box's words and answer. Stage by stage: every table, row
   for row. The original's Jet file and the port's SQLite file are both
   read into the same plain rows, under the port's table and column
   names, with the reader the import already has
   ([0002](0002-read-the-original-database-in-rust.md)). Pictures are
   put side by side on one page for a person; they are not compared,
   since the port draws with another toolkit.
9. **Intended differences are a short list**,
   [parity differences](../parity-differences.md), and the comparer
   forgives exactly those. Anything else is a bug in the port, or a new
   line on that list that Jim has agreed to.
10. **The same program twice comes first.** Two runs of 5.12.8 from one
    plan show what differs with no port involved (a clock on a window,
    say). That is noise to name before any difference is blamed on the
    port.

```mermaid
flowchart LR
  accTitle: One plan, two runs, one comparison
  accDescr: A seed makes a plan file. The plan is played on release 5.12.8 and on version 6. Each run writes a results folder. The comparer reads both folders and lists what differs, and the port is fixed until nothing does.
  seed[Seed] --> plan[plan.jsonl]
  plan --> old[Run on 5.12.8]
  plan --> new[Run on version 6]
  old --> a[Results folder]
  new --> b[Results folder]
  a --> compare[Compare]
  b --> compare
  compare --> report[What differs]
  report -->|fix the port| new
```

## What is built, and what is not

Built and tested here, on Linux, with no program to drive:

- The plan: generator, file format, and the checks that every pressable
  thing is pressed and that no step names something that is not there. A
  plan is sized by the hours it may run (Jim, 2026-12-25: as long as ten
  hours): a full plan is about 17,700 steps and 94 database stages at
  two seconds a step, and a run writes down what a step really took so
  the next plan can be sized from it.
- The runner and the results folder.
- The comparer, shown to catch a row one program keeps and the other
  deletes, and a message box worded differently, on a stand-in driver
  (`parity/src/rehearsal.rs`).
- The database dump, shown on one made-up database in both file formats.
- A first cut of shrinking: given the step where a difference was
  reported, a plan is cut to the data steps before it and the one window
  visit it was in, to be played again on both programs.

Written, and checked only as far as building for Windows:

- The hands for release 5.12.8 on Windows (`parity/src/classic.rs`). It
  starts the program, opens and closes each window, presses buttons,
  tick boxes and menu entries by caption, answers and writes down
  message boxes, backs out of file windows, reads each window's words,
  takes pictures and hands over the database file at each stage.
  `av4-parity map` writes down every window as it really is. None of it
  has been run: the sandbox cannot run the demo. Its first run is on
  Jim's computer (`parity-windows-hands.md`).
- It reaches Windows through `unsafe` calls, all in the one `raw`
  module of `parity/src/win32.rs`, using the `windows-sys` crate the
  workspace already locks. No crate is added. This is an exception to
  the rule that forbids `unsafe`
  ([Rust standards](../../../standards/docs/rust.md#approved-unsafe-exceptions)),
  and approving this change is approving it. The other way is a crate
  that wraps the same calls, which adds several dependencies to review.
  The suite is a test tool; nothing of it is in the app customers
  install, which still forbids `unsafe`.

Not built yet, each a to-do in [`../../issues/`](../../issues/):

- The keys each data step turns into on each screen. These need the
  field order of every 5.12.8 window, which the map run writes down
  (`parity-map-every-window.md`, `parity-data-step-keys.md`). Until
  then a real run does the click steps and answers "could not" to the
  data steps.
- Driving version 6, whose window is a web view
  (`parity-drive-version-6.md`).
- Invoices and reports as text (`parity-reports-as-text.md`).
- One download and one command for Jim (`parity-package-for-jim.md`).

## Cost at scale

Nothing is deployed and nothing is rented. The suite runs on Jim's own
Windows computer, once or twice.

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| Hosting | $0 | $0 | $0 |
| CI | The crate's tests add a few seconds to AV4's CI | The same | The same |
| A full run | About 17,700 steps; at 2 seconds a step, about 10 hours a program on one computer | More seeds, run side by side on more computers | The same |
| Results | A few hundred megabytes of pictures a run, kept privately, not in the repo | The same per run | The same per run |

The time per step is a guess until the first run on Windows.

## Downsides

- **The Windows part is unproven.** Everything tested here was tested
  against a stand-in, and the Windows driver has only been built, never
  run. The first real run will find things the stand-in could not:
  windows that answer slowly, grids that do not say what they hold,
  message boxes nobody listed.
- **The list of what can be pressed was read from the program's text**,
  not from a running program. The first run on Windows corrects it.
- **Labels may not be readable.** Visual Basic draws plain labels
  straight onto the window, and Windows may not hand their words to
  another program. Where that holds, sums shown in labels are checked
  through the saved database and the pictures, not the words.
- **A value nothing was stored in and an empty one** may turn out to be
  how the two programs differ in many columns. The comparer reports that
  today; whether to forgive it is a line for the differences list once
  it is seen.
- **Ten customers at a time** keeps the database smaller than a real
  one. Registering the demo would lift the limit; that is Jim's to
  decide.
