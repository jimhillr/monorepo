---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 17
added: 2026-12-25
---

Prove that AV4 version 6 behaves like release 5.12.8 by feeding both programs the same made-up input and comparing what each one saves, sums, prints and shows. Jim asked for this on Dec 25: side by side with the demo, and fuzzing at scale, with "exactly the same" as the bar.

## Jim's plan (2026-12-25)

This is the order of work, and it wins where the rest of this page says otherwise.

1. **Review first.** Keep porting from the source and the demo's own text until we think the port is ready. The live suite comes after that, not before.
2. **Design a live test suite for Windows.** An automated run that presses every button and menu entry many times, in a random, seeded order, and builds a fairly complex database over time: creates, updates and deletes of customers, orders, payments, products and stock. Along the way it looks at each screen, takes screenshots, and exports the database at set stages and at the end. It only has to run once or twice, so it can be far more thorough than a nightly check would be.
3. **Jim runs it on both programs** (5.12.8 and version 6) on Windows and sends back the results: the exported databases, the text read from the screens, the printed reports and the screenshots.
4. **We compare and fix**, and Jim runs it again, until nothing differs beyond the list of intended differences.
5. **Then old into new.** Many tests of exporting a database from the old program and loading it into the new one, and of opening an old database in the new one directly.
6. **When all of that is done, 6.0 is the official release.**

The suite's design is [decision 0003](../docs/decisions/0003-side-by-side-test-suite.md), and its first part is built in [`parity/`](../parity/README.md): the seeded plan, the runner, the results folder and the comparer, tested on a stand-in for the program, and a driver for release 5.12.8 on Windows that builds and has not been run yet. Where this page and the decision differ, the decision wins: a plan is one long run that builds the database up over rounds (not many small cases from an empty database), and its file is JSON, one step a line.

What is left, each its own to-do, in order: [proving the hands for Windows](parity-windows-hands.md), [a map of every window](parity-map-every-window.md), [the keys for each data step](parity-data-step-keys.md), [driving version 6](parity-drive-version-6.md), [reports as text](parity-reports-as-text.md), [the same program twice](parity-run-5-12-8-twice.md), [one download for Jim](parity-package-for-jim.md), [shrinking a difference](parity-shrink-a-difference.md) and [old into new](parity-old-into-new.md). The sections below are the first design notes, kept for the parts not built yet.

## What is compared

One case is a small script of actions in plain data (TOML): set these options, add these customers, enter this order with these lines, take this payment, close the campaign, print this invoice. A runner for each program plays the same case.

1. **Saved database.** After the case, read every table the old program wrote (with the port's own Jet reader in `av4_import`) and compare it field by field with the port's SQLite database. This is the main check: order lines, line totals, discounts, tax, back orders, balances, payments, stock, campaign totals.
2. **Sums on screen.** The order total, balance due and campaign earnings as each program shows them, read from the window's text.
3. **Invoices and reports.** Print to a file in both and compare the text line by line (words, amounts, order of rows), in English, Spanish and French.
4. **Screens.** A screenshot per window from each, kept side by side for a person to look at. Pictures are not compared pixel by pixel, since the port uses a different toolkit.

## Fuzzing

A generator in Rust (`av4/parity`, test-only) makes cases from a seed number. Same seed, same cases, on any computer, so any mismatch can be replayed by its seed and case number. It covers the things the sums depend on: prices with odd cents, quantities, percent and amount discounts, the tax switches and rates, helper discounts, back orders, special prices, sales from stock, partial and over payments, and the option switches in every combination. It also makes edge input: empty fields, the longest text each field holds, apostrophes, zero and negative amounts.

- Start with 200 cases to shake out the runners, then as many as a one-off run can hold (thousands). It runs once or twice, by Jim, not nightly.
- A mismatch is shrunk to the smallest case that still differs, and that case is kept forever as a named test.
- All data is made up by the generator. No customer file is ever used as input.
- The demo runs in evaluation mode, which (in the 5.8.30 source) stops new customers after ten. Each case starts from a fresh, empty database and uses at most ten customers, so the limit never decides a result. Anything else evaluation mode turns out to block is listed here when found.

## Record once, replay everywhere

The demo cannot run in public CI (see below), so its results are recorded: for each case, the old program's saved tables, sums and invoice text are written to a fixture file. The fixture holds only made-up data, so it can live in the repo. CI then runs the port against the fixtures on every change, with no Windows and no demo. The demo is run again only when the generator changes.

## Where the demo can run

The installer is a Visual Basic 6 setup (setup.exe, SETUP.LST, one .CAB). It carries everything the program needs, the database engine included, so no second installer is required. The older "With_Jet40" release folders in the archive are the separate database-engine installer Jim remembered; from 5.12 the engine is inside the one setup. No full 5.12.8 setup other than the demo is in either archive.

| Where | Can it drive windows? | Cost | Notes |
| --- | --- | --- | --- |
| Wine on Linux | Yes, with a virtual screen and a script that types and clicks | Free | Tried Dec 25 in the agent sandbox: Wine 9.0 installs but stops at start-up there (the sandbox kernel, not AV4), so it is untested. Worth one try on an ordinary Linux machine. Some of the bought-in grid and report controls may misbehave under Wine, which would make a mismatch Wine's fault. |
| Windows virtual machine | Yes, a full desktop | A rented one is a few cents to about 20 cents an hour and a 10,000 case run is a few hours; Jim's own Windows computer is free. Prices to be confirmed when chosen. | The real thing, so the reference of choice. Runs 32-bit programs like AV4 on Windows 10 and 11. |
| Windows container | No | Free to low | Windows containers have no desktop, so a program made of windows cannot be shown or clicked. Ruled out. |

Driving the old program: a small Rust runner sends keys and clicks through the Windows UI Automation interface and reads text back from the windows. Where a screen's grid does not answer to that, the runner falls back to keystrokes only, which the original supports throughout.

Decided (Jim, 2026-12-25): Jim runs the suite on Windows himself, on both programs, and sends the results. Wine and a rented machine are only for trying the runner out beforehand. Never public CI.

## Keeping the demo private

The installer and the installed program stay out of the repo, out of public CI and out of every stored artifact. The reference machine gets the installer from private storage. Only fixtures (made-up data) and mismatch reports leave it.

## Intended differences

Every difference we keep on purpose is listed in `docs/parity-differences.md`, each with its reason, and the comparison skips exactly those and nothing else. The list starts with:

- The version shown is 6, and the run history records it.
- The database is SQLite, not Jet, and card details are stored encrypted.
- Two unused payment columns (see `payments-has-two-columns-the-original-never-made.md`).
- Palm sync, web order submission and FTP are left out.
- Fonts and window chrome follow the new toolkit.

Anything else that differs is a bug in the port, or a new line on this list that Jim has agreed to.

## Steps

1. Finish the port's screens and reports, checked against the source and the demo's text (the other to-dos in this epic).
2. Write the case format, the generator and one runner that drives either program on Windows the same way. Try it under Wine or on a rented Windows machine if that helps; that also settles `check-the-port-against-a-5-12-8-database.md`.
3. Package the suite so Jim can run it with one command per program, and say where the results folder is and how to send it. The results hold only made-up data.
4. Jim runs it on both; we compare, fix and repeat until nothing differs.
5. Keep the recorded results of the old program as fixtures, and add them to CI as release-stage evals.
6. Old-into-new tests: export and load, and open an old database directly.
7. Call 6.0 official.
