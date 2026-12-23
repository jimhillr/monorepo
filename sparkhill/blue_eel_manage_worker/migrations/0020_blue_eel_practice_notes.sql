-- Notes on the practice (expert feedback phase 2): a note is on a letter,
-- as every note so far, or on a practice setup, kept as JSON
-- (feedback::wire::Practice). An answer to a question sent from a practice
-- page keeps its setup too. Nothing here is about a learner.
ALTER TABLE blue_eel_feedback ADD COLUMN kind TEXT NOT NULL DEFAULT 'letter';
ALTER TABLE blue_eel_feedback ADD COLUMN practice TEXT;
ALTER TABLE blue_eel_question_answers ADD COLUMN practice TEXT;
