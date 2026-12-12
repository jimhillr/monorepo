# Subdomains on jimhillr.com

Any deployed app may be served at `<project>.jimhillr.com`, through a
record in the `jimhillr.com` zone, which is code in `infra`
([decision 0043](decisions/0043-project-subdomains.md)).

Jim, 2026-12-12: "We can now add a standard that says any app that is
deployed can have a dns entry to {project}.jimhillr.com". This puts
[decision 0031](decisions/0031-jimhillr-com.md) ("every web app lands on
a jimhillr.com subdomain") into practice now that the zone's records are
code ([zones.rs](../../infra/src/stacks/zones.rs), PR
[#1404](https://github.com/jimhillr/monorepo/pull/1404)).

## Rules

| ID | Rule |
| --- | --- |
| SUB-001 | **Any deployed app may have one.** A project whose `mise run deploy` publishes a Cloudflare Pages site may add its host without asking Jim; the PR that adds it is reviewed like any infra change. Nothing that isn't deployed from `main` gets a record. |
| SUB-002 | **The label is the deploy name without `jimhillr-`.** `jimhillr-cookbook` is `cookbook.jimhillr.com`, `jimhillr-bear-down` is `bear-down.jimhillr.com` and `jimhillr-blue-eel` (sparkhill's second site, see [naming](naming.md#cloudflare-pages-projects)) is `blue-eel.jimhillr.com`. Labels are kebab-case and one level deep: `a.b.jimhillr.com` isn't covered by the zone's free certificate. |
| SUB-003 | **DNS is code only.** The host is a `Host` entry in `zones()` in [infra/src/stacks/zones.rs](../../infra/src/stacks/zones.rs), applied by the infra workflow. Nobody adds, edits or deletes a record in the Cloudflare dashboard, with `wrangler` or through the API ("Just-in-time zero trust access" in `AGENTS.md`). |
| SUB-004 | **Reserved labels.** The apex, `www`, `me` and `app` are the jimhillr site's and Jim's (decided by Jim on 2026-12-09 and 2026-12-12). A project never takes a label that names something other than itself, such as `mail`, `api`, `auth`, `login`, `admin` or `status`, and a label is never reused for another project. |
| SUB-005 | **Each host is its own origin.** No cookie, storage or sign-in is ever scoped to `.jimhillr.com`, so products stay separate companies ([decision 0021](decisions/0021-tenant-scoped-product-data.md)). The app links to its own pages, never to GitHub. |
| SUB-006 | **The project claims the host.** The PR that adds the host also names it in the project's threat model (so the live checks probe it), in its `docs/isolation.md` under the `cloudflare-account` section (the zone is in that account; moving out means pointing a new domain at the same site and redirecting the subdomain), and, when the site's canonical address changes, in its `DEPLOY_URL` and canonical links ([web.md](web.md)). Sign-in callback and allowed-origin changes for the new host are credential changes and wait for Jim ([secrets/AGENTS.md](../../secrets/AGENTS.md)). |

The `pages.dev` address keeps working after a host is added; nothing is
deleted. Removing or renaming a host retires it in
[resources.toml](../resources.toml) with Jim's approval
([resources.md](resources.md)).

## How to add a host

1. Check the app deploys from `main` and find its Pages project name in
   its `wrangler.toml` (`jimhillr-<name>`).
2. Add one entry to the `jimhillr.com` zone's `hosts` in
   [zones.rs](../../infra/src/stacks/zones.rs), with a comment saying who
   asked and when:

   ```rust
   // cookbook (SUB-001), asked by Jim on 2026-12-12.
   Host {
       label: "cookbook",
       target: Target::Pages("cookbook"),
       existing_record: None,
   },
   ```

   `Target::Pages` takes the Pages project name without `jimhillr-`; the
   stack makes the proxied `CNAME` to `jimhillr-<name>.pages.dev` and the
   Pages custom domain. `Target::Redirect("<label>")` makes a host that
   301s to another host of the zone instead. `existing_record` is only for
   a record made by hand before the zone was code, so leave it `None`.
3. Run `mise run synth` in `infra`, commit `src/` and `out/` together
   ([infra standard](infra.md)), run `mise run ci` there, and do SUB-006 in
   the same PR.
4. Open the PR on GitHub. Once it lands, the infra workflow's plan shows
   one `cloudflare_dns_record` and one `cloudflare_pages_domain` to add;
   Cloudflare issues the certificate within minutes. Check that
   `https://<label>.jimhillr.com/version.json` names the deployed commit.

A Worker (pane, telemetry) can't use a host yet: `zones.rs` only serves
Pages projects and redirects. Adding a Worker custom domain target is
[an infra issue](../../infra/issues/zone-worker-hosts.md).

## Cost

$0. Records, proxying, certificates and Pages custom domains are free on
the zone's free plan. The tightest limit is the zone's 200 DNS records
(4 used on 2026-12-12); the [plan](plans/2026-11-jimhillr-com.md#cost-at-scale)
says what happens past it.
