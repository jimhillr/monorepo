---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 75
added: 2026-12-24
---

Finish what the main window (`av4_desktop`, docs/legacy/main-window.md) says is not built yet or guesses at. (1) Run the 5.12.8 demo on Windows and check the Backup Options guesses: how its three settings are written, which choice a new setup starts on, where Auto puts the backup ("Backup Destination"), and what "Auto Open" does. (2) Repair Database, Compact Database and Compact DB on Exit. (3) Print Screen, and the three Misc resets with window sizes remembered (AVF-102). (4) Help, About, and opening the two web links in the browser. (5) The notice an evaluation copy shows on New Database, which names a web site: Jim's wording. (6) Show Options after New Database, once Options exists. (7) Refuse a second running copy. (8) The Manual backup window when the window is closed by its X, not only by Exit. (9) Web Submission opens the order summary only (AVF-131), once that screen exists. (10) The dates table update at shut-down (AVF-028). Registration (Register menu, Order This Software, "Your Name ?") is issues/registration-and-evaluation.md; Import Product Database is the product file to-do. Found by the [second white-box pass](../docs/reviews/2026-12-26-white-box-review-second-pass.md) in `Main` of `Av4_Load.bas` and `Av4_Main.Frm`: (11) starting the program by double-clicking a database, which opens that database after a warning question. (12) The opening picture, shown for two seconds unless `HideSS=1` is set under `[SplashPage]`. (13) The warning at start when Windows' decimal symbol is not a point. (14) A last-used entry saved as empty shows on the File menu as its number and nothing else.
