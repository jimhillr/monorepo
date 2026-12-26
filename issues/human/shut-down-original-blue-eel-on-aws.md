---
id: HUM-5HJ4
project: sparkhill
added: 2026-12-08
runbook: standards/docs/runbooks/shut-down-original-blue-eel-on-aws.md
---

## Requirement

Retire the original Blue Eel app (Jim's choice, 2026-12-08) under the `retired` gate: first put a notice on `blue.eel.education` giving a retirement date at least 30 days away and how a learner or teacher can ask for their uploaded tracings; answer any request by sending that person their own files; then, on the date, once the redirect to our Blue Eel is live (sparkhill/issues/redirect-blue-eel-education.md), delete the CloudFront distribution, its ACM certificate and the S3 buckets, including `eel3-data`, whose `practice/` folder holds learners' tracings. With both domain transfers done, this is the last thing on AWS, so the account can then be closed (plan infra/docs/plans/2026-12-move-domains-off-aws.md).

Jim (2026-12-22) set the retirement date: **Sunday, 2027-02-28**, and dropped the notice and contact address: "I don't think we need any notifications for the old app. It had no sign up or data retained." Skip part A of the runbook; on that day, once the redirect is live, do part B.

## Why it can't be automated

The app and its data are in Jim's own AWS account, agents never hold an AWS credential, only Jim may open learners' files to answer a request, and deleting their data and closing an account can't be undone.

## Runbook

[Retire the original Blue Eel app and shut it down on AWS](../../standards/docs/runbooks/shut-down-original-blue-eel-on-aws.md)
