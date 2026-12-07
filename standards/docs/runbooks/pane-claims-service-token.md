# Make the pane claims service token

- **Kind:** one-time, then rotated yearly ([secret rotation](../secret-rotation.md))
- **Status:** open (issues/human/pane-claims-service-token.md)
- **Time:** about 10 minutes
- **Cost:** $0 (Zero Trust free plan; service tokens don't count as seats)

## What it's for

Agent sessions use pane's claims API ([pane decision 0002](../../../pane/docs/decisions/0002-claims-api.md))
to say which project they are working, so parallel agents don't collide.
pane sits behind Cloudflare Access, so agents need an Access service
token. pane's Worker lets that token use `/api/claims/` and nothing else.
Without it, `chores claims` answers "no pane service token" and agents
keep picking work by hand.

## Why a person

Cloudflare shows a service token's secret once, when it is made. Making it
in OpenTofu would put the secret in state, which
[secrets/AGENTS.md](../../../secrets/AGENTS.md) forbids, and agents never
hold credential-capable secrets outside a session.

## Before you start

- Signed in to the Cloudflare dashboard as an account Super Administrator.
- Nothing else; the `infra` change that adds the token to pane's Access
  policy ([issue](../../../infra/issues/pane-access-claims-service-token.md))
  comes after and needs only the token's ID.

## Steps

1. Open **Zero Trust > Access controls > Service credentials > Service
   Tokens** and choose **Create Service Token**.
2. Name it `jimhillr-claims-agents`, duration **1 year**, and create it.
3. Copy the **Client ID** and **Client Secret** from the page that shows
   them (the secret is shown only now).
4. Open **Workers & Pages > jimhillr-pane > Settings > Variables and
   Secrets** and add a **Text** variable `ACCESS_ALLOWED_SERVICES` whose
   value is the Client ID. (`keep_vars = true` keeps it across deploys.)
5. Open **Workers & Pages > jimhillr-secrets > Settings > Variables and
   Secrets** and add two **Secret** values: `PANE_CLIENT_ID` (the Client
   ID) and `PANE_CLIENT_SECRET` (the Client Secret). The broker hands them
   to agent sessions once its
   [follow-up](../../../secrets/broker/issues/hand-out-pane-claims-token.md)
   lands.
6. Tell any agent thread "done", with the Client ID only (it is not a
   secret), so the `infra` issue can add the token to pane's Access policy.

## Where secrets go

- `PANE_CLIENT_SECRET`: a Secret on the `jimhillr-secrets` Worker only.
  Never in git, OpenTofu state, a chat or a note.
- The Client ID is an identifier, not a secret: it is the
  `ACCESS_ALLOWED_SERVICES` var on `jimhillr-pane` and a Secret beside the
  secret on the broker, so the pair travels together.

## Verify

After the `infra` policy change applies, an agent session runs
`chores claims list` and gets an answer (an empty list is fine) instead of
`403`. A signed-in `GET /api/health` in pane still answers for you, and the
same service token on `/api/health` answers `403`.

## Undo or rotate

To rotate: make a new token as above, put its ID in
`ACCESS_ALLOWED_SERVICES` beside the old one (comma-separated) and in the
`infra` policy, replace the broker's two secrets, then delete the old token
in **Service Tokens** and remove its ID. To undo: delete the token; agents
fall back to picking work without claims.
