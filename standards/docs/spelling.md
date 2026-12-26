# Spelling

Jim, 2026-12-08: "Spell check all of our apps. For some reason practice is
spelled practise in blue eel. We should definitely have some kind of spell <!-- spellchecker:disable-line -->
check standard or process."

Everything we write in this repo is **`en-US`** (US English): app text, user
guides, docs, plans, issue files, code comments and identifiers. Jim writes
`en-US`, so our users read it too. "Practise", "colour", <!-- spellchecker:disable-line -->
"centre", "licence" and "behaviour" are `en-GB` spellings, and the check <!-- spellchecker:disable-line -->
treats them as misspellings.

Wherever we name a language in docs, code or config, we use its
[BCP 47](https://www.rfc-editor.org/info/bcp47) tag (`en-US`, `en-GB`,
`es-MX`), not a phrase such as "American English". Jim, 2026-12-08: "For
any internationalization we should try to use the standard language
abbreviations." The internationalization design
([design_system decision 0002](../../design_system/docs/decisions/0002-internationalization.md))
uses the same tags. (A language picker people see still shows each
language by its own name, such as "Español".)

## The check

`chores spelling` runs [typos](https://github.com/crate-ci/typos) (Rust,
MIT/Apache-2.0, free) over every tracked text file and source file. It runs
in `mise run //:audit`, so the git hooks and PR CI run it on every change;
run it alone with the command in [AGENTS.md](../../AGENTS.md#dev-commands)
(`chores spelling`, `--all <project>` to list one project's findings).

- **Config:** [`.typos.toml`](../../.typos.toml) at the repo root sets the
  `en-us` locale, which flags most British spellings, and lists the British
  forms typos lets through because `en-US` also uses the word in
  another sense (practise, grey, programme, whilst and a few more). Editor <!-- spellchecker:disable-line -->
  plugins and plain `typos` read the same file.
- **What it reads:** Markdown, TOML, Rust (Dioxus and Leptos strings
  included, since they are in the Rust source), HTML, CSS, TypeScript and
  every other text file, file names included. typos splits identifiers, so
  `colour_scheme` and `practiseOnly` are checked too. <!-- spellchecker:disable-line -->
- **What it skips:** `athenaeum/` (others' work, quoted as written),
  lockfiles, generated code (`infra/src/tfschema/`), test data in
  `fixtures/` folders, hidden folders, and translations other than
  `en-US` (`locales/<lang>/` except `locales/en-US/`, which get their own
  per-language checks when the i18n design adds them).
- **Prerendered pages** are built from the Rust and Markdown sources the
  check reads, so a clean source means a clean page; build output is
  gitignored and isn't checked again.
- **Pinned version:** `chores/src/spelling/typos.rs` pins typos, so every
  machine uses the same dictionary. It uses `typos` from PATH when it is
  that version, else `mise exec typos@<version>`. A PR that bumps it fixes
  whatever the new dictionary finds.

typos looks for known misspellings, so it has almost no false alarms, but it
won't catch a real word in the wrong place ("form" for "from"). Reviewers
still read the words.

## Rules

| ID | Rule | Level |
| --- | --- | --- |
| SPL-001 | No misspellings or British spellings in tracked files. | Error; a warning in a project whose `docs/spelling.toml` sets `pending` |
| SPL-002 | A project's `docs/spelling.toml` parses (`words`, `pending` only). | Error |
| SPL-003 | A project with no findings left doesn't set `pending`. | Warning |
| SPL-004 | typos can run. | Warning outside CI (cloud sandboxes can't always download it; say so in the PR), error in CI |

## Words we use on purpose

A word the check flags that is right for us (a product name, a vendor, an
acronym, a test value) goes in an allow list, with its reason in a comment:

- **One project's word:** `<project>/docs/spelling.toml`, in `words`
  (lowercase). It applies to that top-level project only, so projects stay
  independent.
- **A repo-wide word:** `[default.extend-words]` in `.typos.toml`, as
  `word = "word"`. Keep this short: rule ID prefixes and tools every
  project uses.
- **One line or a quoted passage:** end the line with a
  `spellchecker:disable-line` comment, or wrap the passage in
  `spellchecker:off` and `spellchecker:on` comments. Use it for quotes
  that must stay as written, such as a British source or Jim's own words
  (a quote from Jim keeps his spelling).

A misspelling or a British spelling never goes on an allow list: fix it.
When a British spelling is part of a name we don't own (a crate, an API
field, a CSS property from a library), keep the name and allow the word in
that project with the reason.

## Cleaning up

When the check landed, 18 projects still had findings. Each one's
`docs/spelling.toml` sets `pending = "standards/issues/spelling-cleanup.md"`, which
turns its findings into warnings. Fix a project's findings, delete its
`pending` line in the same PR, and from then on new findings fail. A new
project starts clean, with no `pending`. Renaming a shared identifier (a
design token named with a British spelling, a CSS class, a stored field) is a code change
with its own PR, not a find and replace: the
[cleanup issue](../issues/spelling-cleanup.md) lists them.

## Cost

$0. typos is free and open source; the check adds about a second to the
audit, plus one small download a CI run.
