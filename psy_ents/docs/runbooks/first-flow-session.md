# Paint a book in Flow

The steps for a version 4 book
([decision 0002](../decisions/0002-v4-ai-art-pipeline.md)): Jim runs the
pictures in Flow, and an agent does everything between the sessions.

- **Kind:** on demand (one book; the same steps serve the next ones)
- **Status:** in use since 2026-12-24
- **Time:** guesses until this first run: about 15 minutes for session 1,
  30 to 60 for session 2
- **Cost:** $0 beyond Jim's Google AI Pro plan

## Why a person

Google has no API for Flow, and no agent signs in as Jim. The approved look
of each character is also his to choose.

## Before you start

- Sign in to [Flow](https://labs.google/fx/tools/flow) with the Google
  account that has AI Pro.
- Work on a computer: Flow's Agent is not in the phone app.

Jim never runs a command: the agent does everything outside Flow.

## How many sessions

Jim, 2026-12-24: one session for every new character in the series, then
batches of four books. That is six sessions for 20 books. Version 4 already
had books 1 and 2, so it runs all the other characters, then books 3 and 4
as a test, then 5 to 8, 9 to 12, 13 to 16 and 17 to 20. `art together` joins
the books' batches into one zip and one prompt.

Flow paints at most 24 pictures at a time (Jim, 2026-12-25). A longer prompt
asks for them in equal batches of 24 or fewer: 56 pictures are 19, 19 and 18.
The agent never asks for more than 24 at once.

## Session 1: the new characters

Every later picture copies these sheets, so they come first. Each character is
painted once: the approved sheets are in [v4/cast/](../../v4/cast/README.md),
and the agent asks only for the book's characters who have none yet. If
everyone has one, skip to session 2.

The agent posts a zip of the drawings and one prompt. Do the same steps as in
session 2. Look for the same face, colors and clothes as the drawing, and no
letters.

## Session 2: the spreads, then the covers

Once every sheet is approved, the agent posts a zip of every picture and
one prompt that calls them by name. One of them is a key: the Agent sees only
an ID for each picture, so it looks the names up there. One upload, one prompt, one
download:

1. Unzip it, make a new project in Flow and drag all the pictures in at once.
2. Open the [Agent](https://support.google.com/flow/answer/17093911), paste
   the prompt unchanged. It lists which picture is which; if that looks right,
   say yes when it asks to generate.
3. If it stops early, say "continue".
4. Choose More, then
   [Download project](https://support.google.com/flow/answer/16935308), and
   attach the file in the project thread. If it is too big, attach only the
   painted pictures.

Look for everyone in the same place as in the drawing, a quiet area where the
words go, and no letters. The arrows and hidden things are missing on
purpose: the pipeline puts them back. Names and order don't matter, and
stopping partway is fine.

If the Agent mixes pictures up, the batch folder also has `batch.html`, one
page at a time with two uploads each.

The covers look empty at the top on purpose, and wider than the book. The
title goes on afterward, and only the middle square is kept.

## If something goes wrong

- **Flow refuses a prompt:** don't reword it. Say which one in the thread
  and go on to the next; the pipeline records it and decides the next try.
- **The allowance runs out:** say where you stopped. It came back after
  about 5 hours on 2026-12-25 and about 18 hours on 2026-12-27. The rest
  waits, or runs in the Gemini app with the same files and prompts.

## What the agent runs

Jim's pictures, or the unzipped project, go into one folder under the names
Flow gave them, then:

```bash
cd psy_ents/cli   # psy-ents = cargo run --release --quiet --
psy-ents art ingest --batch <batch> --runs ../v4/runs <downloads>
psy-ents art check --batch <batch> --scaffolds <scaffolds> --runs ../v4/runs \
  --books ../v3/manuscripts/books.json   # fill in review.toml, run again
psy-ents art batch --flow whole --scaffolds <scaffolds> --date <the run's date> \
  --runs ../v4/runs --books ../v3/manuscripts/books.json --cast ../v4/cast
```

Where a page fails, look at our drawing before blaming the paint. The model
copies what it can see: a hand hidden behind the chest came back as no arms,
and an empty raised fist was given a rope. Fix the drawing in
`v3/tools/draw` (under `LAYERED`, so the version 3 books stay as they are),
scaffold that page again into the same folder, then run the check with
`--next`: the second batch sends the new drawing and says what went wrong.

The batches and scaffolds are in the project's shared files, under
`psy-ents/v4/flow/` and `psy-ents/v4/scaffolds/`.

## Verify

The agent replies with a contact sheet and runs what failed as a small
second batch. Say about how many prompts and minutes each session took: the
decision's Cost at scale needs them.

## Where secrets go

None: nothing here uses a password or key outside Jim's own browser.

## Undo

Nothing to undo: a picture enters a book only after it passes the check.
