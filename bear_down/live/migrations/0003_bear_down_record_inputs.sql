-- Each published build keeps its inputs key (Bear Down decision 0019 point 3).
-- Rows recorded before this have none. The append-only triggers from 0001 stay.
ALTER TABLE bear_down_record ADD COLUMN inputs TEXT;
CREATE INDEX IF NOT EXISTS bear_down_record_by_inputs ON bear_down_record (inputs);
