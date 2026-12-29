# The Psy-Ents requirements

What The Psy-Ents promises the children who read it and the grown-ups who
read to them. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

These cover the website, from Jim's ask of 2026-12-28. What each book must
be is still to come ([to-do](../issues/write-requirements.md)).

## PSYE-001: Anyone can read the newest version of every book

- Priority: must
- Why: Jim, 2026-12-28: "have an interactive flip book so people can read
  the latest versions".
- Accept: the home page lists every book; each opens as a flip book with
  all 28 pages of its newest finished edition, turned by swiping, tapping,
  buttons or arrow keys, with no sign-in and no payment.

## PSYE-002: A book reads without the flip book

- Priority: must
- Why: Old phones, screen readers, search engines and slow connections
  should get the story too.
- Accept: with JavaScript off, a book's page shows every page picture and
  every verse as text.

## PSYE-003: Every page names the copyright for the current year

- Priority: must
- Why: Jim, 2026-12-28: "Ensure there is a copyright for the current year
  on there."
- Accept: every page's footer says "© [this year] Jim Hill"; the year comes from the deploy, never typed by hand.

## PSYE-004: The site collects nothing about its readers

- Priority: must
- Why: The readers are children aged 3 to 5.
- Accept: no sign-in, form, cookie, storage, analytics or request to
  another company; the content security policy allows only our own files;
  the privacy page says so.

## PSYE-005: The site says how the books are made

- Priority: must
- Why: Parents should know that AI helped make the words and pictures.
- Accept: the home page says it in plain words, and which books have the
  new paintings.

## PSYE-006: The site meets the web standard

- Priority: should
- Why: People should find the books, and read them on any device.
- Accept: the WEB-1xx and WEB-2xx rules pass, the status paths answer, and
  no page links to a code forge.

## PSYE-007: Anyone can pick an older version of a book

- Priority: should
- Why: Jim, 2026-12-29: "We should probably have a version picker."
- Accept: a book with more than one version opens on the newest and offers
  every other one under its title; picking one opens it at the same page,
  and no older version's pictures load until somebody picks it.
