---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 176
added: 2026-12-26
---

Before any difference is blamed on the port, find the noise: have Jim run one short plan on release 5.12.8 twice and compare the two results folders with `av4-parity compare`. Whatever differs between two runs of the same program (a clock on a window, a time stored in a row, row order) gets a rule in [`parity/src/differences.rs`](../parity/src/differences.rs) and a line in [parity differences](../docs/parity-differences.md). The same check on version 6 twice. Also settle here, with Jim, whether a column with nothing stored and an empty one count as the same.
