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
