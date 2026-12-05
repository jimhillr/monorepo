---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

psy_ents is a `product` (decision 0019) with no `docs/requirements.md`, so its eval coverage badge reads "0%, no requirements" with a warning on the `evals-results` branch, and [evals.md](../../standards/docs/evals.md#eval-coverage) says a project under the warning level gets a TODO to write requirements; none was filed until [the small_products audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).

Draft `psy_ents/docs/requirements.md` with the `PSYE` prefix ([naming.md](../../standards/docs/naming.md#requirement-prefixes)), marked as a first guess at Jim's intent, in a PR on its own labelled `needs-human` so Jim approves it. Base each requirement on what the README, `royalty.toml` and the [user guide](../docs/user/README.md) already promise. Candidates to put to him:

- PSYE-001 (must): each story reads aloud from its title to an ending, in 4-line stanzas that keep the README's cadence (at least 5 syllables a line).
- PSYE-002 (must): each story teaches one named science idea through the ents' adventure.
- PSYE-003 (should): each story opens as slides with the Marp CLI, one verse per page, with no blank or stray pages.
- PSYE-004 (should): every story is listed in the README and the user guide.

Then add the matching evals (see [add-evals](add-evals.md)).
