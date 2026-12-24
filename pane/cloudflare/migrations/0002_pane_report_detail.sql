-- A report can say what it found in words, for a light that sums up more than
-- one run (pane decision 0003 point 1). Reports kept before this have none.
ALTER TABLE pane_check_reports ADD COLUMN detail TEXT;
ALTER TABLE pane_check_latest ADD COLUMN detail TEXT;
