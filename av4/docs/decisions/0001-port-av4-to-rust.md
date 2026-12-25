# 0001. Port AV4 to Rust: Dioxus desktop, SQLite, rules first

- Status: Accepted (Jim, 2026-12-25, with the whole port as the first usable release)
- Date: 2026-12-24

## Context

AV4 is a Visual Basic 6 program with a Microsoft Jet database, written by
Jim from the late 1990s and still used by paying customers. It needs
tools and controls that are long out of support (VB6, DAO 3.6,
ActiveReports 2, True DBGrid), so it can no longer be changed safely.

Jim asked (2026-12-24) for a port to Rust as a Dioxus desktop app with
SQLite, looking as close to the original as modern tools sensibly allow,
and proven by "a set of requirements defined based on the original
codebase that are all passing on the new codebase", starting with "a
significant number of requirements and unit tests".

The original is about 146,000 lines: 35 screens, 40 report layouts and a
database of 14 tables. The newest source is v5.8.30 (March 2007). Release folders are named up
to v5.12.6 (February 2009); Jim (2026-12-24): "The code I provided is the
most up to date code I have. The releases were likely just campaign
updates and not actual source changes maybe?"
The files hold real customers' data ([what stays out](../legacy/what-stays-out.md)).

## Decision

1. **Port from v5.8.30**, the newest source in hand, at database layout
   13. It is the most up-to-date code there is (Jim, 2026-12-24). The
   program customers run is 5.12.8 (2013), which has no source. The port
   matches 5.12.8, built on 5.8.30 (Jim, 2026-12-24): port the source
   first, then add what [5.12.8 added](../legacy/newer-release.md).
2. **Rules before screens.** A crate with no screen, `av4_core`, holds
   every rule the original decides: sums, numbering, defaults, storage.
   Each rule gets a requirement, then tests with expected values worked
   out from the original's code, then the port. The desktop app is built
   on top and decides nothing itself.
3. **One workspace, three crates in the end:**
   - `av4_core`: rules and the SQLite database (started).
   - `av4_import`: reads a customer's `.AV4DB` (Jet) file into SQLite.
   - `av4_desktop`: the Dioxus desktop app, including reports.
4. **SQLite keeps the original's tables**, one for one, with money as
   whole ten-thousandths ([the database](../legacy/database.md)). The
   scratch tables and the Palm sync tables are not carried over, and card
   details are stored only encrypted (AVF-009).
5. **Money follows Visual Basic's `Currency`**: four fixed decimals and
   round-half-to-even, rounded where the original rounded. This was
   checked against orders the original saved
   ([order math](../legacy/order-math.md#rounding)).
6. **The original's files stay out of the repository.** The repository is
   public; the files hold customers' data, the registration key code and
   other companies' software. The port is written from the original, and
   [docs/legacy](../legacy/README.md) describes it.
7. **Left out:** Palm handheld sync, sending orders to the company's site
   by browser macro, and FTP upload and download. The sites and the server
   are gone.
   **Changed:** the card details box stays, and what it saves is
   encrypted (Jim, 2026-12-24). It is the one place the port stores data
   differently from the original.
8. **The look:** the original's layout, wording and field order, drawn
   with HTML and CSS in a Dioxus desktop window and styled like classic
   Windows controls. Same place for everything; not a pixel copy.
9. **Reports** are drawn as HTML pages the app can preview, print and
   save or email as PDF, Excel, RTF, HTML, text or TIFF (AVF-083), one per
   original layout, checked against figures worked
   out from the same test data.

Registration and evaluation mode are ported as they are (Jim, 2026-12-24:
"Right now I want an honest port. No actual changes"). The check's code
is in the repository; the values it depends on are kept in the secrets
store and given to the release build only, so a build without them runs
as an evaluation. Signed license files, which would keep the secret out
of the shipped program altogether, are on the backlog for a release after
the port is in customers' hands. Whether the original source may ever be
published is still Jim's to decide.

## Steps

Each is an issue file in [`../../issues/`](../../issues/), in the epic
"Port AV4".

| Step | What | Depends on |
| --- | --- | --- |
| 1 | Rules core: money, orders, payments, customers, new database | Done in the PR that adds this record |
| 2 | Check order sums against saved orders, beyond tax | 1 |
| 3 | Helper discount rows | 1 |
| 4 | Products: lookup, lower-price prompt, stock, product file import | 1 |
| 5 | Campaign totals and earnings | 1 |
| 6 | Import a legacy database | 1 |
| 7 | Desktop shell: main window, menus, open, new, backup, restore | Done: `av4_desktop`, [the main window](../legacy/main-window.md) |
| 8 | Customers screen | 7 |
| 9 | Order entry screen | 4, 7 |
| 10 | Options, Products, Expenses, Totals, Histories, Search, Utilities screens | 7 |
| 11 | Reports, twenty in turn | 5, 7 |
| 12 | Installers for Windows, and a customer's guide to moving over | 6 to 11 |

Steps 2 to 7 do not touch the same files and can be worked at the same
time.

## First usable release

The first release a customer can use is the whole port: steps 1 to 12. A
representative moves over only when everything they do in a campaign is
there (their old database brought in, customers, orders, payments, the
invoice and the other reports, backup), so nothing smaller is given to
customers. Until then the app is built and run by us only, with made-up
data. Version 6.0 becomes official once the live test run on both programs
shows no difference
([the plan](../../issues/side-by-side-parity-with-the-5-12-8-demo.md)).

## Cost at scale

AV4 runs on the customer's computer with a local file. There is no
server, account or outside service at any size.

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| Running cost per month | $0 | $0 | $0 |

The cost is the work of the port, and later a code-signing certificate
for the Windows installer (a few hundred dollars a year, to be costed in
step 12). How the new version is sold or given away is Jim's decision and
is not settled here.

## Downsides

- **The release customers run is newer than the source.** What 5.12.8
  added has to be worked out from the program's own text, its help pages
  and databases it made, with no source to read. Its sums may differ from
  5.8.30 in ways only orders saved by 5.12.8 will show.
- **Reading Jet files from Rust** has no well-kept library. The importer
  may have to ask customers to export, or ship a small converter. Step 6
  starts with that question.
- **Twenty reports and forty layouts** are the largest part of the work
  and the hardest to check by test.
- **A webview is not Windows 95.** The look will be close, not identical,
  and long-time users will notice.
- **Describing instead of publishing the source** means a reader of this
  repository cannot check the port against the original without asking
  Jim for it.
- **Leaving out order submission** removes a feature some customers used,
  even though the sites it drove no longer exist in that form.
