# Watchlist

The first titles on Jim's shared list, kept as files until the app exists
([files before databases](../../AGENTS.md)). One TOML file per group of
titles, so parallel changes rarely touch the same file:

- [pirate-shows.toml](pirate-shows.toml): pirate TV shows (Jim, 2026-12-18)
- [bond-movies.toml](bond-movies.toml): the James Bond films (Jim, 2026-12-18)

## Format

Each file has a `[group]` table (its `name`, who added it as `added_by`, the date as `added`, and the date the facts were last `checked`) and one `[[title]]` table per title:

| Field | Meaning |
| --- | --- |
| `name` | The title as released in the US. |
| `kind` | `movie`, `show` or `book`. |
| `year` | First release year; for a show, the year it began. |
| `ended` | For a show that has ended, its last year. Left out while it runs. |
| `seasons` | For a show, how many seasons are out as of `checked`. |
| `note` | Anything worth knowing when picking it (series order, who stars). |
| `for_us` | `proposed` until the other person says yes, then `saved` (watch it together only) or `declined` (fine to watch alone). |
| `watched` | For a movie or book, `true` once you've finished it together. |
| `seasons_watched` | For a show, the season numbers you've finished together. |

Everything starts `proposed` and unwatched: Jim added these titles, and
the pact needs the other person's yes.
