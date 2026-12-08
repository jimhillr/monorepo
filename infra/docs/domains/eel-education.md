# eel.education

- **Registrar:** AWS Route 53 Domains, moving to Porkbun
  ([human task](../../../issues/human/transfer-eel-education-to-porkbun.md)).
- **DNS:** not checked from here; most likely a Route 53 hosted zone. Moving
  to a free Cloudflare zone
  ([human task](../../../issues/human/move-eel-education-dns-to-cloudflare.md)).
- **Serves:** `blue.eel.education`, the original Blue Eel app, from Amazon
  S3 behind CloudFront. That hosting is also on AWS and moves separately
  ([issue](../../../sparkhill/issues/move-live-blue-eel-off-aws.md)).
- **Why it moves:** Jim, 2026-12-08: "I don't want anything on AWS at this
  time." Plan: [move our domains off AWS](../plans/2026-12-move-domains-off-aws.md).
