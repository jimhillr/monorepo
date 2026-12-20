# 0052. Watch search presence and site reputation with Search Console, Bing Webmaster Tools and a daily job

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-20
- Asked by: Jim, 2026-12-20 17:43 UTC: "Based on what we found during
  the malicious website remediation we should add some standards are seo
  and how we ensure we audit things to ensure our SEO is top notch.
  Things like search console. Do a deep dive into this space and write up
  some standards."
- Standard: [web.md](../web.md), WEB-5xx
- Related: [decision 0028](0028-web-checks.md) (Lighthouse CI and the site
  check, which test our pages before and after deploy), security rule 11
  and decision 0051 (landing page, no automatic redirect to sign-in),
  [operate decision 0003](../../../operate/docs/decisions/0003-job-engine.md)
  (job engine), [vendor register](../../../reliability/docs/vendors.md)
  row 24

## Context

Decision 0028 checks that each page is built right for search engines.
Nothing told us how the engines and browsers actually treat our sites.
On 2026-12-20 that gap showed:

- Google Safe Browsing had marked `jimhillr.com` "some pages unsafe"
  since 2026-12-14. Chrome showed a "deceptive site" page on
  `pane.jimhillr.com`, and would on every other host of the domain,
  products included, because Safe Browsing judges a registrable domain.
- We had no Search Console property, so Google had no one to email, and
  we could not see which URL was flagged or request a review. Jim
  verified `jimhillr.com` that day; Google added the TXT record through
  Cloudflare and PR
  [#1784](https://github.com/jimhillr/monorepo/pull/1784) adopted it into
  IaC.
- The likely trigger is our Zero Trust hosts sending every visitor
  straight to a sign-in page on `cloudflareaccess.com`, the shape of a
  phishing kit. Others protecting sites with Cloudflare Access and other
  single sign-on have reported the same warning. Security rule 11 (PR
  [#1785](https://github.com/jimhillr/monorepo/pull/1785)) fixes the
  pattern; this record is about seeing the next one.

What a solution must do (AGENTS.md): run as a deterministic job, not an
agent or a forge schedule; credentials minted and approved through
secret management; settings in IaC; two SaaS seats and one self-hosted
seat where a vendor is involved; never break a vendor's terms; free, or
billed within a checked budget (cost decision 0002).

### What the services offer (checked 2026-12-20)

- **Google Search Console** (free). Its API has properties, sitemaps
  (list, submit), Search Analytics (clicks, impressions, CTR, position by
  query, page, country, device; AI Mode is counted in the totals and
  can't be split out) and URL Inspection (index status, Google's chosen
  canonical, rich result status; 2,000 a day and 600 a minute per
  property). **Security issues and manual actions are not in the API**:
  they are only in the web console and in emails to owners and full
  users. A Domain property, verified by a DNS TXT record, covers every
  subdomain and protocol. A service account can be added as a user, which
  is how a job reads without Jim's own sign-in.
- **Bing Webmaster Tools** (free). An API key gives query stats, crawl
  issues, URL and sitemap submission; Microsoft is retiring the old SOAP
  and POX endpoints for REST, so we use REST only. It can import sites
  from Search Console. Bing powers several other search and AI products,
  so it is the second engine that matters.
- **IndexNow** (free, open protocol). One request tells Bing, Yandex,
  Naver, Seznam and Yep which URLs changed; the site hosts a key file.
  Google doesn't take part. Bing no longer accepts sitemap pings.
- **Google Safe Browsing**. The free Safe Browsing API is non-commercial
  only. The commercial version is **Web Risk**: Lookup API free for the
  first 100,000 calls a month, then $0.50 per 1,000, but it needs a
  billing-enabled Google Cloud project. The Transparency Report's site
  status page has no documented API, so a job must not call it.
- **Cloudflare URL Scanner** (free on our account): scans a URL in a
  real browser and returns `malicious`, phishing and category verdicts;
  on the free plan about 5,000 public scans a month, one every 10
  seconds.

## Options

| | Money a month | What it sees | New vendor | Notes |
| --- | --- | --- | --- | --- |
| **A. Search Console + Bing Webmaster Tools, read by our own job** | $0 | Index, queries, crawl errors, rich results, sitemaps for the two engines that matter | Google (Search Console, already verified by Jim), Microsoft (Bing) | Security issues and manual actions arrive by email only |
| **B. Reputation: Cloudflare URL Scanner + Web Risk + our own phishing-pattern check** | $0 within free limits; Web Risk needs a billing account | Whether any host is flagged, daily | Google Cloud (Web Risk) | Covers the gap in A's API |
| C. A paid SEO suite (Ahrefs, Semrush, Moz) | $100 to $500 | Rank tracking, backlinks, site audits | Yes | Rank tracking scrapes result pages, against Google's terms; too costly now |
| D. A self-hosted crawler (Black Sparrow, Unlighthouse) | $0 plus hosting | Our pages as a crawler sees them | No | Overlaps with Lighthouse CI and `chores site-check`; doesn't say what the engines think |
| E. An agent checks the consoles on a schedule | Claude credits each run | Anything a person sees | No | Against operate decision 0003: deterministic work isn't an agent's |
| F. Do nothing beyond decision 0028 | $0 | Nothing after deploy | No | How a six-day-old flag went unnoticed |

## Decision

Use **A and B**, read by one deterministic job, `chores search`, on the
job engine, with an agent audit only for what needs judgment:

1. **Every domain we own is a verified Domain property in Search Console
   and a site in Bing Webmaster Tools**, with the verification records in
   IaC (WEB-501). Jim is the only owner; the job reads as a service
   account added as a Restricted user and with a Bing API key, both
   through secret management (WEB-502).
2. **A daily job** (`standards/jobs/search-reputation.toml`, `standards/jobs/search-index.toml`)
   asks Cloudflare URL Scanner, and Web Risk once approved, about every
   host, runs our own phishing-pattern probe, and compares each sitemap
   with the engines' index (WEB-503, WEB-505, WEB-508). A flag is an
   incident (WEB-504).
3. **On deploy** a public site submits its sitemap and sends IndexNow its
   changed URLs (WEB-507).
4. **A weekly job** (`standards/jobs/search-performance.toml`) records search
   performance and rich result errors, shown on pane (WEB-509, WEB-510).
5. **A monthly `search-health` audit** per public product covers what a
   job can't judge (WEB-513).
6. **Private Zero Trust tools stay on `jimhillr.com` for now** (Jim,
   2026-12-20: "Someday we might move internal tools to some consistent
   subdomain but I'm not ready to do that yet"). Because a flag on one
   reaches the products, each private host meets WEB-505 and is in the
   daily check (WEB-506).

Rejected: C (cost, and its rank tracking breaks Google's terms), D (a
third crawler beside Lighthouse CI and the site check adds little; the
self-hosted seat is our own probe), E (operate decision 0003), F.

### Seats (REL-101)

The engines themselves have no substitute: Google's index is only in
Google's console. So the register row is about **reputation**, where
seats can stand in for each other:

| Seat | Vendor | State |
| --- | --- | --- |
| SaaS A | Cloudflare URL Scanner | `designed` (on with phase 2) |
| SaaS B | Google Web Risk Lookup API | `named`: needs a Google Cloud billing account, Jim's approval |
| Self-hosted | Our own probe in `chores search` (WEB-505 patterns against live hosts) | `designed` |

Search presence itself is an exception in the register: Search Console
and Bing Webmaster Tools are each the only view of their own engine.

## Consequences

- Jim gets security issue and manual action emails from both engines from
  the day each domain is verified.
- A human task, with a runbook, adds the job's service account to each
  Search Console property, since the API cannot manage users; a second
  one creates the Bing API key. Both are one-time per domain.
- `standards/web.toml` (WEB-401, still to be built) gains each domain and
  host so the job knows what to check.
- Private tools and products still share `jimhillr.com`'s reputation.
  Moving the tools to a domain or subdomain of their own was considered
  and deferred by Jim on 2026-12-20; the daily check and security rule
  11 are what protect the products until then.

## Cost at scale

Today: 2 domains, about 20 hosts, 6 public sites of up to about 100
pages each.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (2 domains, ~20 hosts, ~6 public sites) | $0 | Cloudflare URL Scanner: ~600 scans a month of ~5,000; URL Inspection ~100 a day per property of 2,000 | This standard, then about 6 threads for the phases; the monthly audit is about 6 short runs |
| 5x (~10 domains, ~100 hosts, ~30 sites) | About $5 a month in domains; APIs $0 | URL Scanner ~3,000 a month of ~5,000 | Each new domain is one IaC PR and one human task; audits ~30 runs a month, so rotate them quarterly |
| 100x (~200 domains, ~2,000 hosts, ~600 sites) | About $100 to $200 a month in domains; Web Risk ~60,000 lookups a month, still free; URL Scanner would need a paid plan or scans every few days | URL Scanner's free plan (60,000 a month needed); URL Inspection per property is fine | Human tasks per domain become the bottleneck; consider Search Console's domain-level users and fewer, larger domains |
