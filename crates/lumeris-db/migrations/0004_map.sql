
-- claim_api_items runs at every map load; only pending rows are looked up.
CREATE INDEX apiitem_pending ON apiitem (char_id) WHERE status = 0;

-- startup clean-up deletes by age.
CREATE INDEX log_eventtime ON log (eventtime);
