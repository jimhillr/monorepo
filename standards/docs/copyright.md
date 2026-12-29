# Copyright line

Jim, 2026-12-28: "we should have a copyright mention on every one of our
sites and products", with "a copyright for the current year".

The line reads `© 2026 Jim Hill`: the sign, the year it is now, and who
holds the copyright. Jim chose the name on 2026-12-28, for every site and
product: none is a company of its own yet. It is written once, as `HOLDER`
in [`design_system_copyright`](../../design_system/copyright/src/lib.rs).

## Rules

| ID | Rule | Enforcer |
| --- | --- | --- |
| COPY-101 | Every page of every site shows the line in its footer, in the HTML it is served with where the page is built ahead. | Review; the site's tests; [a check is planned](../../chores/issues/copyright-line-check.md) |
| COPY-102 | A product without pages shows it once where people look for who made it: a game on its start screen, a desktop or phone app in its menu or About, a book on its title or last page. | Review |
| COPY-103 | The year is the one it is when a person reads the line, never one typed into the code. A book or a file keeps the year it was made. | Tests in `design_system_copyright` |
| COPY-104 | The words come from `design_system_copyright`, never a copy, so the holder changes in one place. | Review; same check |
| COPY-105 | The line covers our own work only. Other people's work keeps its own credit, as fonts and data already do. | Review |

A new site or product meets these before its first release. One on hold
meets them when work on it resumes, unless its site is live.

## How to add it

| What it is | Use | Where the year comes from |
| --- | --- | --- |
| A Dioxus app with the standard footer | Nothing: `SiteFooter` has it | The person's device |
| A Dioxus app with its own footer or menu | `Copyright {}` from `design_system_dioxus` | The person's device |
| A page a Worker writes | `html(year_at(seconds))` | The Worker's clock |
| A page built ahead, with a Worker in front | `html(this_year())` in the build, `with_year` in the Worker | The Worker's clock |
| A page built ahead, with no Worker and no script | `html(this_year())` in the build | The day it was built. [Weekly CD](../../.github/workflows/weekly-cd.yml) also runs on 1 January, and rebuilds every site that deploys |
| A game or a native app | `notice(this_year())` | The person's device |

A page built ahead is never the only source of the year where something
can correct it: prerender the line, then let the app or the Worker take
over.
