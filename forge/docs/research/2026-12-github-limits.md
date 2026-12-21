# GitHub's documented limits

Jim, 2026-12-20 23:16 UTC: "The API does have a rate limit as well, so we
just need to watch that as well. I did not think the git protocol has a
rate limit so maybe we need to have fable do a deep dive into githubs
rules and design our system based on its actual policies and not trial
and error."

This is what GitHub writes down, with where it says it. The audit of our
own callers against it is in
[2026-12-github-callers](2026-12-github-callers.md), and the design that
follows is [forge decision 0019](../decisions/0019-github-inside-its-documented-limits.md).

## How this was read

Cloud sessions can't reach `docs.github.com` or `github.blog`. Every
quote below was read from GitHub's own public source for those pages:

- [`github/docs`](https://github.com/github/docs) at commit `92b5c4d`
  (2026-12-18), the Markdown that docs.github.com is built from.
- [`github/rest-api-description`](https://github.com/github/rest-api-description)
  at commit `d8b8584` (2026-12-18), GitHub's OpenAPI description of each
  endpoint.

Each row links the public page. **Documented** means GitHub's text says
it. **Inferred** means it is our reading, and says why. **Not read**
means a search result pointed at it but the page itself could not be
opened from a session.

Our account: `jimhillr/monorepo` is one repository on a personal Free
account, so none of the Enterprise Cloud numbers apply, and the
installation limit does not scale (it scales only past 20 repositories or
20 organization users).

## Short answer to Jim's two points

1. **The API has more than one limit.** The hourly number (5,000 for
   each App installation) is the easy one. The ones that bite first are
   the "secondary" limits: content created per minute and per hour,
   points per minute, and concurrent requests. GitHub says they can
   change without notice and that there is no way to read how much is
   left.
2. **Git does have limits, but they are written as recommendations for a
   repository, not as an hourly count for a token.** GitHub's repository
   limits page gives 6 pushes a minute and 15 read operations a second
   for each repository. No page describes the answer we got on
   2026-12-19 and 12-20 (an HTML "Rate limit" page with `Retry-After:
   300` and no request id), so that one stays inferred: a front-door
   limit, most likely by IP address.

## REST API: primary limits

Source: [Rate limits for the REST API](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api).

| Who | Limit | Kind |
| --- | --- | --- |
| No token | "60 requests per hour", "associated with the originating IP address" | Documented |
| A user's token | "5,000 requests per hour", shared by every token and app acting for that user | Documented |
| App installation token | "the installation's minimum rate limit of 5,000 requests per hour"; more only past 20 repositories or 20 organization users, never above 12,500 | Documented |
| `GITHUB_TOKEN` in Actions | "1,000 requests per hour per repository" | Documented |
| Search | "30 requests per minute" signed in, code search "10 requests per minute" ([search](https://docs.github.com/en/rest/search/search)) | Documented |
| Git LFS | "300 requests per minute for unauthenticated requests and 3,000 requests per minute for authenticated requests" | Documented |
| GraphQL | 5,000 points an hour for each installation, 1,000 for `GITHUB_TOKEN` ([GraphQL limits](https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api)) | Documented |
| Calls signed with the App's own JWT (finding the installation, making a token) | Nothing written | Not documented |

Every answer carries `x-ratelimit-limit`, `-remaining`, `-used`, `-reset`
and `-resource`. GitHub says to trust those headers over `GET
/rate_limit`: "The `x-ratelimit-*` headers are the authoritative source
for your current rate limit status". It also says to pace by them
without leaning on the exact count: "avoid logic that depends on an exact
remaining count".

A conditional request that gets `304 Not Modified` is free: "Making a
conditional request does not count against your primary rate limit if a
`304` response is returned and the request was made while correctly
authorized with an `Authorization` header"
([best practices](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api#use-conditional-requests)).

## REST API: secondary limits

Same page, "About secondary rate limits". All documented.

| Limit | GitHub's words |
| --- | --- |
| Concurrency | "No more than 100 concurrent requests are allowed. This limit is shared across the REST API and GraphQL API." |
| Points a minute | "No more than 900 points per minute are allowed for REST API endpoints, and no more than 2,000 points per minute are allowed for the GraphQL API endpoint." A read is 1 point, a write is 5. "Some REST API endpoints have a different point cost that is not shared publicly." |
| CPU time | "No more than 90 seconds of CPU time per 60 seconds of real time is allowed." |
| Content creation | "In general, no more than 80 content-generating requests per minute and no more than 500 content-generating requests per hour are allowed. Some endpoints have lower content creation limits." It counts the website as well as the API. |
| Token requests | "No more than 2,000 OAuth access token requests per hour" |
| Anything else | "These secondary rate limits are subject to change without notice. You may also encounter a secondary rate limit for undisclosed reasons." |

"There is not a way to check the status of your secondary rate limit."

Inferred, because the page doesn't say: which calls count as
"content-generating" (we count every `POST`, `PATCH`, `PUT` and `DELETE`
that makes or changes something people see, and the blobs, trees and
commits of the Git Data API), and whose total it is (we assume each App
and each user has its own).

## What a limit answer looks like, and what GitHub asks us to do

Source: same page, "Exceeding the rate limit", and
[Troubleshooting the REST API](https://docs.github.com/en/rest/using-the-rest-api/troubleshooting-the-rest-api#rate-limit-errors). All documented.

- Primary: "a `403` or `429` response, and the `x-ratelimit-remaining`
  header will be `0`. You should not retry your request until after the
  time specified by the `x-ratelimit-reset` header."
- Secondary: "a `403` or `429` response and an error message that
  indicates that you exceeded a secondary rate limit." `x-ratelimit-remaining`
  is usually **not** 0 on these.
- The waiting rule, in order: if `retry-after` is present, wait that many
  seconds; if `x-ratelimit-remaining` is 0, wait until `x-ratelimit-reset`;
  "Otherwise, wait for at least one minute before retrying. If your
  request continues to fail due to a secondary rate limit, wait for an
  exponentially increasing amount of time between retries, and throw an
  error after a specific number of retries."
- "Continuing to make requests while you are rate limited may result in
  the banning of your integration."

## How GitHub asks integrations to behave

Source: [Best practices for using the REST API](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api)
and [Best practices for creating a GitHub App](https://docs.github.com/en/apps/creating-github-apps/about-creating-github-apps/best-practices-for-creating-a-github-app). All documented.

| Rule | GitHub's words |
| --- | --- |
| Webhooks, not polling | "You should subscribe to webhook events instead of polling the API for data." If you must poll: a fixed schedule, conditional requests, and stable, narrow requests so more of them answer 304. |
| One at a time | "you should make requests serially instead of concurrently. To achieve this, you can implement a queue system for requests." |
| Space out writes | "If you are making a large number of `POST`, `PATCH`, `PUT`, or `DELETE` requests, wait at least one second between each request." |
| Keep tokens | "User access tokens and installation access tokens are meant to be used until they expire. You should cache tokens that you create." An installation token "will expire after 1 hour"; the App's JWT may live "no more than 10 minutes". |
| Don't repeat failing calls | "You should not ignore repeated `4xx` and `5xx` error codes." "Intentionally ignoring repeated validation errors may result in the suspension of your app for abuse." A resource that keeps answering 404 should be asked for far less often. |
| Fewer calls | "consider using consolidated GraphQL queries instead of REST API requests" |

## Git: pushes, fetches and clones

Source: [Repository limits](https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits).
Documented, but worded as recommendations "to avoid throttling and
performance issues", not as a promise of when a refusal comes.

| Limit | GitHub's words |
| --- | --- |
| Push rate | "The recommended maximum limit is 6 pushes per minute per repository." |
| Reads | "The recommended maximum limit is 15 operations per second per repository. Large amounts of read operations can result in throttled performance for a repository." |
| Push size | "This limit is enforced at 2GB." One object: recommended 1 MB, "enforced at 100 MB". |
| Merges | "Pull request merge rate: 1 merged pull request per minute", because "Each merge triggers mergeability checks for all open pull requests". |
| Open pull requests on one branch | 1,000 |
| Branches | 5,000 |

Also:

- **Clones with no token over HTTPS are limited** since 2025-05-08
  (changelog "Updated rate limits for unauthenticated requests", along
  with anonymous API calls and `raw.githubusercontent.com`). Not read: a
  search result quoted it, the page is blocked from sessions. No numbers
  were quoted.
- "GitHub does not throttle bandwidth per user"
  ([connectivity](https://docs.github.com/en/get-started/using-github/troubleshooting-connectivity-problems)). Documented.
- **Not documented anywhere we could read:** a count of authenticated
  git-over-HTTPS requests for each token or IP address, and the HTML
  "Rate limit" page with `Retry-After: 300` that we were sent. Inferred:
  it comes from GitHub's front door before the token is read (no
  `x-github-request-id`, no `x-ratelimit-*`), keyed on something we
  share with other Cloudflare customers, most likely the outgoing IP
  address. One other project reports the same page, wait and missing
  request id on git requests through a proxy (found by search; their
  write-up, not GitHub's). The `server: cloudflare` and `cf-ray` headers
  we recorded with it don't show who answered, since they may be added
  on our side of the request (not checked).
- Inferred: a ref moved through the REST API counts as a push for the
  6-a-minute recommendation, since it does the same work on GitHub's
  side.

## The Git Data API (how the relay pushes now)

Source: GitHub's OpenAPI description. Documented.

- A recursive tree read holds at most "100,000 entries with a maximum
  size of 7 MB".
- "there is a limit of 1000 statuses per `sha` and `context` within a
  repository."
- Endpoints that notify people (a pull request, a comment, a review) say:
  "Creating content too quickly using this endpoint may result in
  secondary rate limiting."
- A list of check runs for a ref covers "the 1000 most recent check
  suites"; a workflow run search returns "up to 1,000 results".

## Webhooks (how the gate hears about approvals and checks)

Source: [Handling failed webhook deliveries](https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries),
[Best practices for using webhooks](https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks),
[Troubleshooting webhooks](https://docs.github.com/en/webhooks/testing-and-troubleshooting-webhooks/troubleshooting-webhooks). All documented.

- "Your server should respond with a 2XX response within 10 seconds of
  receiving a webhook delivery. If your server takes longer than that to
  respond, then GitHub terminates the connection and considers the
  delivery a failure."
- "GitHub does not automatically redeliver failed deliveries." A script
  on a schedule should list deliveries and redeliver the failed ones
  (`GET /app/hook/deliveries`, signed with the App's JWT).
- "If your account experiences a surge in webhook deliveries, GitHub may
  temporarily throttle the rate of deliveries to your account."
- A redelivery keeps the same `X-GitHub-Delivery` id.

## GitHub Actions: when an event does not start a run

Source: [Events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)
and [Actions limits](https://docs.github.com/en/actions/reference/limits). All documented.

| Rule | GitHub's words |
| --- | --- |
| Conflicts | "Workflows will not run on `pull_request` activity if the pull request has a merge conflict." Nothing is shown on the pull request. |
| Schedules | "The `schedule` event can be delayed during periods of high loads... High load times include the start of every hour. If the load is sufficiently high enough, some queued jobs may be dropped." |
| `GITHUB_TOKEN` | Events it causes "do not create workflow runs at all", except `workflow_dispatch` and `repository_dispatch`; a pull request it opens or updates gets runs "that require approval". |
| Many refs at once | "Events will not be created if more than 5,000 branches are pushed at once. Events will not be created for tags when more than three tags are pushed at once." |
| Chains | `workflow_run` stops after three levels. |
| Event rate | "1500 events / 10 seconds / repository"; "500 workflow runs / 10 seconds" queued, and past that runs "will be blocked and will not be queued". |
| Free plan | 20 jobs at once; a job runs 6 hours at most; a run can be re-run 50 times. |
| Caches | 200 uploads, 1,500 downloads and 400 deletes a minute for each repository. |

## Terms

Source: [Terms of Service, H. API Terms](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service#h-api-terms)
and [Acceptable Use Policies, 9](https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies#9-excessive-service-use). All documented.

- "Abuse or excessively frequent requests to GitHub via the API may
  result in the temporary or permanent suspension of your Account's
  access to the API. GitHub, in our sole discretion, will determine abuse
  or excessive usage of the API. We will make a reasonable attempt to
  warn you via email prior to suspension."
- "You may not share API tokens to exceed GitHub's rate limitations."
- "If we determine your Service usage to be significantly excessive in
  relation to other users of similar features, we reserve the right to
  suspend your Account, throttle your file hosting, or otherwise limit
  your activity".

This matters to us more than to most: `jimhillr-agt` was suspended by
GitHub's automated systems on 2026-11-28
([incident](../../../operate/docs/incidents/2026-11-28-github-suspension.md)).

## What we still can't know from the docs

1. What the front door counts, and for whom, on git over HTTPS.
2. Whether App-JWT calls have their own hourly limit.
3. Which calls are "content-generating", and whose total it is.
4. The point cost of endpoints GitHub doesn't publish.

The design treats each as unknown: it avoids the first, makes the second
rare, and keeps well under the published number for the third and fourth.
