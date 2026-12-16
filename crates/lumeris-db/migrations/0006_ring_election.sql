-- Ring master election: the candidate (0 = none), the end of the vote and the members who agreed.
ALTER TABLE ring ADD COLUMN candidate u32 NOT NULL DEFAULT 0;
ALTER TABLE ring ADD COLUMN vote_end timestamp(0) DEFAULT NULL;

CREATE TABLE ringvote (
  ring_id u32 NOT NULL,
  char_id u32 NOT NULL,
  PRIMARY KEY (ring_id, char_id)
);
