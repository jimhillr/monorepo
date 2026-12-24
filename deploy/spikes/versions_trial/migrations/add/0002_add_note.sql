-- The "add" half of a change: version a never reads it, version b does.
-- The trial applies it while a serves all traffic and before b is uploaded.
ALTER TABLE items ADD COLUMN note TEXT DEFAULT 'added';
