# Retire the original Blue Eel app and shut it down on AWS

- **Kind:** one-time, in two parts at least 30 days apart
- **Status:** open (issues/human/shut-down-original-blue-eel-on-aws.md)
- **Time:** about 20 minutes for part A; then a few minutes for each data
  request; then about 30 minutes for part B, spread over a day
  (CloudFront takes a while to disable)
- **Cost:** $0. It ends whatever S3, CloudFront and data transfer the
  app costs today, and, once the domains are gone too, the AWS account.

Jim (2026-12-22): no notice and no contact address; the old app had no sign-up and kept no data. Skip part A; the retirement date is 2027-02-28.

## What it's for

Jim retired the original Blue Eel app on 2026-12-08: `blue.eel.education`
will redirect to our Blue Eel, and its AWS hosting goes (Jim, 2026-12-08:
"I don't want anything on AWS at this time";
[plan](../../../infra/docs/plans/2026-12-move-domains-off-aws.md)).

The app's `eel3-data` bucket holds learners' tracings in `practice/`,
uploaded when a learner or teacher turned on Upload Practice, filed under
the student name typed in the app's settings. So it retires the way the
[`retired` gate](../product-lifecycle.md#into-retired) asks, even though
the app isn't a project in this repo: people are told at least 30 days
ahead, can get their data first, and their data is deleted on the
published date ([user trust](../user-trust.md)).

## Why a person

The app and its data are in Jim's own AWS account, agents never hold an
AWS credential, only Jim may open learners' files to answer a request,
and deleting their data or an account can't be undone.

## Before you start

- Signed in to the AWS console as the account owner.
- Pick the **retirement date**, at least 30 days from the day you post
  the notice, and the **contact** people write to for their tracings (an
  email address you read). Tell the project both, so an agent schedules
  the redirect for that date.

## Steps

### A. Notice (day 0)

1. **S3: add the notice to the app's page.** S3 > the bucket that serves
   `blue.eel.education` (the origin of the CloudFront distribution whose
   alternate domain name is `blue.eel.education`) > download
   `index.html`, keep the original, and add this right after `<body>`,
   with your date and contact filled in:

   ```html
   <div style="padding:12px;background:#fff3cd;color:#222;font:16px/1.4 sans-serif;text-align:center">
     This version of Blue Eel closes on DATE. After that, this address opens
     the new Blue Eel, which keeps practice on your device. If you uploaded
     practice and want a copy, or want it deleted sooner, write to CONTACT
     before DATE. Everything uploaded here is deleted on DATE.
   </div>
   ```

   Upload it back with the same name and content type `text/html`.
2. **CloudFront: show it now.** The distribution > Invalidations > Create,
   path `/index.html`. Open `https://blue.eel.education` in a private
   window and check the notice shows.

### B. Answer requests (days 1 to 30)

3. For a request for someone's own tracings, find the files under their
   student name in `eel3-data/practice/`, download only those, and send
   them only to the person who asked, once you're satisfied they're that
   learner, their parent or their teacher. For a request to delete, delete
   those files at once. Keep no copy either way. Don't open any other
   learner's files.

### C. Shut down (on the date, after the redirect is live)

4. **Check the redirect.** An agent turns it on for the date
   ([issue](../../../sparkhill/issues/redirect-blue-eel-education.md)).
   `https://blue.eel.education` in a private window should land on our
   Blue Eel. Don't go on until it does.
5. **CloudFront: disable the distribution** from step 1. Wait until its
   status shows **Disabled** (up to an hour or so).
6. **CloudFront: delete it**, then delete any origin access control or
   identity it used (CloudFront > Origin access) that nothing else uses.
7. **ACM: delete the certificate.** Certificate Manager, region
   `us-east-1` > the certificate for `blue.eel.education` (or
   `*.eel.education`) > Delete. It can only be deleted once no
   distribution uses it.
8. **S3: empty and delete the app's buckets**: the one that served the
   site and `eel3-data`. For each: Empty (type the confirmation), then
   Delete. No copy of `practice/` is kept.
9. **Anything else the app used.** Check Billing > Bills for last month:
   each service with a charge (Lambda, API Gateway, Cognito, Route 53
   hosted zones) should be the app's or a domain's. Remove the app's ones
   the same way; leave the hosted zones and domains to their own runbooks.
10. **Close the AWS account**, once both domain transfers are done
    ([transfer runbook](transfer-jimhillr-com-to-porkbun.md)) and Billing
    > Bills shows nothing left: Account > Close account. AWS keeps it
    suspended for 90 days, during which it can be reopened.

## Where secrets go

None. This makes and keeps no credential. Learners' files you send for a
request go only to the person who asked, never into the repo, a chat or a
shared folder.

## Verify

- After part A: the notice shows on `https://blue.eel.education`.
- After part C: `https://blue.eel.education` still redirects to our Blue
  Eel (the redirect is on Cloudflare, so the shutdown doesn't touch it);
  CloudFront, Certificate Manager and S3 list nothing for Blue Eel; the
  next month's AWS bill is $0, or the account is closed.
- Tell the project after each part ("notice is up, date DATE", then "the
  original Blue Eel is off AWS", with how many data requests came in), so
  an agent updates the plan and deletes the issue file.

## Undo or rotate

Part A: upload the original `index.html` again and invalidate it. Until
step 8, re-enable the distribution to serve the old app again (the
redirect on Cloudflare would need turning off first). After step 8,
nothing: deleted buckets and their data can't be brought back. A closed
account can be reopened within 90 days.
