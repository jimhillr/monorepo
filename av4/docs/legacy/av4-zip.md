# AV4.zip, folder by folder

`AV4.zip` (220 MB) unpacks to one folder, `AV4/`, with 847 files (588 MB).
It is a working folder as it stood in December 2004, with later source
zips dropped into it. Paths below are inside `AV4/`.

| Path | Files | What it is | Needed for the port |
| --- | --- | --- | --- |
| `AV4_03172007.zip` | 1 | **The v5.8.30 source (March 2007), the newest there is.** [File by file](source-files.md) | **Yes** |
| `AV4_11262006.zip` | 1 | The v5.8.15 source (November 2006) | No |
| `Source Code Backups From VPC/AV4.zip` | 1 | The v5.7.12 source (July 2005), copied off a virtual PC | No |
| `Av4SS.zip` | 1 | One zipped database from October 2004 | No. [Stays out](what-stays-out.md) |
| `SierraSoftLtd.zip` | 1 | Damaged: one part of a multi-part zip, cannot be opened | No |
| Loose `*.frm`, `*.frx`, `*.bas`, `*.cls`, `*.vbp`, `*.vbg`, `*.vbw` | about 75 | The v5.6.86 source (December 2004): forms, their binary resources, modules, project files. Older than the zip above | No |
| Loose `rpt*.Dsr`, `rpt*.dsx`, `rpt*.DCA` | 96 | The 32 report layouts of v5.6.86 (ActiveReports designer files, three per report) | No |
| Loose `*.bak` | 28 | Editor backups of the forms | No |
| Loose `*.AV4DB`, `*.mdb` | 24 | Databases used while developing, including real representatives' data | No. [Stays out](what-stays-out.md) |
| `UnAlteredDatabases/` | 60 | One database from each old release (`Version_000.mdb` to `Version_569.mdb`) with its `.AV4WK` backup, kept to test the upgrade from every old layout. Real data | Only if importing very old databases is wanted. [Stays out](what-stays-out.md) |
| `Setup_AV4/` | 432 | The InstallShield Express project for the AV4 installer, with the runtime files it ships (Jet 4.0, DAO, OCX controls) | No |
| `Setup_JF7/` | 59 | The same for JF7 | No |
| `IMacros/` | 25 | Scripts for iOpus Internet Macros that typed an order into the company's web site, their logs and the macro DLL | No. The web sites they drove are gone |
| `YourAvonMacros/` | 3 | Earlier macros for the same job | No |
| `REG_Key/` | 5 | A small registration tool | No. [Stays out](what-stays-out.md) |
| `*.560`, `*.INI` | 8 | Settings files the program wrote beside itself: report options, search options, fonts, screen sizes, grid layout, FTP | No, but they show which settings were per-computer |
| `ReRegister.rtf`, `License.rtf`, `Win95ReadMe.htm` | 3 | Text shown by the installer | No |
| `*.tmp`, `*.log`, `*.exp`, `*.lib` | about 12 | Build leftovers | No |
