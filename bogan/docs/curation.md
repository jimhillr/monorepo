# Curation checklist

How a curator (Jim, to start) reviews a new seller or listing before it is
published. Every listing reaches `main` through a pull request, and only a
curator approves one. `mise run ci` checks the shape of each file
(`bogan/core`); this list is what the files can't show. The rules come from
the [product brief](plans/2026-11-product-brief.md) and the
[requirements](requirements.md).

## A new seller

1. The seller is one Jim invited (invite-only at first, 5 to 10 sellers).
2. The seller agreed, in writing, to publish every name and place their
   files show, and knows that names stay in git history after removal.
   Put the date in `consent_on` (BOGN-011).
3. Their own web presence matches what they say they make: a site, a shop
   on another marketplace, a farm stand page or social posts of their work.
4. Their first listing's `making` hop is at least `documented` (Jim,
   2026-11-28). Later listings may be `declared`.

## Every listing

1. **A named maker** (BOGN-001). The `making` hop names a person or
   workshop. A reseller names the maker it buys from.
2. **No hidden hops** (BOGN-002). Ask what happens between the material
   and the buyer. A step the seller doesn't know is written
   `who = "unknown"`, never left out.
3. **Evidence** (BOGN-003). Only a curator sets `documented` or
   `verified`:
   - `documented`: you saw proof (an invoice, a certificate, a photo of a
     label or batch) and it matches the claim. Write what you saw in
     `proof` and set `checked = { by, on }`. **Never commit the proof
     file** (BOGN-007); delete it from wherever the seller sent it once
     checked.
   - `verified`: you checked it directly (a video call of the workshop, a
     visit, a call to the supplier). Set `verified = { by, on, note }`.
4. **Not white-label or copy-cat** (BOGN-005):
   - Reverse image search every photo by hand (Google Lens or TinEye in a
     browser, free). A match on a wholesale or stock site means no.
   - The price is plausible for hand work at that size.
   - The design isn't a knock-off of another seller's product.
5. **The buy link** (BOGN-006) is a page the seller controls, over https,
   or an email address.
6. **No labels of our own** (BOGN-004): the title and descriptions don't
   add "ethical", "local" or "sustainable" beyond what the chain shows.

## Removing a listing or seller

A listing that breaks a rule is removed in a PR whose description gives
the reason, so it stays in git history. A seller with two removed listings
is removed. A seller who asks to leave has their folder deleted from
`main` within a week (BOGN-011).
