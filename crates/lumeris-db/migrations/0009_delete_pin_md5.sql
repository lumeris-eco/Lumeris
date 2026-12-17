-- The client sends the character delete PIN as md5 hex: the plain default PIN "0000" never matched.
UPDATE login SET deletepass = md5('0000') WHERE deletepass = '0000';
