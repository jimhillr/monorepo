# Notes on account's issues

## Change your account email

A person changes the email they sign in with and keeps their account:
[decision 0001](../docs/decisions/0001-change-your-account-email.md).
The check on Auth0 goes first. Blue Eel's screens are in
`sparkhill/issues/`, and wait until Blue Eel no longer mails a stored
address.

## Account IDs, not emails (standards 0056)

Databases refer to people by account ID, and an email lives only on an
open request or invitation:
[standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md).
The library part is in `product_db/issues/`, the check in
`chores/issues/`, the lookup is done
([how to use it](../../auth_sdk/account/README.md#looking-up-an-email)), the shared roles library is in
`auth_sdk/issues/`, and Blue Eel's three steps are in
`sparkhill/issues/`.
