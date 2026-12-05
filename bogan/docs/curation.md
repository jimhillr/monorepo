# Curating a Bogan listing

The curator (Jim, for now) checks every new seller and listing before it
is published. Until Bogan has a management app, a listing is published by
merging the pull request that adds its files, so **the curator's review of
that pull request is the curation**. This is the checklist for it, from
the [product brief](plans/2026-11-product-brief.md) and the
[requirements](requirements.md).

`mise run ci` already enforces the schema and the chain rules
([`core/src/rules.rs`](../core/src/rules.rs)): a named `making` hop, a
chain that ends at the hop that reaches the buyer, `unknown` instead of a
blank, the records each evidence level needs, a buy link, consent for a
real seller and no files beyond listings and their photos. The checklist
is what a machine can't check.

## A new seller

1. The seller is one of the 5 to 10 Jim invited (invite-only at first).
2. Their application gave consent to publish each name and place in
   `seller.toml`, and `consent.on` is the date of it (BOGN-011).
3. Their own web presence (site, shop, social pages) matches the name,
   place and kind of work they describe.

## Every listing

1. **The maker is real.** The `making` hop names a person or workshop the
   seller can show, not a brand on a generic product. A reseller names the
   maker it buys from.
2. **A seller's first listing** has its `making` hop at least
   `documented` (Jim, 2026-11-28). Later listings may be `declared`.
3. **Reverse image search** each photo by hand (Google Lens or TinEye in a
   browser, both free). A match on a wholesale site or another seller's
   shop is a white-label or copy-cat listing: don't publish it (BOGN-005).
4. **The price is plausible** for hand work of that kind; a hand-made
   price far under the going rate is a sign of resold stock.
5. **No proof in the pull request.** Look at proof where the seller sent
   it. The hop records only what was seen (`proof`), who checked it and
   when (`checked = { by, on }`), never the file (BOGN-007).
6. **`verified` only for what you checked yourself**, such as a video call
   of the workshop or a call to the supplier, recorded as
   `verified = { by, on, note }`.
7. **Unknowns stay unknown.** A hop the seller doesn't know is written
   `who = "unknown"`, never dropped to make the chain look shorter
   (BOGN-002).
8. **No labels of our own.** The title and text claim nothing ("ethical",
   "local", "sustainable") that the chain doesn't show (BOGN-004).

## Removing a listing or a seller

A listing found to break the rule is removed in a pull request whose
description gives the reason, so the git history keeps it. A seller with
two removed listings is removed, with all their files. A seller who asks
to leave has their files deleted from `main` within a week (BOGN-011).
