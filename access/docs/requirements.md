# access requirements

What the Admin area promises the people who write to a product and the
person who runs it. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-24 from
[standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
item 8, which Jim approved the same day (PR 2121). They wait for his
approval here.

## ACCS-001: Only counts and dates leave a product

- Priority: must
- Why: Someone who writes to a product wrote to that product, not to the
  tools we use to run it.
- Accept: what a product answers holds how many wait in each inbox and when
  the oldest is due; a name, an address, any text or any other field is
  refused.

## ACCS-002: The Admin inbox is the same in every product

- Priority: should
- Why: One person runs every product and shouldn't have to learn each one.
- Accept: the inboxes come in the same order with the same names, whatever
  order the product lists them in, and one the product doesn't have is left
  out.
