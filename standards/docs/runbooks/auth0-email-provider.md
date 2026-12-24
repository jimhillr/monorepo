# Auth0 email provider: Cloudflare Email Service

- **Kind:** recurring (Infra Mint remakes the token every quarter, no person needed) and on demand
- **Status:** automated (`auth0-email-smtp` in [infra/docs/secrets.toml](../../../infra/docs/secrets.toml))
- **Time:** one Approve tap on the Infra Mint run
- **Cost:** none of its own; the emails count against Workers Paid's 3,000 a month ([turn-on-workers-paid](turn-on-workers-paid.md))

## What it's for

Auth0 sends sign-in email (verification links, password resets) through
Cloudflare Email Service over SMTP, from `sign-in@jimhillr.com`. Jim chose
it on 2026-12-15 after Gmail flagged the verification email from Auth0's
built-in test sender.

| Setting | Value |
| --- | --- |
| Provider | `smtp` |
| Host and port | `smtp.mx.cloudflare.net:465` (implicit TLS) |
| User | `api_token` (Cloudflare's fixed SMTP user) |
| Password | the Cloudflare token `jimhillr-auth0-email`, Email Sending Write only |
| From | `jimhillr account <sign-in@jimhillr.com>` (the bare address if Auth0 refuses the name; [EML-101](../email.md)) |

The sending domain `jimhillr.com` and the SPF, DKIM, bounce and DMARC
records Cloudflare makes for it come from the `cloudflare` stack
(`infra/src/stacks/email_sending.rs`).

## Why a person

Nobody types anything. Infra Mint (`infra/src/mint/auth0_email.rs`) makes
the token and writes it from Cloudflare's answer straight into Auth0, so it
is never in git, OpenTofu state, a GitHub secret or a chat. `OpenTofu`'s
`auth0_email_provider` would keep the password in state (IAC-002), so the
provider is set by Infra Mint, not the `auth0` stack. Jim only approves the
Infra Mint run, as for every credential (decision 0010).

## Before you start

- Workers Paid is on ([HUM-BRDZ](../../../issues/human/turn-on-workers-paid.md));
  before that Cloudflare sends only to verified addresses.
- Infra Apply of the `cloudflare` stack has onboarded `jimhillr.com`.

## Steps

1. Infra Mint runs on its own when `infra/docs/secrets.toml` changes on
   main, and each quarter. It gives its own Auth0 app the
   `read:email_provider`, `create:email_provider` and
   `update:email_provider` scopes if missing, makes or rolls the token, and
   sets the provider. It also puts the provider back whenever it finds
   another one set by hand.
2. Approve the run in `infra-credentials` when an agent links it.

## Where secrets go

Only into Auth0's email provider (`credentials.smtp_pass`), straight from
Cloudflare's answer, masked in the job log. To remake it, raise the
credential's `generation` in a PR.

## Verify

Auth0 dashboard > **Branding** > **Email Provider** shows SMTP with host
`smtp.mx.cloudflare.net` and From `sign-in@jimhillr.com` (the password
field stays blank). Send a test from that page, or sign up with a new
address: the email arrives from "jimhillr account" `sign-in@jimhillr.com`, and Gmail's
**Show original** says SPF, DKIM and DMARC `PASS`.

The link in the email starts with `https://account.jimhillr.com/`. The
`auth0` stack sets that, not this provider: `enable_custom_domain_in_emails`
in [`auth0.rs`](../../../infra/src/stacks/auth0.rs) and the default domain
in [`auth0_branding.rs`](../../../infra/src/stacks/auth0_branding.rs). Links
in emails sent before that keep the tenant's own domain and still open.

## Undo or rotate

Rotate: raise `generation` for `auth0-email-smtp`. Undo: a PR that removes
the credential and switches Auth0 back to its built-in sender (Auth0
dashboard > **Branding** > **Email Provider** > turn off the custom
provider, the one hand step, since Infra Mint never deletes), then the
token `jimhillr-auth0-email` can be deleted.
