# Bogan

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/bogan.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

Bogan is an original online marketplace built around supply-chain
transparency. It is for small sellers and makers, and for the buyers who
want to see where their goods come from: each listing shows who made the
item, where it came from and each hop it took on the way to the buyer.

Bogan has one seller rule that big marketplaces lack: no white-labelled or
copy-cat listings. A seller may not relabel generic goods as their own
brand or list knock-offs of another seller's product. How the rule is
enforced, and what the first version is, are in the
[product brief](docs/plans/2026-11-product-brief.md) (approved by Jim on
2026-11-28).

Bogan is Algonquin for a quiet tributary or backwater. Bogan brings
transparency to all the tributaries that feed into a big marketplace: we
value the little guys and want consumers to have a real choice.

Bogan is a codename. The product is planned to ship as **Bristlecone
Market**, part of a larger Bristlecone project still to be introduced (Jim,
2026-11-28). Keep the `bogan` folder, prefix `BOGN` and
`jimhillr-bogan` names until that project is set up.

The first version is a curated catalog that links out to where sellers
already sell. Phase 1 is in: [`core`](core/src/lib.rs) holds the listing
and seller schema, the chain rules and the transparency summary, and
[`listings/`](listings/README.md) holds three sample listings that CI
checks. How a curator reviews a listing is in
[docs/curation.md](docs/curation.md). The catalog site is phase 2.

# Notes

- Payments: use existing currencies, or treat Bogan as the front for
  bringing money into a more centralized socialist currency. This is an
  open question, to be settled in a decision record before any payment code
  is written (`issues/propose-payments-decision.md`).
