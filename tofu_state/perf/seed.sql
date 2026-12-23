-- Seed for the load evals (`mise run perf`, PERF-106): state about as big
-- as infra's should be in a year, so a slow read shows up. Six stacks
-- (three today: auth0, cloudflare, github), each with the 10 versions the
-- Worker keeps, each version about 200 KB of OpenTofu's encrypted JSON
-- (random hex standing in for the ciphertext). About 12 MB in all, made
-- here by SQL so the file stays small. Loaded only into the local D1 that
-- `wrangler dev --local` uses, never into Cloudflare.
WITH RECURSIVE
  stacks(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM stacks WHERE n < 6),
  versions(v) AS (SELECT 1 UNION ALL SELECT v + 1 FROM versions WHERE v < 10)
INSERT INTO states (stack, version, body)
SELECT
  'perf-' || stacks.n,
  versions.v,
  '{"serial":' || versions.v || ',"lineage":"perf","encrypted_data":"' || hex(randomblob(100000)) || '","encryption_version":"v0"}'
FROM stacks, versions;

-- One held lock, as during an apply.
INSERT INTO locks (stack, id, info)
VALUES ('perf-2', 'perf-lock', '{"ID":"perf-lock","Operation":"OperationTypeApply","Who":"perf@runner"}');
