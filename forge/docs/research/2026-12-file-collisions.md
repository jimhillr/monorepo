# Which files collide

Asked by Jim, 2026-12-30: "We should also do everything we can to design our
files to reduce merge conflicts like we have done with issues and
requirements." The rules that follow from this are in
[files that merge](../../../standards/docs/files-that-merge.md).

## How it was measured

Read from `main` on 2026-12-30: the 773 landings since 2026-12-15. A landing
counts as a collision when it changed lines that touch or overlap lines
another pull request landed **while it was already open**.

- When a pull request opened is not in git, so it is bounded: it was open by
  the time any higher-numbered one landed. That misses changes that were
  being written but had no number yet, so these counts are a floor.
- Lines that only sit next to each other count. The gate has treated those
  as a conflict too
  ([issue](../issues/land-merge-silent-wait-on-adjacent-lines.md)).
- Conflicts an agent resolved can't be read back directly, because each
  branch ends as one squashed commit.

**58 of 773 landings (7.5%) collided.** The same count for any two landings
within 8 hours of each other, open together or not, is 391. That includes
one thread's follow-ups to its own work, so it is a ceiling.

## What collided most

| File | Collisions while open | Landings within 8 hours on the same lines | Why |
| --- | --- | --- | --- |
| `sparkhill/blue_eel/src/prerender.rs` | 9 | 20 | Two lists that state their length: every new page changes the same two lines |
| `sparkhill/blue_eel_cloudflare/src/site.rs` | 9 | 20 | The same, one list |
| `sparkhill/blue_eel/src/components/page_head.rs` | 7 | 16 | The same, one list |
| `sparkhill/issues/README.md` | 4 | 45 | Epic notes that also record what is done |
| `standards/docs/privacy-promises.md` | 4 | under 7 | A table whose cells hold each product's state |
| `sparkhill/blue_eel/src/actor.rs` | 3 | 8 | A list that states its length |
| `sparkhill/blue_eel/src/main.rs` | 3 | 17 | Large file with every route |
| `sparkhill/blue_eel_manage_worker/src/lib.rs` | 3 | 15 | Large file with every route |
| `bear_down/web/src/main.rs` | 2 | 18 | Large file, 2,090 lines |
| `bear_down/docs/requirements.md` | 2 | 21 | Every requirement in one file |
| `bear_down/issues/README.md` | 1 | 24 | Epic notes, edited by most to-dos |
| `sparkhill/docs/threat.toml` | 1 | 23 | Every risk in one file; new ones already get their own |

**The biggest cause is a list that states its own length.** Adding a page to
Blue Eel changed four such numbers in three files. Since 2026-12-05 those
four changed 18 to 20 times each, and any two open changes that each added a
page had to conflict, wherever in the list the page went.

Files that change often but rarely collide: `.github/dependabot.yml`,
`mise.toml`, `.github/workflows/mise-projects.yml`, `sparkhill/evals.toml`
and both `Cargo.lock` files. They are left alone.

## Clean merges that broke `main`

Four found by reading landing titles since 2026-12-05, so there may be more:

| Pull request | What happened |
| --- | --- |
| [#2424](https://github.com/jimhillr/monorepo/pull/2424), 2026-12-29 | Two changes each added an entry to a list that stated its length |
| [#2228](https://github.com/jimhillr/monorepo/pull/2228), 2026-12-25 | Two changes added a function with the same name |
| [#2031](https://github.com/jimhillr/monorepo/pull/2031), 2026-12-23 | One change added a field, the other built the struct without it |
| Found with [#2418](https://github.com/jimhillr/monorepo/pull/2418), 2026-12-29 | A `Cargo.lock` that no longer matched failed checks on other changes; #2418 makes the audit catch it |

Only the first is a matter of file layout. The others are why `main` also
has to be repaired quickly
([forge decision 0023](../decisions/0023-fix-main-fast-not-more-checks.md)).

## Requirements are not split yet

One file per requirement was designed on 2026-12-22
([standards 0054](../../../standards/docs/decisions/0054-one-file-per-requirement.md)),
but on 2026-12-30 all 29 projects with requirements still keep them in one
`docs/requirements.md`. The tools can read the
split layout, and since 2027-01-01 the approval rules know it too; the next
to-do is [splitting Cookbook](../../../evals/issues/requirements-split-pilot.md).

## What to do, in order

1. Done with this survey: the lists that kept growing no longer state their
   length (FTM-101), and Blue Eel's epic notes no longer record what is done
   (FTM-106).
2. [Requirements, one file each](../../../evals/issues/requirements-split-pilot.md).
3. [Blue Eel: a page's route, title and words in one place](../../../sparkhill/issues/blue-eel-page-in-one-place.md).
4. [Each product's privacy state in its own project](../../../standards/issues/privacy-state-per-product.md).
5. [Risks, one file each](../../../risk/issues/move-risk-entries-to-files.md).
6. [Bear Down's web `main.rs` by page](../../../bear_down/issues/web-main-by-page.md).
7. [A check for lists that state their length](../../../chores/issues/growing-list-length-check.md).
