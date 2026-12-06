-- Social schema. Restoring a party after a restart needs no schema change: members load in partymember.index order.

-- Ring names are unique case-insensitively (checked atomically, without a SELECT-then-INSERT race).
CREATE UNIQUE INDEX ring_name ON ring (ci(name));

-- Deterministic member order at load. Holds the in-memory key (8..=47).
ALTER TABLE ringmember ADD COLUMN slot u8 NOT NULL DEFAULT 0;
