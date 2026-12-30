# Version 4 books

The painted books, finished one round at a time. Each folder holds two files:

| File | For | Shape |
| --- | --- | --- |
| `<book>-spreads.pdf` | Reading on screen | 14 pages: the covers side by side, the 12 spreads, then the "Meet the Psy-Ents" and "More Psy-Ents adventures" pages |
| `<book>-booklet.pdf` | A home printer | 7 letter sheets, two-sided, flipped on the short edge, folded and stapled |

People download them from the book's page on the [website](../../site/README.md).
They are Git LFS files, so a clone holds only pointers. To get one book:

```bash
git lfs pull --include "psy_ents/v4/books/01-go-climbing/*" --exclude ""
```

`psy-ents art book` ([cli/README.md](../../cli/README.md#book)) sets them from
the passed pictures that the [run records](../runs/) name.
