# Paint Go Climbing in Flow

The steps for the first version 4 book
([decision 0002](../decisions/0002-v4-ai-art-pipeline.md)): Jim runs the
pictures in Flow, and an agent does everything between the sessions.

- **Kind:** on demand (one book; the same steps serve the next ones)
- **Status:** open ([v4-art-pilot-book](../../issues/v4-art-pilot-book.md))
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

## Session 1: the six characters

Every later picture copies these sheets, so they come first: Twig, Fern,
Pip, Miss Willow, Kate, Ben. The agent posts one file, `batch.html`: download
it and open it in a browser, since its buttons may not work in a preview. In
Flow, choose making images with Nano Banana, the wide shape (16:9) and 2 or
more pictures per prompt. Then, for each character on the page:

1. Press **Save the picture** and upload it to a new prompt in Flow.
2. Press **Copy the prompt**, paste it unchanged and generate.
3. Look for the same face, colors and clothes as the drawing, and no
   letters. If none is right, generate once more with the same words.
4. Download the one or two you like best, at the largest size offered.

**Where to save them:** attach them in the project thread. Flow puts the
character in the file's name; if it didn't, say who it is in the message.

## Session 2: the spreads, then the covers

Once all six sheets are approved, the agent posts a zip of every picture and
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
- **The allowance runs out:** say where you stopped. The rest waits, or
  runs in the Gemini app with the same files and prompts.

## What the agent runs

Jim's pictures, or the unzipped project, go into one folder under the names
Flow gave them, then:

```bash
cd psy_ents/cli   # psy-ents = cargo run --release --quiet --
psy-ents art ingest --batch <batch> --runs ../v4/runs <downloads>
psy-ents art check --batch <batch> --scaffolds <scaffolds> --runs ../v4/runs \
  --books ../v3/manuscripts/books.json   # fill in review.toml, run again
psy-ents art batch --flow whole --scaffolds <scaffolds> --date <the run's date> \
  --runs ../v4/runs --books ../v3/manuscripts/books.json --cast <cast check folder>/paint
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
