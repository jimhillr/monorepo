# 0005. Safe to deliver: evidence before traffic, one version per page, and signals per version

- Status: Accepted (Jim approved PR [#2203](https://github.com/jimhillr/monorepo/pull/2203), 2026-12-25 02:03 UTC)
- Date: 2026-12-24
- Deciders: Jim
- Asked by: Jim, 2026-12-24 21:54 UTC, on the rollout trial's result:
  "The version split is a concern..I think vercel injects a cookie or
  something in the first request so that all subsuequent requests know
  where to go. Not exactly sure how it works but maybe research prior
  art from vercel and other platforms like that. Also, it's really cool
  that we can do traffic splitting. Most of our sites receive very
  little traffic, so how do we know when it's okay to cut over then new
  version? Time isn't necessarily a good data point nor traffic volume
  as it might take days. Can we simulate traffic with our evals? What
  telemetry are we tracking to ensure no errors are introduced."
- Amends: [decision 0004](0004-deploy-deliver-distribute.md) items 6, 8,
  9, 11 and 12. Where they differ, this record wins. Nothing in either
  record is built yet.
- Builds on: [decision 0002](0002-status-endpoints.md) (status
  endpoints), [operate decision 0002](../../../operate/docs/decisions/0002-observability.md)
  (the watchdog, Cloudflare for signals),
  [standards/docs/evals.md](../../../standards/docs/evals.md) (the `cd`
  stage), [performance rules](../../../performance/docs/rules.md)
  (PERF-201: nothing Cloudflare runs is load-tested)
- To-dos: epic "Deploy, deliver, distribute" in [deploy/issues](../../issues/),
  and one each in [telemetry](../../../telemetry/issues/),
  [bear_down](../../../bear_down/issues/),
  [cookbook](../../../cookbook/issues/) and
  [sparkhill](../../../sparkhill/issues/)

## Context

The rollout trial ([research note](../research/2026-12-worker-versions-trial.md))
split a throwaway Worker with static assets 50/50. Without a key per
visitor, 31 of 50 page loads broke: the page came from one version and
its hashed files were asked of the other. With a key, none broke. A new
version reached about 10% of requests within a second, and shifting back
took under a second.

Jim's message holds four questions. The short answers:

| Question | Answer |
| --- | --- |
| How do Vercel and others keep a visitor on one version? | They tag requests with the **version** that served the page, or give the browser a random **bucket**. Neither needs to know who the visitor is. Details below. |
| How do we know a version is safe when traffic is small? | Not by minutes and not by visitors. By evidence: our own checks visit the new version on the real host, on real data, while it serves 0%. |
| Can evals be the simulated traffic? | Yes. The `cd` evals already run after every deploy and are already marked as ours. They need to be aimed at the candidate before delivery, and one new kind of check is needed. |
| What telemetry catches a new error today? | Very little. Items 12 to 16 close the gaps. |

### Prior art (read 2026-12-24)

| Platform | How one visitor stays on one version | What it stores in the browser |
| --- | --- | --- |
| Vercel [Skew Protection](https://vercel.com/docs/skew-protection) | Requests the framework makes (hashed files, client navigations, data fetches) carry the ID of the deployment that served the page: `?dpl=<id>` or an `x-deployment-id` header for Next.js and Astro, a `__vdpl` cookie for SvelteKit, Nuxt, Qwik and React Router. Vercel keeps old deployments reachable to answer tagged requests. A full page load is not pinned and gets the newest deployment; when the client sees a mismatch it reloads the page | Nothing (query or header), or a cookie holding the **deployment's** ID, the same for everyone on that deployment |
| Vercel [Rolling Releases](https://vercel.com/docs/rolling-releases) | A share of visitors gets the new deployment in stages; Vercel recommends Skew Protection with it so each visitor's later requests match. Stages are advanced by a person or on a timer, with the two deployments' metrics side by side. The docs found do not say how a visitor is bucketed | Not stated |
| Netlify [split testing](https://docs.netlify.com/manage/monitoring/split-testing/) | The CDN sets an `nf_ab` cookie holding a random number from 0 to 1; ranges of it map to branches. A request with no cookie is rolled again | A random number |
| Cloudflare Workers [version affinity](https://developers.cloudflare.com/workers/versions-and-deployments/gradual-deployments/version-affinity/) | The caller sends a key in `Cloudflare-Workers-Version-Key`; Cloudflare hashes it against the percentages. A key already on the new version stays there as the share grows. A rule on the zone can take the key from the URL, a header or a cookie. We can't name which version a key gets. `Cloudflare-Workers-Version-Overrides` can name one, but Cloudflare says it is for testing, not for routing customers | Whatever we choose as the key |
| Flagger ([webhooks](https://docs.flagger.app/usage/webhooks)), on Kubernetes | Not about affinity; listed for the low-traffic answer. Its canary analysis fails with "no values found" when a target gets no traffic, so it ships a load tester that sends requests during the analysis, and a pre-rollout webhook that runs tests before any real traffic reaches the canary | Nothing |

`developers.cloudflare.com` is blocked from agent sessions, so the
Cloudflare row comes from search results of its pages.

Two things follow. First, the industry's answer to version skew is to
tag the **version**, never the person. Second, skew is not only a canary
problem. With `switch`, a tab that loaded its page a second before the
switch asks the new version for the old version's hashed files. Blue Eel
splits its code into parts that load later, so it can hit this on every
deploy today.

### What we track today (read from `main` at `539bb913`)

| Signal | State |
| --- | --- |
| Checks after each deploy (`cd` evals: `http` and Playwright `@smoke`) | The real net. Bear Down 40 evals, Spark Hill and Blue Eel 58, Cookbook 11, pane 4. They run against the live host after the new version already has 100% |
| `/version.json` check after deploy | Every target |
| Browser errors | The [telemetry](../../../telemetry/README.md) Worker takes `error` events with the `build` that sent them. Only Controlled Chaos sends any. Bear Down, Blue Eel and Cookbook send none. Cookbook loads PostHog |
| Server errors | Workers Logs is on for most Workers, with invocation logs off, and off altogether on Bear Down's live Worker (on purpose: no per-fan logs). Nothing reads error counts per version, and nothing alerts on them |
| Probing from outside | The watchdog of operate decision 0002 is still a [to-do](../../../operate/docs/issues/operate-phase-1-watchdog-worker.md) |

So today a broken page or a broken journey that a smoke check visits is
caught, after delivery. A crash on a real person's device, a server
error on a path no check visits, a slow page and a missing file are all
unseen.

## Decision

Each item is a default, so Jim can answer "yes to all".

### One version per page

1. **Skew is fixed in the build, with no stored identifier.** Every app
   (a target with static assets) uploads the previous delivered
   version's hashed files beside its own. A hashed file name never
   changes meaning, so whichever version answers, the file a page asks
   for is there. This holds during a split and at the moment of a
   switch, in both directions.
2. **An app notices it is stale and reloads.** When a part fails to
   load, or an API answers that the page is too old for it, the app
   reads `/version.json`, and if the build differs it reloads once. This
   is what Vercel's client does. It is the backstop for a tab left open
   across two or more deploys.

   **As built, 2027-01-01:** the app asks for the part again first, for up to
   15 seconds, because a new page can also reach a server still on the old
   version. It reads `/build-files.txt`, the list item 1's step writes,
   instead of `/version.json`: a part the list doesn't name belongs to an
   older page. That needs no version in the page, and a deploy that changes
   no app file reloads nobody.
3. **Requests to our own APIs need no pinning.** Versions N and N-1 both
   work with everything either wrote (the zero-downtime rule), and that
   includes what an older page sends.
4. **Apps stay on `switch`.** Item 1 makes a split safe for apps, but at
   our traffic a percentage step adds no evidence (items 6 to 10), so
   0004 item 8's default for apps does not change. What changes is the
   reason: not "until affinity is settled" but "a canary adds nothing
   here".
5. **A bucket cookie is the reserve, and it is off.** If an app ever
   needs a canary with strict one-version-per-visit, the key is a
   cookie holding a bucket number from 0 to 99, set by the app's own
   Worker, session-only, sent as `Cloudflare-Workers-Version-Key`
   through a zone rule. About 1% of visitors share each value, so it
   can't single anyone out, and it is never logged or joined to
   anything. It still stores a value on a device, so it needs the risk
   reviewer's yes per product, a line in the product's
   `docs/privacy.toml`, and it is never used on Blue Eel without a
   review of its own. No to-do builds it until a product asks.

   Options for the key, with cost (all $0 a month):

   | Option | Stored on the device | Verdict |
   | --- | --- | --- |
   | Previous version's files in every build, plus reload (items 1 and 2) | Nothing | **Chosen for every app** |
   | Tag each request with the version, as Vercel does | Nothing | Not open to us: Cloudflare routes customers by a hashed key, not by a named version |
   | Bucket cookie, 0 to 99 | A number shared with about 1% of visitors | Reserve, off, risk review per product |
   | A random ID per visitor in a cookie | A unique ID | Rejected: it is a tracking identifier in all but purpose |
   | A hash of IP address and browser | Nothing | Rejected: it processes an IP address, and phones change address mid-visit |

### Evidence, not minutes or visitors

6. **A version is delivered when its evidence is complete.** Neither a
   clock nor a count of visitors opens the gate. The candidate sits in
   the deployment at 0% on the real host with production's data and
   secrets, our checks reach it by version override, and the delivery
   record lists each kind of evidence and its result:

   | Evidence | What it shows | Exists today |
   | --- | --- | --- |
   | `smoke` | The target's `cd` evals pass against the candidate | The evals exist; aiming them at a 0% version is new |
   | `status` | `/readyz`, `/startupz` and `/healthz` are green on the candidate | Partly (decision 0002's phases) |
   | `journeys` | The product's signed-in journeys pass as its test personas, writes included, on production data | Blue Eel has personas against the real Worker; the others don't |
   | `upgrade` | A page loaded from `p1` keeps working when its next requests go to the candidate, and the reverse, which is what a shift back does | New. It is the trial's 31-of-50 break written as a check |
   | `compare` | For an API Worker: the same read-only requests to `p1` and to the candidate give the same status and shape, unless the change says what differs | New |

   A target's policy names the evidence it needs. `smoke`, `status` and
   `upgrade` are required for every app; `journeys` for every product
   with sign-in; `compare` for product API Workers.
7. **Evidence is only as good as what it visits, so coverage is part of
   it.** The record counts the `must` requirements with a `cd` eval
   that ran against the candidate and names the ones without. A gap
   does not block delivery; it is filed as an eval to-do the way eval
   triage files them today. A policy never claims a signal it doesn't
   have (0004 item 9 stands).
8. **Synthetic visitors are a few requests, never load.** One evidence
   run is the target's smoke and journey checks, some dozens of
   requests, marked as ours (`jimhillr-evals` user agent or
   `x-jimhillr-synthetic: 1`). Telemetry already drops them, and they
   never count as real requests in item 10 or item 11. PERF-201 stands:
   load evals run only against a local Worker.
9. **Delivering code and turning behavior on are judged apart.** A
   user-visible change ships behind a release flag that is off (0004
   item 13), so evidence at delivery shows the new code is inert. When a
   change adds a release flag, `journeys` runs twice: flag off, and flag
   on for a test persona. The flag's own stages are where real people
   meet the behavior.
10. **A canary step waits for requests, never for minutes.** `canary`
    stays for product API Workers. A step passes when both versions have
    answered `step_requests` real requests and the candidate's error
    rate is not worse. If a step has not reached its count in
    `step_max_minutes`, the controller does not guess from a small
    sample: with all evidence green it finishes as a `switch` and the
    record says "too little traffic for a canary". `bake_minutes` and
    `min_requests` in 0004 item 6 are replaced:

    ```toml
    # bear_down/live/docs/delivery.toml
    strategy = "canary"            # canary | switch | hold
    evidence = ["smoke", "status", "compare"]
    steps = [10, 50, 100]          # percent of requests on the candidate
    step_requests = 200            # real requests each version answers per step
    step_max_minutes = 30          # then finish as a switch, and say so
    watch_requests = 500           # item 11
    ```

    ```toml
    # sparkhill/blue_eel_manage_worker/docs/delivery.toml
    strategy = "switch"
    evidence = ["smoke", "status", "journeys", "upgrade"]
    watch_requests = 500
    ```
11. **After delivery, real traffic keeps the way back armed.** The
    previous version stays in the deployment at 0%. Until the new
    version has answered `watch_requests` real requests, the controller
    reads its signals (items 12 to 14) and shifts back, pins and pages
    Jim when they are worse than the previous version's were. Time
    decides nothing here: a quiet site is simply watched for longer. A
    new landing during a watch is not held; it deploys, and the record
    says how many requests the watch saw. Auto shift-back still never
    crosses a rollback barrier.

```mermaid
flowchart LR
    accTitle: A version is delivered on evidence and watched by real traffic
    accDescr: A version is deployed at 0 percent. Evidence is gathered against it by override on the real host, namely smoke, status, journeys, upgrade and compare checks. If any fails, the version is dropped and customers never saw it. If all pass, a target with little traffic switches to 100 percent, and a product API Worker steps up as a canary where each step waits for real requests and finishes as a switch if they don't arrive. After delivery the previous version stays at 0 percent while real traffic is watched. Worse signals shift traffic back, pin the target and page Jim. Once enough real requests are answered, the watch ends.
    dep[Deployed at 0%] --> ev{Evidence by override: smoke, status, journeys, upgrade, compare}
    ev -- any fails --> drop[Dropped, customers never saw it]
    ev -- all pass --> pol{Policy}
    pol -- switch --> full[100%]
    pol -- canary --> step[Steps wait for real requests]
    step -- too few requests --> full
    step -- error rate worse --> back[Shift back, pin, page Jim]
    step --> full
    full --> watch{Watch real traffic, previous version at 0%}
    watch -- signals worse --> back
    watch -- enough requests answered --> done[Watch ends]
```

### Signals per version, with nobody in them

12. **Every app reports its own crashes.** Uncaught errors, panics and
    files that fail to load are sent as telemetry `error` events with
    the `build`, as Controlled Chaos does today. An event holds a page
    path, a scrubbed message and the build: no ID, no cookie, and the
    IP address is never stored. Bear Down and Cookbook get this first.
13. **Blue Eel's crash reports wait for a privacy look.** Children use
    it and it promises to be analytics-free. A crash report is not
    analytics, but that promise is Jim's and the risk reviewer's to
    read. Until they do, Blue Eel relies on items 14 and 15, which run
    on the server. **Settled 2026-12-30** by
    [sparkhill 0010](../../../sparkhill/docs/decisions/0010-count-use-without-tracking.md):
    from a signed-in adult's page only, never in a learner's session, and
    never what the error said.
14. **Every Worker counts its answers per version.** One shared piece
    of code writes a count to Analytics Engine for each response: the
    target, the version ID, the route's name (never the path or its
    values) and the status class. Missing static files count too, since
    Cloudflare names file 404s as the thing to watch in a split. No
    request content, no IP address. This gives the error rate that
    items 10 and 11 read, and it works with invocation logs off.
15. **Bear Down's live Worker gets the counter, and keeps its promise.**
    Its Workers Logs are off so that no fan's request is kept. The
    counter of item 14 keeps nothing per fan, so it gives the live
    Worker an error signal without changing that.
16. **The watchdog is still needed and still its own to-do.** It is what
    notices trouble between deliveries. The delivery controller reads
    the same counts; it does not replace the watchdog.

    After items 12 to 16:

    | A new version that | Caught today | Caught then |
    | --- | --- | --- |
    | Fails to load, or breaks a journey a check visits | After delivery | Before delivery, at 0% |
    | Breaks an open tab at the switch | No | Prevented (item 1), and checked (`upgrade`) |
    | Crashes on a real device | No | Yes, by build, where the product sends crash reports |
    | Answers errors on a path no check visits | No | Yes, per version, once a real request hits it |
    | Is slower | No | No. Out of scope here; the performance budgets own it |

### Landings close together

Jim asked on 2026-12-24 22:02 UTC whether deploys queue up, and what
happens when several land one after another. Today one deploy job runs per project
at a time, an older run steps aside for a newer commit for at most 30
minutes, and nothing goes backwards
([retro](../retros/2026-12-23-deploys-that-never-had-a-turn.md)). With
deploy and deliver apart, a newer version can arrive while the last one
is still being checked, so the rule has to say more.

17. **One candidate per target; the newest wins. No queue and no
    batch.** A newer commit on `main` contains every older one, so only
    the newest ever needs delivering.
    - **Candidate at 0% whose checks have not started, or held for
      Jim**: the newer version **replaces** it. It served nobody, so
      nothing is lost, and the record says which landings the newer one
      carries.
    - **Candidate at 0% whose checks are running**: the checks finish
      and, if they pass, it is delivered. The newer version **waits** as
      the one next candidate. Restarting the checks on every landing
      would repeat the fault of 2026-12-23 in a new place: with steady
      landings every candidate would be replaced before it finished and
      nothing would ever be delivered. A started run is never thrown
      away, so each run of checks ends in a delivery or a failure.
    - **Delivery part way** (a canary step is taking real requests): the
      newer version **waits** as the one next candidate, and a still
      newer landing replaces the waiting one. A deployment holds two
      versions, and stopping a canary half way would throw away the
      real requests it has seen. When the delivery ends, the next
      candidate starts.
    - **Delivered and being watched** (item 11): the newer version does
      not wait.
    - **Shifted back and pinned**: nothing delivers on its own until the
      pin is cleared, as decision 0001 says. A newer landing is still
      deployed at 0% and checked, so a fix is ready the moment Jim
      clears the pin.
18. **The way back is the version that had 100% just before**, kept in
    the deployment at 0%. The record also names the last version that
    finished its watch, the **last known good**, because with landings
    close together the version just before may have been watched for
    only a few requests. A shift back goes to the version just before;
    if that one's signals were also worse, it goes to the last known
    good. Both are one deployment change, from the last 100 versions.
    Neither ever crosses a rollback barrier.
19. **The controller closes the skip gap; until then the gap stays
    open.** Today a run decides from its own push range whether a
    project deploys, and can step aside for a commit whose run then
    leaves the project out
    ([issue](../../issues/deploy-skip-gap-on-batched-pushes.md)). The
    per-target controller of 0004 item 12 does not trust any run. It
    compares what is live with the newest commit on `main` that affects
    the target and acts on the difference, on every landing and again
    on its alarm, so a landing with no run of its own is still
    delivered. That arrives with the controller. Before it, Push Main
    still runs `deploy` then `deliver`, the 30-minute window remains,
    and the issue stays open with its own fix.
20. **Jim sees what is waiting.** Pane's page for a target (0004 item
    19) shows the candidate, the landings it carries, any next
    candidate, the version just before and the last known good.

## Downsides

- Evidence is our own guess at what people do. A bug that needs an odd
  device, old saved state or one unusual row passes it. Items 11 to 14
  are the net, and on a quiet site that net is slow.
- Every app build has to fetch the previous version's files, which is a
  new step that can fail, and uploads grow by one version's files.
- `journeys` writes test personas' rows into production databases.
  Personas exist for Blue Eel only; each other product needs them
  first.
- A counter write on every response is a new cost that grows with
  traffic, and one more thing that must never hold personal data.
- Running the checks before delivery and the watch after it makes each
  delivery longer than today's single step.

## Cost at scale

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (28 Workers, 7 Pages sites) | $0. Evidence runs are dozens of requests per delivery. Counters are one Analytics Engine data point per response, far inside the allowance at today's traffic | Analytics Engine data points a day (100,000 on the free allowance, per `telemetry/wrangler.toml`; the Workers Paid figure is not re-checked here) | About 10 PRs: 4 in deploy, 1 in telemetry, 1 each for Bear Down (2), Cookbook and Blue Eel, plus personas per product |
| 5x the projects | $0 | Same | 1 small PR per new app for its crash reports; none for the counter, which is shared code |
| 100x the traffic | $0 to a few dollars: one data point per response has to become one per route per minute, summed in the Worker, before then | Analytics Engine writes | 1 PR to sum before writing |

## Phases

Each is a to-do; none needs a new vendor.

1. Apps carry the previous version's files and reload when stale
   (items 1 and 2). Worth doing before any other part: it fixes a break
   that exists today.
2. Evals can be aimed at a candidate, and the `upgrade` check (items 6
   and 8).
3. Crash reports from Bear Down and Cookbook; Blue Eel's privacy look
   (items 12 and 13).
4. Answer counts per version, Bear Down live first (items 14 and 15).
5. The evidence gate and the watch in the delivery policy and the
   controller (items 6, 7, 10 and 11), inside 0004's phases 3 and 4.
