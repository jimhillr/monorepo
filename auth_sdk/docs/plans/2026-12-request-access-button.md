# Plan: a Request access button on every management app

- Date: 2026-12-12
- Builds on: [decision 0002](../decisions/0002-one-admin-appoints-access-levels.md)
  item 5 (the "no access" page and requests), which this changes from
  "recorded on sign-in" to "recorded when they press a button"
- Requirements: [AUTH-004 and AUTH-005](../requirements.md)

## Goal

Jim, 2026-12-12, after signing in to Blue Eel's management app without
access: "in general if you don't have access, it should just generically
say so and have a button to request access. That button should send a
notification to me somewhere requesting access for that user id.
Ideally within the management app."

So every management app (Blue Eel's now, Cookbook's next) gets the same
three things from `auth_sdk_access_ui`, with no app writing its own:

1. A generic "You don't have access to this app" page with a **Request
   access** button and no account ID on it.
2. A request the admin can act on: the existing **Asking for access**
   list on People and access, by email, with Approve and Decline.
3. A notification inside the app: "N people are asking for access" for
   the admin wherever they are in it, and the count on the People and
   access tab.

## Design

```mermaid
sequenceDiagram
    participant P as Person without access
    participant W as App's Worker
    participant D as App's D1 tenant
    participant A as Admin (Jim)
    P->>W: GET /api/me (403, no access)
    P->>W: GET /api/access/request
    W-->>P: not asked yet
    P->>W: POST /api/access/request (Request access)
    W->>D: put_request(sub, verified email, now)
    W-->>P: Request sent on Dec 12
    A->>W: GET /api/me
    W-->>A: appoint, waiting: 1
    Note over A: "1 person is asking for access"
    A->>W: POST /api/access approve
    W->>D: appointment + history, request deleted
```

- **Nothing is stored until they press the button.** Decision 0002 had
  the Worker record a request the moment anyone signed in. Now
  `Access::signed_in` only refreshes an appointee's email, and
  `Access::ask` records a request. So the app keeps no email of people who
  only looked (user trust first), and the request is what Jim asked for:
  a deliberate ask.
- **One new route, `/api/access/request`** (`server::handle_request`),
  for anyone signed in. `GET` answers only the caller's own request
  (`MyRequest { requested_at }`), so the page still says "Request sent"
  after a reload; `POST` asks. Someone with access gets a 409, a store
  outage a 503 that changes nothing.
- **The email comes only from a verified token**, never the request,
  because the admin approves by it. Until
  [the email claim](../../issues/access-ui-verified-email.md) lands, a
  Worker passes `None`; then nothing is recorded and the page says to ask
  the admin directly. That issue is now on the critical path for the
  button to work in Blue Eel.
- **The notification lives in the app.** `server::waiting` (the admin
  only; `None` for anyone else or when the store is down) goes in the
  app's own `/api/me` answer; `ui::WaitingNotice` shows it and
  `wire::people_tab` puts the count on the tab. No new service, vendor or
  stored state: the count is the requests table the page already reads.
- **Abuse.** Any jimhillr account can ask. One request per account
  (asking again refreshes it), requests expire after 30 days, the admin
  sees only an email, and nothing is granted without the admin pressing
  Approve. An email to the admin outside the app would let a stranger
  reach Jim's inbox, so it waits for Jim
  ([issue](../issues/request-access-email-the-admin.md)).

## Phases

1. **This PR:** the library (`auth_sdk_authz` `ask`, `my_request`,
   `waiting`; `auth_sdk_access_ui` route, page, notice), requirements
   AUTH-004 and AUTH-005 and their evals, guides.
2. **Blue Eel:** mounted with the Experts page in
   [sparkhill phase 3c](../../../sparkhill/issues/blue-eel-manage-3c-experts-page.md),
   after the verified email and the admin's sealed grant (phase 3b).
   Until then Blue Eel's page keeps showing the account ID, which Jim
   needs once to seal himself as admin.
3. **Cookbook:** in its move to the shared pattern
   ([issue](../../../cookbook/issues/authz-phase-4-cookbook-grants.md)).
4. **Maybe:** an email to the admin
   ([issue](../issues/request-access-email-the-admin.md)), only if Jim
   wants it.

## Cost at scale

Every app's requests live in its own D1 tenant, already in the design;
this adds one row per person who presses the button and one read per
page load. Two management apps use the pattern now (Blue Eel, then
Cookbook).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 38 (2 management apps) | $0 | D1 free plan, 5 million rows read a day: a few hundred a day here | This PR, about one thread; wiring each app is part of its existing issue |
| 5x | 190 (about 10 management apps) | $0 | Same; the requests table holds tens of rows per app | Nothing more: each app mounts the same components |
| 100x | 3,800 (about 200 management apps) | $0 | Workers free plan, 100,000 requests a day per account, shared with everything else; two calls per "no access" visit is noise next to that | Nothing more |

## Downsides

- The button does nothing useful in an app until its Worker passes a
  verified email; the page says "ask the admin directly" meanwhile.
- A request no longer appears just by signing in, so someone who never
  presses the button is invisible to the admin. That is the point, but
  the admin's guide now says "ask them to press Request access".

## Questions for Jim

- Is the in-app notice enough, or should a request also email you (one
  a day per requester, free through Cloudflare Email Routing)? The
  [issue](../issues/request-access-email-the-admin.md) waits for your
  answer.
