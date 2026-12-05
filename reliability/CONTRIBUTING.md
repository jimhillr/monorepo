# Contributing to reliability

## Getting Started

### Install Toolchain

reliability is a docs-only project today: it needs no toolchain beyond mise itself
(see the root AGENTS.md "Dev commands"):

```bash
cd reliability
mise install
```

### Build

There is nothing to build yet. The docs are Markdown.

### Test

To run the project's CI task, as CI runs it:

```bash
mise run ci
```

`mise run //:audit` from the repo root checks the repo standards, this
project's README, CONTRIBUTING and user guide included.

## Changing the docs

- Decisions go in `docs/decisions/`, plans in `docs/plans/`, and work items
  as one file each in `docs/issues/`.
- A change to a vendor dependency (a new one, a new candidate, a seat that
  changes state) updates its row in `docs/vendors.md` in the same change.
- Naming a candidate vendor in the register does not approve it. A new
  vendor still needs Jim's sign-off under the vendor rule in the root
  AGENTS.md.
- Follow the root AGENTS.md: "risk" means only risk to end users. Write
  "downside", "hazard" or "what can fail" for everything else.
