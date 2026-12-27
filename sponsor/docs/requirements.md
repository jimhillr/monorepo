# sponsor requirements

What the sponsorship portal promises, and how we know it holds. The format
is in [standards/docs/evals.md](../../standards/docs/evals.md#requirements);
the checks are in [evals.toml](../evals.toml). The `must` for each journey
is still to be written
([requirements-and-evals.md](../issues/requirements-and-evals.md)).

## SPON-001: The portal names its own address

- Priority: should
- Why: People and search engines should learn one address,
  `sponsor.jimhillr.com`, not a `workers.dev` one that anyone can imitate.
- Accept: every page's canonical link and every link in `llms.txt` starts
  with `https://sponsor.jimhillr.com`, and Stripe returns people there
  after checkout.

## SPON-002: People can read what is kept about them

- Priority: must
- Why: Someone about to pay should know, on our own site and in plain
  words, what we keep, what Stripe keeps, for how long, and how to have it
  deleted (PH-304).
- Accept: `/privacy` answers with every entry of
  [privacy.toml](privacy.toml), a link to Stripe's privacy policy and
  privacy@jimhillr.com; every page's footer and `llms.txt` link to it; and
  it carries the same security headers as every other page.
