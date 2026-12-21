-- Guardians' data rights (sparkhill decision 0006 item 7, rights phase 2):
-- a guardian can pause a learner, which stops new learner sessions until
-- they resume. Existing learners start unpaused.
ALTER TABLE blue_eel_learners ADD COLUMN paused INTEGER NOT NULL DEFAULT 0;
