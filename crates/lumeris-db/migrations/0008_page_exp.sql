-- Another Book page EXP: the unspent pool, earned alongside base EXP.
ALTER TABLE char ADD COLUMN pageexp u64 NOT NULL DEFAULT 0;
