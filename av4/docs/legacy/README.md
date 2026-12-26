# The original AV4 and where its files are

AV4 is the "Customer Management System For Avon Representatives" that Jim
wrote and sold as SierraSoft Ltd. from the late 1990s. It is a Windows
desktop program in Visual Basic 6 with a Microsoft Jet (Access) database.
This folder records what the original files are, so the port can be
checked against them and so the right files can be handed over again
without the rest.

The original files are **not in this repository** and must not be added.
They hold real customers' names, addresses and stored card numbers,
license key code and other companies' software. What was found, and where
the files are kept instead, is in [what stays out](what-stays-out.md).

## What to hand over again

Jim uploaded two archives on 2026-12-24: `AV4.zip` (220 MB) and
`Archive.zip` (413 MB). Almost all of that is old backups, installers and
test databases. To work on the port, one small file is enough (the
second row):

| Need | File | Size |
| --- | --- | --- |
| **The source to port from** | `AV4/AV4_03172007.zip`, a zip inside `AV4.zip`. Most of its size is one installer and old setup folders | 110 MB |
| The same with only the source, screen resources and report layouts (about 230 files) | `av4-5.8.30-source.zip`, made from it on 2026-12-24 and kept with the project's private files | 1 MB |
| The help pages | `HLP/` in `Archive.zip` | 3 MB |
| A database to try an import on | Any one `.AV4DB` file. It holds real customers, so it is read where it is and never copied into the repository | 1 to 30 MB |

Everything else in the two archives is described in
[AV4.zip](av4-zip.md) and [Archive.zip](archive-zip.md), and is not needed
to port AV4.

## Which version is which

The archives hold many copies of the source, from different years:

| Version | Date | Database layout | Where | Use |
| --- | --- | --- | --- | --- |
| 5.6.85 and backups up to 5.7.1 | 2004 to January 2005 | 3 | `AV4DEV/` in `Archive.zip`, 19 backup folders | Superseded |
| 5.6.86 | December 2004 | 3 | The loose files in `AV4/` in `AV4.zip` | Superseded. Easy to mistake for the current source: it is the first thing in the zip |
| 5.7.12 | July 2005 | | `AV4/Source Code Backups From VPC/AV4.zip` | Superseded |
| 5.8.15 | November 2006 | | `AV4/AV4_11262006.zip` | Superseded |
| **5.8.30** | January to March 2007 | **13** | **`AV4/AV4_03172007.zip`** | **The newest source. The port follows this one.** |
| 5.9 to 5.12.6 | to February 2009 | | Release folder names only, no source | See below |

**Later release numbers.** `Releases/AV4/` has folders named for v5.12.6
(February 2009), with no installer or source in them. Jim, 2026-12-24:
"The code I provided is the most up to date code I have. The releases
were likely just campaign updates and not actual source changes maybe?"
So v5.8.30 is the source of record. Campaign product files are still
published for customers and are data, not code.

## The pages here

- [AV4.zip, folder by folder](av4-zip.md)
- [Archive.zip, folder by folder](archive-zip.md)
- [The 5.8.30 source, file by file](source-files.md)
- [The database](database.md): each table, and how it maps to SQLite
- [Importing a database from the original](import.md)
- [The screens and reports](screens-and-reports.md)
- [Campaign totals and earnings](campaign-totals-and-earnings.md)
- [The release after the source: 5.12.8](newer-release.md)
- [The 5.12.8 database: layout 18](layout-18.md)
- [The windows and menus of 5.12.8](menus-5-12-8.md)
- [The invoice in other languages](translations.md)
- [How an order adds up](order-math.md), with a worked example
- [Opening, changing, copying and deleting an order](saved-orders.md)
- [Products, stock and the product file](products.md)
- [What stays out of the repository](what-stays-out.md)

## The family of programs

The same source builds three products. A constants file per product sets
the names:

| Product | For | Calls a selling period | Constants |
| --- | --- | --- | --- |
| AV4 | Avon representatives | Campaign | `AV4_Constants.bas` |
| JF7 | Jafra consultants | Cycle | `JF7_Constants.bas` |
| SU5 | Home party sellers | Event | In `SU5/` in `Archive.zip`, a separate copy of the source |

The port is of AV4 only. The small tools around it (backup, upload,
unzip, the Palm handheld sync and the Downline Manager) are separate
programs and are not being ported; see [Archive.zip](archive-zip.md).
