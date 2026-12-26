# The main window, by the numbers

The port's main window ([`desktop/src/layout.rs`](../../desktop/src/layout.rs))
is laid out from the original form's own numbers, not from a picture
(AVF-104). This page is where they came from and what they are.

## Where the numbers come from

A Visual Basic form stores each control's left, top, width and height in
twips (15 to a pixel at normal size), with its caption, tab order and
tool tip.

- **5.8.30** has the form as a text file, `Av4_Main.Frm`, in the source.
- **5.12.8** has no source ([the newer release](newer-release.md)). The
  program file still holds each form's controls, with the same four
  numbers, caption and tab order, and the main form was read from there on
  2026-12-24. Nothing was run. What a control does when pressed is not in
  those numbers: where 5.12.8 added a control, its behavior below is read
  from the program's messages and setting names, and marked as a guess
  where it is one.

The port matches 5.12.8 (Jim, 2026-12-24), so the 5.12.8 numbers are the
ones used.

## The form

| | 5.8.30 | 5.12.8 |
| --- | --- | --- |
| Inside size, twips | 8460 x 4965 | 10455 x 5205 |
| Inside size, pixels | 564 x 331 | 697 x 347 |
| Large buttons | 8, in two rows of four | 10, in two rows of five |
| On exit | "Compact DB on Exit" and "Backup DB on Exit" tick boxes | "Compact DB on Exit" tick box and a "Backup Options" box: Auto, Manual, None |
| Links | none | "SierraSoft Ltd" and "Product Databases", to the two web sites |

The original stretches every control with the window: each keeps its
share of the width and height. The port places each control by
percentage of a 10305 x 5025 panel for the same effect.

## Controls in 5.12.8

Left, top, width, height in twips.

| Control | Caption | Place | Tab |
| --- | --- | --- | --- |
| Heading box | | 120, 120, 7815, 615 | |
| Heading | "Main Menu", white on blue | 240, 240, 1575, 375 | |
| Next campaign | `&Next ####`, shown as "Next Campaign" | 8040, 120, 2055, 300 | 1 |
| Previous campaign | `&Previous ####`, shown as "Previous Campaign" | 8040, 420, 2055, 300 | 2 |
| Date, time and database strip | pale yellow | 120, 840, 9975, 855 | |
| Customers | `&Customers` | 120, 1800, 1875, 780 | 4 |
| Products | `&Products` | 2160, 1800, 1875, 780 | 5 |
| Options | `&Options` | 4200, 1800, 1875, 780 | 6 |
| Inventory | `&Inventory` | 6240, 1800, 1875, 780 | 7 |
| Reports | `&Reports` | 8280, 1800, 1875, 780 | 8 |
| Expenses | `&Expenses` | 120, 2640, 1875, 780 | 9 |
| Utilities | `&Utilities` | 2160, 2640, 1875, 780 | 10 |
| Histories | `&Histories` | 4200, 2640, 1875, 780 | 11 |
| Web Submission | `&Web Submission` | 6240, 2640, 1875, 780 | 12 |
| Exit | `E&xit` | 8280, 2640, 1875, 780 | 13 |
| SierraSoft link | "SierraSoft Ltd" | 120, 3480, 1635, 285 | 24 |
| Product databases link | "Product Databases" | 120, 3840, 2190, 285 | 25 |
| Compact tick box | "Compact DB on Exit" | 5280, 3600, 1815, 255 | 14 |
| Backup Options box | "Backup Options" | 7320, 3480, 2775, 615 | |
| Auto, inside the box | "Auto" | 120, 240, 735, 255 | 16 |
| Manual, inside the box | "Manual" | 960, 240, 855, 255 | 17 |
| None, inside the box | "None" | 1920, 240, 735, 255 | 18 |
| Registered strip | "Registered To:" and the name, peach; empty until a name is registered | 120, 4200, 7935, 315 | |
| Your name button | `<== Your Name ?` | 8160, 4200, 1935, 315 | 20 |
| Status bar | what was last done | 120, 4560, 9975, 375 | |

The same letter is on more than one control (P on Previous Campaign and
Products, for one). As in Windows, Alt and that letter then move between
them and Enter presses; a letter only one control has presses it.

## Menus

File, Help and Register are the same in both releases. Misc differs:

| 5.8.30 | 5.12.8 |
| --- | --- |
| Print Screen | Print Screen |
| Reset All Screens Sizes to Defaults | Reset Screen Size / Positon (the original's spelling) |
| Reset All Report Fonts to Defaults | Reset All Screens Sizes / Positions |
| Reset All Grids to Defaults | Reset All Grids |

Upload File or Database and Download File are on the File menu of both
and hidden in both; the port leaves them out with FTP.

## Calls made in the port

- **The Rust program is AV4 version 6** (Jim, 2026-12-24): its title bar
  reads "Version 6.0.0". It still does what 5.12.8 does. The original used
  its version number only to show it (title bar, About, its error log);
  whether a database is too new is decided by the database layout number,
  which is a separate thing.
- **A database keeps the `.AV4DB` ending.** The new SQLite file and the
  original's file share it, as customers know it. Open looks at the first
  bytes of the file to tell them apart, and says an original database has
  to be brought in first
  ([import](../../issues/import-a-legacy-database.md)).
- **Backup and Restore copy the whole database into a fresh file**, as
  the original's did by compacting into the backup.
  Restore onto a name that is already there is refused in the original's
  words ("Restore To Database Already Exists. ..."), and afterwards only
  the restored database is remembered as the last one used, not the one
  that was open. A set-aside backup (`.AV4WK`) is deleted at closing once
  it was last written before the start of the same day one month back;
  where that month has no such day the day runs on into the next, as the
  original's date sum did (on March 31 the day is March 3).
- **A name with ".ZIP" in it is refused** by New and Open with "Zip files
  can not be opened as a database."
- **The sample database warning.** After a File menu command, a
  registered copy whose open database has SAMPLE in its name warns that
  it may be the Sample DB and shows the name in capitals.
- **Settings are one `AV4.INI` file** with the original's section and key
  names, in the user's own settings folder under `SierraSoftLtd/AV4`
  rather than the Windows folder.
- **The menu bar is drawn in the window**, in the classic style, so it
  looks the same on every system. File windows and message boxes are the
  system's own, titled "Customer Management System" as before.
- **Backup Options.** Auto backs up beside the database on exit without
  asking, Manual shows the Backup window first, None does neither. The
  setting names are the program's; how 5.12.8 writes the values and which
  choice a new setup starts on (the port starts on None) are guesses until
  the demo is run on Windows
  ([to-do](../../issues/main-window-leftovers.md)).
