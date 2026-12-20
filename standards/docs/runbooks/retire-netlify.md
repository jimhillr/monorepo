# Retire Netlify

- **Kind:** one-time
- **Status:** done 2026-12-19 (Jim deleted every Netlify resource: the site, its DNS zone and the team)
- **Time:** about 10 minutes
- **Cost:** $0. Netlify's free plan costs nothing today (unverified: check
  its billing page in step 1); this removes a vendor that isn't approved
  (cost/AGENTS.md).

## What it's for

`jimhillr.com`, `www`, `me` and `app` used to be served by the Netlify
site `jimhillr` (`jimhillr.netlify.app`), with DNS on Netlify DNS. After
the DNS move ([runbook](move-jimhillr-com-dns-to-cloudflare.md)) and the
site's rebuild in the repo (`me`, served from Cloudflare
Pages), nothing uses Netlify. This deletes what's left there.

## Why a person

Deleting a site, a DNS zone and an account in a vendor dashboard is a
deletion in Jim's own account. Netlify isn't in IaC, and agents hold
no Netlify credential.

## Before you start

- The four names load the rebuilt site from Cloudflare Pages, not Netlify:
  in Cloudflare, DNS > Records shows them pointing at the Pages project,
  not at `jimhillr.netlify.app`, and each page loads with a valid
  certificate. An agent confirms this when it closes the last issue of
  the `jimhillr.com site` epic.
- The rebuilt site has everything from the Netlify site that Jim wants to
  keep.
- Signed in to Netlify (app.netlify.com) as the team owner.

## Steps

1. **Check billing.** Team settings > Billing: note the plan and any
   charge. If it shows a paid plan or add-on, downgrade to Free first.
2. **Delete the site.** Sites > jimhillr > Site configuration > General >
   Danger zone > **Delete this site**. Type the name to confirm.
3. **Delete the DNS zone.** Domains > jimhillr.com > **Delete DNS zone**.
   It no longer answers for the domain (the nameservers point at
   Cloudflare), so this changes nothing live.
4. **Delete the account**, if no other site is on it: User settings >
   General > Danger zone > **Delete account**. Otherwise, remove any
   payment method from Billing.

## Where secrets go

None. If any Netlify personal access token exists (User settings >
Applications), it goes with the account; delete it first if you keep the
account.

## Verify

- `https://jimhillr.netlify.app` answers "Not Found" from Netlify.
- `https://jimhillr.com`, `www`, `me` and `app` still load the rebuilt site.
- Tell the project "Netlify is retired" so an agent deletes this issue
  file.

## Undo or rotate

A deleted Netlify site can't be restored. That's why the first check
under "Before you start" must hold: the names already serve from
Cloudflare Pages, and the rebuilt site's source is in the repo, so a new
deploy anywhere brings it back.
