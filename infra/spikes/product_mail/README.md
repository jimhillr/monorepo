# product_mail

A one-off trial for
[standards decision 0055](../../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
item 3 ([to-do](../../issues/product-mail-address-spike.md)): can a product
have mail on its own host while that host keeps serving the site?

It is one throwaway Email Worker,
[`jhr-sv-s1-f0e6j289`](../../docs/resources/jhr-sv-s1-f0e6j289.toml). It
answers a test mail from the address the mail came to, says what
Cloudflare's SPF, DKIM and DMARC checks made of it, and keeps nothing. No
page shows these addresses.

## What it tries

| Address | Question |
| --- | --- |
| `privacy@blue-eel.jimhillr.com` | Does mail reach a host whose site is behind a proxied `CNAME`? Cloudflare's docs say other records on such a name "are not supported" |
| `privacy+blue-eel@jimhillr.com` | Does a rule for the exact address catch the plus form with the subaddressing switch off? |

## Steps

1. This folder lands and Push Main deploys the Worker. Nothing reaches it
   yet: a routing rule needs its Worker to exist first.
2. A second PR turns Email Routing on for `blue-eel.jimhillr.com` and
   adds both rules in [`email_routing.rs`](../../src/stacks/email_routing.rs).
3. One mail from an outside mailbox goes to both. An answer that
   arrives has passed DMARC, because `jimhillr.com` publishes `p=reject`;
   the mailbox's "show original" gives SPF and DKIM one by one.
4. A last PR writes the result into decision 0055 and
   [email.md](../../../standards/docs/email.md), and removes this folder,
   the Worker, the losing rule and the to-do.

**Never destroy the `cloudflare_email_routing_dns` resource step 2 adds.**
In provider 5.30.0 its delete call leaves out the subdomain
([source](https://github.com/cloudflare/terraform-provider-cloudflare/blob/v5.30.0/internal/services/email_routing_dns/resource.go)),
and the same call without one turns Email Routing off for all of
jimhillr.com, `privacy@` included. If the host form loses, a `removed`
block makes OpenTofu forget it; the leftover `MX` records do no harm.

## Cost

$0: one Worker and a few messages, inside what the account already
includes. `blue-eel.jimhillr.com` uses 1 of the zone's 30 mail domains.
