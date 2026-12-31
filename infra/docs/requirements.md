# infra requirements

What infra promises about the settings our products run on: their web
addresses, sign-in, the walls in front of private pages, and the keys that
change them. It is for Jim, who approves those changes, and for the people
whose data and sign-ins depend on them. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-26 from the [README](../README.md), the
[infrastructure rules](../../standards/docs/infra.md), infra decisions 0002
and 0003 and standards decisions 0007, 0009, 0010 and 0011. "The code" is
`src/`, and a "plan" is the list of changes OpenTofu would make to the live
settings. INFR-004 began as SECR-004, which
[secrets](../../secrets/docs/requirements.md) left for infra. Promises that
aren't kept yet, and the ones with no check in production, are in
[a to-do](../issues/requirements-production-proof.md).

## INFR-001: Changing a setting never deletes anyone's data

- Priority: must
- Why: One wrong line could delete the accounts people sign in with, and
  nothing brings those back.
- Accept: a plan that would delete or replace anything that holds data is
  refused, and so is one for a kind of thing nobody has checked yet; every
  delete that is allowed is listed for Jim before he approves it, with
  what stops working and for how long.

## INFR-002: No secret is kept in the saved state

- Priority: must
- Why: The saved state is copied and kept for every version, so a key that
  lands in it has leaked for good.
- Accept: a plan that would save a secret's value is refused, whether we
  set the value or the vendor makes it, and encrypting it is no excuse;
  what a plan or a mint prints names what changes, never a secret.

## INFR-003: A change to who can get in waits for Jim

- Priority: must
- Why: Whoever can change a key or a sign-in rule can reach everything
  behind it, so an agent must never do that alone.
- Accept: a new key or sign-in app, a change to what one may do, to the
  wall in front of a private page or to the rules on `main` is made only
  after Jim approves that run, on top of his approval of the pull request;
  what is applied is exactly the plan he was shown; a plan that would
  loosen this approval is refused. A sign-in app's own name and addresses
  need only the pull request.

## INFR-004: Every private page's sign-in wall is written in code

- Priority: must
- Why: A wall made by hand can be dropped or loosened with nobody seeing
  it, and pane, secret management and the merge gate sit behind one.
- Accept: every Cloudflare Access application in our account is in the
  code; a stranger who opens a private page is sent to sign in, on every
  address that serves it; a new address isn't served until its wall is up.

## INFR-005: Our sites are reached only over an encrypted connection

- Priority: must
- Why: People sign in and practise on these sites from school and café
  networks, where an open connection can be read or changed.
- Accept: on every jimhillr.com site, a plain `http` request is sent to
  the same address over `https` or refused, never answered with a page;
  nothing older than TLS 1.2 is accepted; the certificate is valid.

## INFR-006: Signing in returns people only to our own sites and apps

- Priority: must
- Why: If a sign-in could return to someone else's address, that site
  could take over the person's account.
- Accept: each app's sign-in can return only to addresses the code lists:
  that app's own live site, by name; never a preview of a change nobody
  has reviewed, and never a program on someone's own computer. The one
  exception is a product with an app installed there: its sign-in may also
  return to that same device, only to the fixed addresses the app
  listens on while someone signs in, or that open the app on a tablet.

## INFR-007: A setting changed by hand is noticed within a week

- Priority: should
- Why: A change made in a dashboard skips review, and the next apply
  silently undoes it.
- Accept: every setting in the code is compared with the live one at least
  once a week; a difference shows red on pane and names the setting, never
  its value; a comparison that couldn't run shows red too, not green.

## INFR-008: Changing a setting can't start a bill

- Priority: should
- Why: Jim pays for everything until there is revenue.
- Accept: a plan that adds something that can bill, or goes past a budget
  Jim set, is refused before it is applied; Cloudflare emails Jim when a
  month's usage charges reach $5.

## INFR-009: Each key can do only its own job

- Priority: should
- Why: If one key leaks, it should put one thing at risk, not everything.
- Accept: a key infra makes has exactly the permissions the code lists for
  its job; one product's deploy key can't touch another product, and a new
  one that can is deleted instead of stored; no code is built while a key
  is within its reach.

## INFR-010: An approved change goes live with nothing more to do

- Priority: should
- Why: Jim, 2026-12-15: "NEVER ask for manual tasks if it can be done with
  IaC." A change that lands and then waits unseen looks done when it isn't.
- Accept: a landed change is applied without anyone clicking through a
  vendor's dashboard; Jim is asked only when there is something to
  approve, and only about the newest plan; a change that failed to apply
  shows red.
