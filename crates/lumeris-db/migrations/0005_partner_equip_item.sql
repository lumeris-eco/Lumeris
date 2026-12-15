-- A partner's weapon and costume keep their per-item state (identification, durability, refine, dye, rental):
-- the whole item record, as in the inventory blob. NULL on older rows, which are rebuilt from item_id.
ALTER TABLE partnerequip ADD COLUMN item bytea;
