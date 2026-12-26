# Differences kept on purpose

[The side-by-side suite](decisions/0003-side-by-side-test-suite.md) plays
one plan on release 5.12.8 and on version 6 and reports whatever differs.
This page is the whole list of differences that are meant. The comparer
(`parity/src/differences.rs`) forgives exactly these. Anything else it
reports is a bug in the port, or a new line here that Jim has agreed to.

## Forgiven by the comparer today

| Difference | Why |
| --- | --- |
| The version number in a window's title | The port is version 6 and says so (Jim, 2026-12-24). The rest of the title must match. |
| The run history table | It holds the version and the time of each start. |
| The card columns of Customers | The port keeps card details only encrypted (AVF-009). They are left out of both sides and out of every report. |
| The file format | Release 5.12.8 saves a Jet file and version 6 saves SQLite. Both are read into the same plain rows before they are compared. |
| Pictures of the screen | The port draws with another toolkit. Pictures are shown side by side for a person and not compared. |

## Meant, and not forgiven yet

These are differences we intend. The comparer will report them until the
first real run shows what they look like in the results; then each gets
its rule above.

- Two payment columns the original never made
  ([to-do](../issues/payments-has-two-columns-the-original-never-made.md)).
- Palm sync, sending an order to the company's web site, and FTP are
  left out of the port, so their menu entries and windows are too.
- Settings are kept in the user's own settings folder, not the Windows
  folder.

## Not decided

- **A backup's set-aside name when a folder has a dot in it.** Before a
  backup replaces an older one, the original renames the older one, and
  works the new name out by swapping every dot in the whole path. In a
  folder such as `C:\Data.2012` the rename fails without a word, and
  the backup can then fail while the program still says it succeeded.
  Version 6 changes only the file's ending, so the backup works. Jim
  decides whether that counts as a fix to keep or a difference to copy.

- **Nothing stored, or an empty value.** The original leaves some
  columns with nothing in them where the port may store empty text or a
  zero. If the first run shows this, Jim decides whether the two count
  as the same.
