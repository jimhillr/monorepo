# 0051: Never redirect to sign-in on its own; every app has a landing page with a Sign in button

- Status: Accepted (Jim asked for the rule on 2026-12-20; the details are
  proposed in this record)
- Date: 2026-12-20
- Deciders: Jim
- Asked by: Jim, 2026-12-20 17:33 UTC: "Ahh based on the phishing results
  we should add a standard to never automatically redirect. Every app
  should have a landing page with a login button if not already auth'ed."
- Standard: [security.md](../security.md#rules) rule 11
- Related: [user trust](../user-trust.md),
  [risk decision 0003](../../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)
  (zero trust access), [decision 0044](0044-one-app-per-product.md) (one
  app per product), [web.md](../web.md) WEB-106 (real status codes)

## Context

On 2026-12-20 Chrome showed its "Dangerous site" phishing page on
pane.jimhillr.com. Google's Safe Browsing report marks jimhillr.com "some
pages unsafe" (a deceptive-site flag from a check on 2026-12-14); every
subdomain checked on its own is clean, and Chrome applies the domain's
flag to them all.

Our internal tools (pane, secret management's approval pages, the merger's
gate state) sit behind Cloudflare Access. A signed-out visit gets a `302`
straight to a login form on `jimhillr.cloudflareaccess.com`, a different
domain, with nothing of ours shown first. That is the shape of a phishing
page: a link on one domain that lands on a credential form on another.
Others protecting sites with Access have reported the same warning. Search
Console will name the flagged URLs; until then this is the most likely
cause, and the rule is worth having either way, because people should see
whose site they are on before they are asked to sign in.

The product apps (Blue Eel, Cookbook, Cahokia) already start Auth0 sign-in
only from the AccountButton's click. Pane's Worker redirects every
signed-out browser GET to Access (`pane/cloudflare/src/redirect.rs`), and
Access protects the whole pane host.

## Decision

1. Every app's `/` answers `200` on its own host with a landing page that
   says what the app is and has a **Sign in** button. A signed-in visitor
   gets the app.
2. Sign-in starts only from a click. No `3xx`, meta refresh or on-load
   script sends a signed-out browser to Auth0 or Access.
3. Behind Access, protect the app's paths (`protect_path`), not the whole
   host, so `/` is public and the button links into the protected path.
   Links we send people point at the landing page with a same-host `next`
   path, never into the protected path.
4. The landing page shows only public content.
5. APIs answer `401` or `403`, never a redirect.
6. The weekly live check enforces it
   ([risk/issues/live-check-landing-pages.md](../../../risk/issues/live-check-landing-pages.md)).

## Options considered

- **Keep the redirect and ask Google for a review.** A review clears this
  flag, but the next crawl of the same pattern can bring it back, and
  people still meet a login form with no context.
- **Make Access's login page look like ours.** Branding changes its look,
  but the form is still on another domain, reached without a click.
- **Landing page on our host, sign-in on click (chosen).** Free; a
  Worker route and an Access path change per tool.

## Consequences

- Pane moves its Access app from the whole host to its app paths and
  serves a public landing page:
  [pane/issues/landing-page-no-access-redirect.md](../../../pane/issues/landing-page-no-access-redirect.md).
- Secret management's approval link goes through a public page with a
  Sign in to approve button:
  [secrets/issues/approve-link-landing-page.md](../../../secrets/issues/approve-link-landing-page.md).
- The live check changes from "an Access surface must redirect" to "its
  `/` must answer `200`, and only its protected paths redirect".
- Cost: $0 now, at 5x and at 100x (a static page per tool; Workers and
  Access stay on their current plans).
- Risk: lowers the chance users are taught to type credentials into a
  page they reached without clicking, and removes the pattern Safe
  Browsing flags. The landing page is a new public surface, so it is
  claimed in each project's threat model and carries no non-public data.
