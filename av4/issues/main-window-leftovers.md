---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 75
added: 2026-12-24
---

Finish what the main window (`av4_desktop`, docs/legacy/main-window.md) says is not built yet or guesses at. (1) Run the 5.12.8 demo on Windows and check the Backup Options guesses: how its three settings are written, which choice a new setup starts on, where Auto puts the backup ("Backup Destination"), and what "Auto Open" does. (2) Repair Database, Compact Database and Compact DB on Exit. (3) Print Screen, and the three Misc resets with window sizes remembered (AVF-102). (4) Help, About, and opening the two web links in the browser. (5) The notice an evaluation copy shows on New Database, which names a web site: Jim's wording. (6) Show Options after New Database, once Options exists. (7) Web Submission opens the order summary only (AVF-131), once that screen exists. (8) The dates table update at shut-down (AVF-028). Registration (Register menu, Order This Software, "Your Name ?") is issues/registration-and-evaluation.md; Import Product Database is the product file to-do. Found by the [second white-box pass](../docs/reviews/2026-12-26-white-box-review-second-pass.md) in `Main` of `Av4_Load.bas` and `Av4_Main.Frm`: (9) the opening picture, shown for two seconds unless `HideSS=1` is set under `[SplashPage]`. (10) The warning at start when Windows' decimal symbol is not a point. (11) The installer makes double-clicking a `.AV4DB` file start the program with the file's name (the program already takes it from there).
