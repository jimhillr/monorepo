# Curating Bogan listings

How the curator (Jim, for now) reviews a seller and a listing before it is
published. Until Bogan's management app exists, a listing is published by
merging the pull request that adds its files, so the curator's review of
that pull request is the curation (product brief, "The smallest first
version"). `mise run ci` in `bogan/` checks every rule a machine can; this
checklist is the rest.

## The files

Each seller has a folder in [`bogan/listings/`](../listings/) named by its
id, holding:

- `seller.toml`: `id` (the folder's name), `name`, `where` (town and
  region), and `consent_on`, the date the seller agreed to publish every
  name and place in their files (BOGN-011).
- One `<id>.toml` per listing, in the shape the
  [product brief](plans/2026-11-product-brief.md#supply-chain-transparency-as-data)
  shows: `id` (the file's name), `seller`, `title`, `price`, `buy_url`,
  `photos` and one `[[hop]]` per step, in order, from raw material to the
  buyer.
- The photos a listing names, and nothing else.

The sample sellers and listings, `example-*`, have `example = true` and a
title starting "Example:". They are not real and not for sale.

## What CI checks

`bogan_core` ([`core/`](../core/README.md)) fails the build when:

- no `making` hop names a person or workshop, or it says `unknown`, only a
  place, or a description such as "factory in China" (BOGN-001);
- the chain doesn't end with the `selling` or `shipping` hop that reaches
  the buyer, or a hop leaves `what`, `who` or `where` blank instead of
  `unknown` (BOGN-002);
- a hop's evidence level isn't `declared`, `documented` or `verified`, a
  `documented` hop lacks `proof` and `checked = { by, on }`, a `verified`
  hop lacks `verified = { by, on, note }`, or a `declared` hop carries
  either (BOGN-003);
- `buy_url` isn't an `https://` link or a `mailto:` address (BOGN-006);
- a seller folder holds anything but its `seller.toml`, its listings and the
  photos they name, such as an invoice or certificate (BOGN-007), or has
  no `seller.toml` with a `consent_on` date (BOGN-011).

## What the curator checks

For a new seller:

1. The seller agreed, in writing, to publish each name and place in their
   files, and knows that names stay in git history after removal. Put the
   date in `consent_on`.
2. The maker's own web presence matches the seller: a site, a market
   listing or a social page showing the same work.

For every new listing:

1. **The seller's first listing** has its `making` hop at least
   `documented` (Jim, 2026-11-28). Later listings may be `declared`.
2. **Reverse image search** each photo by hand (Google Lens or TinEye in a
   browser, free). A match on a wholesale site or another seller's shop
   means a white-label or copy-cat listing (BOGN-005): don't publish it.
3. **Plausible price** for hand work of that size and material.
4. **Proof, never the file.** Look at the proof where the seller sent it.
   Write only a short description in `proof` (such as "Mill invoice,
   October 2026") and yourself and the date in `checked`. Never commit the
   file, a scan or a photo of it: the repo is public and git keeps
   everything (BOGN-007).
5. **`verified` only from a direct check** you made yourself (a video call,
   a visit, a call to the supplier), with how in `note`.
6. **Unknown, not missing.** A step the seller doesn't know stays in the
   chain with `who = "unknown"` rather than being left out (BOGN-002).

## Removing a listing or a seller

A listing found to break the no white-label rule is removed by a pull
request whose description gives the reason, so it stays in git history. A
seller with two removed listings is removed, and so is a seller who asks:
delete their folder from `main` within a week (BOGN-005, BOGN-011).
