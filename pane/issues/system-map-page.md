---
kind: todo
priority: priority
tags: [agent-generated]
epic: "System map / Phase 1: the map"
order: 20
added: 2026-12-23
---

Build the System page at `/system` from [pane decision 0005](../docs/decisions/0005-system-map.md): the snapshot writes `system-map.json` with generated boxes, binding arrows and any `docs/system.toml` facts; the layout is a pure function in `pane_model`; the page draws SVG and the same content as a list, phone first, with the vendor filter, a details sheet and the view in the address. Projects with no file say "Arrows not written yet". The format, its reader (`pane_snapshot::system_map`) and its rules are in [system-diagrams.md](../../standards/docs/system-diagrams.md#the-system-file). Add the PANE-018 evals to [evals.toml](../evals.toml) and a section to the [user guide](../docs/user/README.md). Done when every declared Worker, site, database and bucket is on the map and no level draws over 15 boxes without splitting.
