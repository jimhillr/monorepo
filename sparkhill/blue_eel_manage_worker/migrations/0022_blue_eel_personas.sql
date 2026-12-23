-- The `sample` row rule for Blue Eel's personas (auth_sdk decision 0007
-- item 6; sparkhill issues/flags-personas-4-blue-eel.md), from
-- persona::migration. Every table a persona can reach gets `sample`, 0 for
-- every row there is today. The Worker pins every query on these tables to
-- one value (product_db::Scope): 1 while a persona is on, 0 otherwise, so a
-- persona session never reads or writes a real row and a real session
-- never sees a sample one. product_db_usage and blue_eel_mail_days are
-- the Worker's own counters and stay out.
ALTER TABLE blue_eel_adults ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_learners ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_guardians ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_learner_codes ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_learner_history ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_feedback ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_feedback_replies ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_feedback_history ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_tracings ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_tracings_history ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_expert_asks ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_access_grants ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_grant_requests ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_consent_forms ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_grant_letters ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_grant_drawings ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_programs ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_learner_programs ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_adult_seen ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_mail_outbox ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_grant_reminders ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_schools ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_school_educators ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_classes ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_school_learners ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_question_answers ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_question_replies ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_question_outcomes ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
