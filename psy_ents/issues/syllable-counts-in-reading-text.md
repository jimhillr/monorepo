---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Each verse line starts with the writer's syllable count (`5 In a forest`), and Marp and GitHub show those numbers to the reader; the [user guide](../docs/user/README.md) has a Getting help item telling readers to skip them. Move the counts out of the text a reader sees, for example into an HTML comment after each line (`In a forest <!-- 5 -->`), which Marp and GitHub both hide, and say so under "Writing notes" in the README and in CONTRIBUTING.md. Then drop the "numbers at the start of each line" help item from the guide. Found by [the small_products audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
