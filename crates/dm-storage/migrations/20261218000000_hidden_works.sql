-- Local preference shared by every owner. Metadata upserts leave this alone.
ALTER TABLE works ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1));
