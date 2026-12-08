---
kind: todo
priority: backlog
tags: [agent-generated, agent-ignore]
added: 2026-12-08
---

The original Blue Eel app at `blue.eel.education` is still on AWS after its
domain moves (Jim, 2026-12-08: "I don't want anything on AWS at this
time"): its page is served by Amazon S3 behind CloudFront, it loads letter
shapes from the public `eel3-data` S3 bucket, and that bucket's `practice/`
folder holds real learners' tracings ([plan](../../infra/docs/plans/2026-12-move-domains-off-aws.md#what-still-runs-on-aws-after-this)).
Waiting on Jim's choice of what `blue.eel.education` serves next (rehost
the current app on Cloudflare Pages, point it at our Blue Eel, which is a
promotion with its gates and review deck, or retire it), and of what
happens to the learners' practice files (hand them to Jim, then delete).
Once he chooses, write the plan in `sparkhill/docs/plans/` with its cost
at scale, keep the move privacy-first (never read the `practice/` files,
standards/docs/user-trust.md), and remove agent-ignore. Done when nothing
`blue.eel.education` needs is on AWS and Jim can close the AWS account.
