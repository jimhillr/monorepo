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
already sell. Phase 1 is in: [`core`](core/) holds the listing schema, the
chain rules and the transparency summary, [`listings/`](listings/) holds
the listings (three made-up examples for now), and `mise run ci` fails on
any listing that breaks a rule. Curators follow
[docs/curation.md](docs/curation.md). The catalog site comes in phase 2.

# Notes

- Payments: use existing currencies, or treat Bogan as the front for
  bringing money into a more centralized socialist currency. This is an
  open question, to be settled in a decision record before any payment code
  is written. The rail and the cart are proposed in
  [cost decision 0001](../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)
  (a link-out cart first, Stripe Connect later), with Bogan's own record
  still to come (`issues/cart-phase-2-stripe-connect-decision.md`).
