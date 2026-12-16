-- Item tickets: a 16-digit code exchanged once at an Item Ticket Exchange Machine for its item.
CREATE TABLE itemticket (
  code char(16) NOT NULL,
  item_id u32 NOT NULL,
  qty u16 NOT NULL,
  created timestamp(0) NOT NULL,
  used_by u32 DEFAULT NULL,
  used_at timestamp(0) DEFAULT NULL,
  PRIMARY KEY (code)
);
