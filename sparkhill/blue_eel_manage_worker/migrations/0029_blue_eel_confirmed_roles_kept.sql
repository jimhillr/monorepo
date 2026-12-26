-- A year of birth typed while adding a second role never takes away a role
-- the account already confirmed (../../docs/decisions/0006-guardian-learner-expert-rights.md
-- item 2, amended 2026-12-24 and 2026-12-26). This applies that to the
-- accounts blocked before the rule: each gets back exactly the roles its
-- history confirms, on the notice version it last agreed to. It changes
-- nothing when there are none.
--
-- An account whose first answer was under 18 stays blocked. So does one
-- that deleted its Blue Eel data and then answered under 18: what it
-- confirmed before the delete doesn't count.
--
-- The history says so first, one row an account.
INSERT OR IGNORE INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
SELECT '0029 ' || a.sub, CAST(strftime('%s', 'now') AS INTEGER), '', a.sub, 'adult_unblocked', 'migration 0029'
FROM blue_eel_adults a
WHERE a.blocked = 1 AND EXISTS (
  SELECT 1 FROM blue_eel_learner_history c
  WHERE c.actor = a.sub AND c.event = 'adult_confirmed' AND c.at <= a.confirmed_at
    AND NOT EXISTS (
      SELECT 1 FROM blue_eel_learner_history d
      WHERE d.actor = a.sub AND d.event = 'account_deleted' AND d.at >= c.at
    )
);
-- `detail` is the role and the notice version, as in 'guardian notice 3'.
WITH kept AS (
  SELECT c.actor AS sub,
    MAX(c.detail LIKE 'guardian notice %') AS guardian,
    MAX(c.detail LIKE 'educator notice %') AS educator,
    MAX(CAST(substr(c.detail, instr(c.detail, ' notice ') + 8) AS INTEGER)) AS notice,
    MAX(c.at) AS confirmed_at
  FROM blue_eel_learner_history c
  JOIN blue_eel_adults a ON a.sub = c.actor
  WHERE a.blocked = 1 AND c.event = 'adult_confirmed' AND c.at <= a.confirmed_at
    AND NOT EXISTS (
      SELECT 1 FROM blue_eel_learner_history d
      WHERE d.actor = c.actor AND d.event = 'account_deleted' AND d.at >= c.at
    )
  GROUP BY c.actor
)
UPDATE blue_eel_adults SET
  blocked = 0,
  guardian = kept.guardian,
  educator = kept.educator,
  notice = kept.notice,
  confirmed_at = kept.confirmed_at
FROM kept WHERE kept.sub = blue_eel_adults.sub;
