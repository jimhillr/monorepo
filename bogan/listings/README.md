# Listings

One folder per seller: `seller.toml`, one `<id>.toml` per listing and the
photos the listings name, nothing else. Never commit proof files
(invoices, certificates): a hop records only what proof was seen, who
checked it and when (BOGN-007). The format and the rules are in
[bogan_core](../core/src/listing.rs), and `mise run ci` checks every file
here. The curator's checklist is [docs/curation.md](../docs/curation.md).

The folders named `example-*` are made-up sample sellers, marked
`example = true`; they are not real businesses or items.
