# Archive.zip, folder by folder

`Archive.zip` (413 MB) is everything else from the old source-code
folder: 14 top-level folders, about 8,600 files (1.6 GB unpacked). None of
it is needed to port AV4 except the help pages.

| Folder | Files | What it is | Needed for the port |
| --- | --- | --- | --- |
| `AV4DEV/` | 5,854 | The AV4 development folder of 2004: the v5.6.85 source and 19 dated backup folders (`Backup`, `Backup1` to `Backup9a`, `Backup01072005`, `Backup20050129B` and so on), each a full copy of the source and often of test databases | No. Every copy is older than v5.8.30 |
| `AV4DEV/TestDBs/` | 26 | Test databases | No. [Stays out](what-stays-out.md) |
| `HLP/` | 312 | **The help pages** as HTML with screenshots, and the user manual as PDF. `old_CurrentHelp/` and `old_converted/` are earlier copies | **Yes**, as the description of each screen |
| `SU5/` | 451 | SU5, the home-party edition: its own copy of the source, help and installer project | No |
| `Releases/` | 312 | Installers that were shipped: AV4 (old ones under `OLD/`; the v5.12.6 folders hold no installer), JF7 5.11.12 and 5.12.1, SU5 1.0.5 to 1.0.15, the Downline Manager, and an Adobe Reader installer | No. Only useful to run the old program beside the new one |
| `MSC/` | 393 | Miscellaneous: `Test Databases/` and `Backups/` (real representatives' databases sent in for support), `MISC/` (experiments, including .NET trials of a backup tool), `regclean/` | No. [Stays out](what-stays-out.md) |
| `pda/` | 125 | The Palm handheld edition: HandBase forms, sync configuration, Palm Desktop and HandBase installers, and customers' test files | No. The port drops handheld sync |
| `DL9/`, `DL9_Save/`, `VS2005/DL9/` | 666 | Downline Manager, a separate VB.NET program with Crystal Reports, in three copies | No |
| `DLM Depends/` | 2 | The Crystal Reports runtime installer for it | No |
| `BKP/` | 49 | A small backup tool sold beside AV4, with its installer project | No. Backup is built into the port |
| `FTP/` | 79 | A small tool that uploaded a database to SierraSoft for support | No |
| `ZIP/` | 12 | A small tool that unzipped a downloaded product file | No |
| `PAD/` | 41 | The shareware listing (PAD file) and the tool that made it | No |
