//! Login-server queries: accounts, character list, friends, gifts, rankings and tamaire lendings.

use super::*;

const ACCOUNT_COLS: &str = "SELECT account_id,username,password,deletepass,gmlevel,bank,banned,\
    questresettime,lastip,macaddress,playernames,exstorage,lastlogintime FROM login";

fn account_from_row(r: &PgRow) -> Result<Account> {
    Ok(Account {
        account_id: int(r, "account_id")?,
        username: r.try_get("username")?,
        password: r.try_get("password")?,
        delete_password: r.try_get("deletepass")?,
        gm_level: int(r, "gmlevel")?,
        bank: int(r, "bank")?,
        banned: int::<u8>(r, "banned")? == 1,
        quest_reset_time: r.try_get("questresettime")?,
        last_ip: r.try_get("lastip")?,
        mac_address: r.try_get("macaddress")?,
        player_names: r.try_get("playernames")?,
        ex_storage: int(r, "exstorage")?,
        last_login_time: r.try_get("lastlogintime")?,
    })
}

fn friend_from_row(r: &PgRow, with_jlv3: bool) -> Result<FriendInfo> {
    Ok(FriendInfo {
        char_id: int(r, "char_id")?,
        name: r.try_get("name")?,
        job: int(r, "job")?,
        level: int(r, "lv")?,
        job_level1: int(r, "jlv1")?,
        job_level2x: int(r, "jlv2x")?,
        job_level2t: int(r, "jlv2t")?,
        job_level3: if with_jlv3 { int(r, "jlv3")? } else { 0 },
    })
}

/// Account write, shared by the login path and `save_char`.
pub(super) async fn write_account(c: &mut sqlx::PgConnection, a: &Account) -> Result<()> {
    sqlx::query(
        "UPDATE login SET username=$1,password=$2,deletepass=$3,bank=$4,banned=$5,lastip=$6,\
         questresettime=$7,lastlogintime=$8,macaddress=$9,playernames=$10,exstorage=$11 \
         WHERE account_id=$12",
    )
    .bind(&a.username)
    .bind(&a.password)
    .bind(&a.delete_password)
    .bind(i64::from(a.bank))
    .bind(i16::from(a.banned))
    .bind(clip(&a.last_ip, 20))
    .bind(a.quest_reset_time)
    .bind(now_local())
    .bind(clip(&a.mac_address, 15))
    .bind(clip(&a.player_names, 50))
    .bind(i16::from(a.ex_storage))
    .bind(i64::from(a.account_id))
    .execute(&mut *c)
    .await?;
    Ok(())
}

/// The map server's account write (logout save): only the columns the map changes. security: the stale login-time
/// row is never written back, so a ban, password or delete-password change made while the player is online stays.
pub(super) async fn write_account_map(c: &mut sqlx::PgConnection, a: &Account) -> Result<()> {
    sqlx::query(
        "UPDATE login SET bank=$1,lastip=$2,questresettime=$3,lastlogintime=$4,macaddress=$5,playernames=$6,\
         exstorage=$7 WHERE account_id=$8",
    )
    .bind(i64::from(a.bank))
    .bind(clip(&a.last_ip, 20))
    .bind(a.quest_reset_time)
    .bind(now_local())
    .bind(clip(&a.mac_address, 15))
    .bind(clip(&a.player_names, 50))
    .bind(i16::from(a.ex_storage))
    .bind(i64::from(a.account_id))
    .execute(&mut *c)
    .await?;
    Ok(())
}

impl Db {
    // ---- accounts -------------------------------------------------------------------------

    /// False when the user does not exist. Username is case-insensitive.
    pub async fn check_password(&self, user: &str, client_hash: &str, front: u32, back: u32) -> Result<bool> {
        let stored: Option<String> = sqlx::query_scalar("SELECT password FROM login WHERE ci(username)=ci($1) LIMIT 1")
            .bind(user)
            .fetch_optional(&self.pool)
            .await?;
        Ok(stored.is_some_and(|p| client_hash == password_challenge(&p, front, back)))
    }

    /// Case-insensitive. `username` comes from the stored row, never from the typed name, so a later
    /// account write keeps the stored case.
    pub async fn get_account(&self, username: &str) -> Result<Option<Account>> {
        let sql = sqlx::AssertSqlSafe(format!("{ACCOUNT_COLS} WHERE ci(username)=ci($1) LIMIT 1"));
        let row = sqlx::query(sql).bind(username).fetch_optional(&self.pool).await?;
        row.as_ref().map(account_from_row).transpose()
    }

    /// Every account; an empty vec when there are none.
    pub async fn get_all_accounts(&self) -> Result<Vec<Account>> {
        // ordered by id: an unordered heap scan would follow the UPDATE history of `login`
        let sql = sqlx::AssertSqlSafe(format!("{ACCOUNT_COLS} ORDER BY account_id"));
        let rows = sqlx::query(sql).fetch_all(&self.pool).await?;
        rows.iter().map(account_from_row).collect()
    }

    /// Account write at login: lastlogintime = local now.
    pub async fn write_account_login(&self, a: &Account) -> Result<()> {
        write_account(&mut *self.pool.acquire().await?, a).await
    }

    /// Account registration: md5 hex password, deletepass md5 hex of "0000" (the client sends the PIN as md5 hex).
    pub async fn create_account(&self, username: &str, plaintext: &str) -> Result<u32> {
        let now = now_local();
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO login(username,password,deletepass,banned,gmlevel,bank,vshop_points,\
             used_vshop_points,lastip,questresettime,lastlogintime) VALUES ($1,$2,$3,0,0,0,0,0,'',$4,$5) \
             RETURNING account_id",
        )
        .bind(username)
        .bind(md5_hex(plaintext))
        .bind(md5_hex("0000"))
        .bind(now)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;
        conv(id, "account_id")
    }

    /// Account of a char; 0 if the char does not exist.
    pub async fn get_account_id(&self, char_id: u32) -> Result<u32> {
        let id: Option<i64> = sqlx::query_scalar("SELECT account_id FROM \"char\" WHERE char_id=$1 LIMIT 1")
            .bind(i64::from(char_id))
            .fetch_optional(&self.pool)
            .await?;
        id.map_or(Ok(0), |v| conv(v, "account_id"))
    }

    // ---- characters -----------------------------------------------------------------------

    /// Char list of an account, each with its raw `inventory.data` (None if no row/NULL).
    /// Form is always normal-form (0): a pc's form starts at 0 and nothing here sets it.
    /// Ordered by char_id.
    pub async fn get_chars(&self, account_id: u32) -> Result<Vec<(CharSummary, Option<Vec<u8>>)>> {
        let rows = sqlx::query(
            "SELECT c.char_id,c.account_id,c.name,c.slot,c.race,c.gender,c.hairstyle,c.haircolor,\
             c.wig,c.face,c.tailstyle,c.wingstyle,c.wingcolor,c.job,c.mapid,c.lv,c.jlv1,\
             c.jlv2x,c.jlv2t,c.jlv3,c.questremaining,c.questresettime,c.ring,i.data \
             FROM \"char\" c LEFT JOIN inventory i ON i.char_id=c.char_id \
             WHERE c.account_id=$1 ORDER BY c.char_id",
        )
        .bind(i64::from(account_id))
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in &rows {
            let job: u8 = int(r, "job")?;
            let slot: Option<u8> = opt_int(r, "slot")?;
            let mut c = CharSummary {
                char_id: int(r, "char_id")?,
                account_id: int(r, "account_id")?,
                name: r.try_get("name")?,
                slot: slot.unwrap_or(0),
                race: int(r, "race")?,
                form: 0,
                gender: int(r, "gender")?,
                hair_style: int(r, "hairstyle")?,
                hair_color: int(r, "haircolor")?,
                wig: int(r, "wig")?,
                face: int(r, "face")?,
                tail_style: int(r, "tailstyle")?,
                wing_style: int(r, "wingstyle")?,
                wing_color: int(r, "wingcolor")?,
                job,
                map_id: int(r, "mapid")?,
                level: int(r, "lv")?,
                job_level1: int(r, "jlv1")?,
                job_level2x: int(r, "jlv2x")?,
                job_level2t: int(r, "jlv2t")?,
                job_level3: int(r, "jlv3")?,
                quest_remaining: int(r, "questremaining")?,
                quest_reset_time: Some(r.try_get("questresettime")?),
                rebirth: is_rebirth(job),
                ring_id: int(r, "ring")?,
                equip_display: [0; 14],
            };
            let mut inv: Option<Vec<u8>> = r.try_get("data")?;
            if slot.is_none() {
                // intentional: a NULL slot lists the char at slot 0 with no ring and no inventory
                // (no equipment shown).
                c.ring_id = 0;
                inv = None;
            }
            out.push((c, inv));
        }
        Ok(out)
    }

    /// Case-insensitive.
    pub async fn char_name_exists(&self, name: &str) -> Result<bool> {
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM \"char\" WHERE ci(name)=ci($1)")
            .bind(name)
            .fetch_one(&self.pool)
            .await?;
        Ok(n > 0)
    }

    /// Creates a char; every new character gets the same initial values (listed below).
    /// The warehouse row is written only if the account has none.
    /// A name taken case-insensitively fails with a unique violation (SQLSTATE 23505).
    pub async fn create_char(&self, nc: &NewChar, inventory_blob: &[u8], new_warehouse_blob: &[u8]) -> Result<u32> {
        // the EP login time starts at the minimum date, stored as 0001-01-01 00:00:00
        let ep_login = NaiveDate::from_ymd_opt(1, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
        let mut tx = self.pool.begin().await?;
        let char_id: i64 = sqlx::query_scalar(
            "INSERT INTO \"char\"(account_id,name,race,gender,hairstyle,haircolor,wig,face,job,\
             mapid,lv,jlv1,jlv2x,jlv2t,questremaining,slot,x,y,dir,hp,max_hp,mp,max_mp,\
             sp,max_sp,str,dex,intel,vit,agi,mag,statspoint,skillpoint,skillpoint2x,\
             skillpoint2t,gold,ep,eplogindate,tailstyle,wingstyle,wingcolor,lv1,jlv3,\
             skillpoint3,explorerexp) VALUES ($1,$2,$3,$4,$5,$6,255,$7,0,$8,1,1,1,1,9,$9,$10,$11,0,120,120,\
             120,220,100,100,$12,$13,$14,$15,$16,$17,2,3,0,0,0,$19,$18,0,0,0,0,0,0,0) RETURNING char_id",
        )
        // wig=0xFF, lv/jlv1/2x/2t=1, questremaining=9, dir=2 -> stored dir/45=0, HP 120/120, MP 120/220,
        // SP 100/100, statspoint=2, skillpoint=3, gold=0, EP=100 (capped to the max EP at login); a DEM starts at EP 0,
        // as the 2017 game shows 0/30 on arrival in the dream and the tutorial tops it up.
        .bind(i64::from(nc.account_id))
        .bind(&nc.name)
        .bind(i16::from(nc.race))
        .bind(i16::from(nc.gender))
        .bind(i32::from(nc.hair_style))
        .bind(i16::from(nc.hair_color))
        .bind(i32::from(nc.face))
        .bind(i64::from(nc.map_id))
        .bind(i16::from(nc.slot))
        .bind(i16::from(nc.x))
        .bind(i16::from(nc.y))
        .bind(i32::from(nc.str_))
        .bind(i32::from(nc.dex))
        .bind(i32::from(nc.int))
        .bind(i32::from(nc.vit))
        .bind(i32::from(nc.agi))
        .bind(i32::from(nc.mag))
        .bind(ep_login)
        .bind(if nc.race == crate::global::PcRace::Dem as u8 { 0i64 } else { 100 })
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query("INSERT INTO inventory(char_id,data) VALUES ($1,$2)")
            .bind(char_id)
            .bind(inventory_blob)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO warehouse(account_id,data) VALUES ($1,$2) ON CONFLICT (account_id) DO NOTHING")
            .bind(i64::from(nc.account_id))
            .bind(new_warehouse_blob)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        conv(char_id, "char_id")
    }

    /// Deletes a char in one transaction. Returns whether the char row existed.
    /// Every per-char side row goes too, so nothing is left orphaned; partners belong to items
    /// and account-scoped rows (avar, warehouse, fgarden) stay.
    pub async fn delete_char(&self, char_id: u32) -> Result<bool> {
        let id = i64::from(char_id);
        let mut tx = self.pool.begin().await?;
        let n = sqlx::query("DELETE FROM \"char\" WHERE char_id=$1").bind(id).execute(&mut *tx).await?;
        for sql in [
            "DELETE FROM inventory WHERE char_id=$1",
            "DELETE FROM skill WHERE char_id=$1",
            "DELETE FROM cvar WHERE char_id=$1",
            "DELETE FROM friend WHERE char_id=$1 OR friend_char_id=$1",
            "DELETE FROM another_paper WHERE char_id=$1",
            "DELETE FROM stamp WHERE char_id=$1",
            "DELETE FROM mobstates WHERE char_id=$1",
            "DELETE FROM navi WHERE char_id=$1",
            "DELETE FROM tamairelending WHERE char_id=$1",
            "DELETE FROM tamairerental WHERE char_id=$1",
            "DELETE FROM dualjob WHERE char_id=$1",
            "DELETE FROM dualjob_skill WHERE char_id=$1",
        ] {
            sqlx::query(sql).bind(id).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(n.rows_affected() > 0)
    }

    // ---- friends --------------------------------------------------------------------------

    /// Chars `char_id` lists as friends. `job_level3` is not loaded (0);
    /// rows pointing at deleted chars are skipped.
    pub async fn get_friend_list(&self, char_id: u32) -> Result<Vec<FriendInfo>> {
        let rows = sqlx::query(
            "SELECT c.char_id,c.name,c.job,c.lv,c.jlv1,c.jlv2x,c.jlv2t FROM friend f \
             JOIN \"char\" c ON c.char_id=f.friend_char_id WHERE f.char_id=$1 \
             ORDER BY f.friend_char_id",
        )
        .bind(i64::from(char_id))
        .fetch_all(&self.pool)
        .await?;
        rows.iter().map(|r| friend_from_row(r, false)).collect()
    }

    /// Chars that list `char_id` as a friend, with `job_level3`.
    pub async fn get_friend_list2(&self, char_id: u32) -> Result<Vec<FriendInfo>> {
        let rows = sqlx::query(
            "SELECT c.char_id,c.name,c.job,c.lv,c.jlv1,c.jlv2x,c.jlv2t,c.jlv3 FROM friend f \
             JOIN \"char\" c ON c.char_id=f.char_id WHERE f.friend_char_id=$1 \
             ORDER BY f.char_id",
        )
        .bind(i64::from(char_id))
        .fetch_all(&self.pool)
        .await?;
        rows.iter().map(|r| friend_from_row(r, true)).collect()
    }

    /// One direction. Idempotent: a repeated add writes no duplicate row.
    pub async fn add_friend(&self, char_id: u32, friend_char_id: u32) -> Result<()> {
        sqlx::query("INSERT INTO friend(char_id,friend_char_id) VALUES ($1,$2) ON CONFLICT DO NOTHING")
            .bind(i64::from(char_id))
            .bind(i64::from(friend_char_id))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn is_friend(&self, char_id: u32, friend_char_id: u32) -> Result<bool> {
        let row = sqlx::query("SELECT 1 FROM friend WHERE char_id=$1 AND friend_char_id=$2 LIMIT 1")
            .bind(i64::from(char_id))
            .bind(i64::from(friend_char_id))
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.is_some())
    }

    pub async fn delete_friend(&self, char_id: u32, friend_char_id: u32) -> Result<()> {
        sqlx::query("DELETE FROM friend WHERE char_id=$1 AND friend_char_id=$2")
            .bind(i64::from(char_id))
            .bind(i64::from(friend_char_id))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // ---- misc -----------------------------------------------------------------------------

    /// Ring emblem: data only if `client_date < emblem_date`.
    pub async fn get_ring_emblem(&self, ring_id: u32, client_date: NaiveDateTime) -> Result<RingEmblem> {
        let row = sqlx::query("SELECT emblem,emblem_date FROM ring WHERE ring_id=$1 LIMIT 1")
            .bind(i64::from(ring_id))
            .fetch_optional(&self.pool)
            .await?;
        let Some(r) = row else { return Ok(RingEmblem::None) };
        let data: Option<Vec<u8>> = r.try_get("emblem")?;
        let date: Option<NaiveDateTime> = r.try_get("emblem_date")?;
        Ok(match (data, date) {
            (Some(data), Some(date)) if client_date < date => RingEmblem::Changed { data, date },
            (Some(_), Some(date)) => RingEmblem::UpToDate { date },
            // intentional: an emblem without a date is a row error, and the client gets no reply
            (Some(_), None) => return Err(DbError::BadRow(format!("ring {ring_id}: emblem without emblem_date"))),
            (None, _) => RingEmblem::None,
        })
    }

    /// Gifts of an account, newest first. The signed INT columns are read as i32 and reinterpreted
    /// as u32.
    pub async fn get_gifts(&self, account_id: u32) -> Result<Vec<Gift>> {
        // a_id is a signed integer column: an id above i32::MAX cannot have gifts
        let Ok(a_id) = i32::try_from(account_id) else { return Ok(Vec::new()) };
        let rows = sqlx::query("SELECT * FROM gifts WHERE a_id=$1 ORDER BY postdate DESC")
            .bind(a_id)
            .fetch_all(&self.pool)
            .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in &rows {
            let mut items: Vec<(u32, u16)> = Vec::new();
            for i in 1..=10 {
                let id = r.try_get::<i32, _>(format!("itemid{i}").as_str())? as u32;
                let count = int::<u16>(r, &format!("count{i}"))?;
                // first wins on duplicate ids
                if id != 0 && !items.iter().any(|(x, _)| *x == id) {
                    items.push((id, count));
                }
            }
            out.push(Gift {
                gift_id: r.try_get::<i32, _>("giftid")? as u32,
                mail_id: r.try_get::<i32, _>("mail_id")? as u32,
                account_id: r.try_get::<i32, _>("a_id")? as u32,
                sender: r.try_get("sender")?,
                title: r.try_get("title")?,
                post_date: Some(r.try_get("postdate")?),
                items,
            });
        }
        Ok(out)
    }

    /// Items fill slots 1..10 in order (an id-0 entry still takes a slot), postdate = UTC now,
    /// `mail_id` left 0. Returns the new gift id.
    /// The signed integer columns reject ids above i32::MAX.
    pub async fn add_gift(&self, g: &Gift) -> Result<u32> {
        if g.items.len() > 10 {
            return Err(DbError::TooManyGiftItems(g.items.len()));
        }
        let mut ids = [0u32; 10];
        let mut counts = [0u16; 10];
        for (i, &(id, count)) in g.items.iter().enumerate() {
            if id != 0 {
                ids[i] = id;
                counts[i] = count;
            }
        }
        let mut q = sqlx::query_scalar(
            "INSERT INTO gifts(a_id,sender,postdate,title,itemid1,itemid2,itemid3,itemid4,\
             itemid5,itemid6,itemid7,itemid8,itemid9,itemid10,count1,count2,count3,count4,\
             count5,count6,count7,count8,count9,count10) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24) \
             RETURNING giftid",
        )
        .bind(i64::from(g.account_id))
        .bind(&g.sender)
        .bind(Utc::now().naive_utc().trunc_subsecs(0))
        .bind(&g.title);
        for id in ids {
            q = q.bind(i64::from(id));
        }
        for c in counts {
            q = q.bind(i32::from(c));
        }
        let id: i32 = q.fetch_one(&self.pool).await?;
        conv(id.into(), "giftid")
    }

    /// Top 100 by WRP; rank = index + 1.
    pub async fn get_wrp_ranking(&self) -> Result<Vec<WrpEntry>> {
        let rows = sqlx::query("SELECT char_id,name,lv,jlv3,job,wrp FROM \"char\" ORDER BY wrp DESC LIMIT 100")
            .fetch_all(&self.pool)
            .await?;
        rows.iter()
            .map(|r| {
                Ok(WrpEntry {
                    char_id: int(r, "char_id")?,
                    name: r.try_get("name")?,
                    level: int(r, "lv")?,
                    job_level3: int(r, "jlv3")?,
                    job: int(r, "job")?,
                    wrp: r.try_get("wrp")?,
                })
            })
            .collect()
    }

    /// Every tamaire lending, one entry per row, with the lender's name joined in for the lending list
    /// packet; lendings whose lender char is gone are skipped.
    pub async fn get_tamaire_lendings(&self) -> Result<Vec<TamaireLending>> {
        let rows = sqlx::query(
            "SELECT t.char_id,t.jobtype,t.baselv,t.postdue,t.comment,t.renter1,t.renter2,\
             t.renter3,t.renter4,c.name FROM tamairelending t JOIN \"char\" c ON c.char_id=t.char_id \
             ORDER BY t.char_id",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in &rows {
            let mut renters = Vec::new();
            for col in ["renter1", "renter2", "renter3", "renter4"] {
                let id: u32 = int(r, col)?;
                if id != 0 {
                    renters.push(id);
                }
            }
            out.push(TamaireLending {
                lender: int(r, "char_id")?,
                lender_name: r.try_get("name")?,
                job_type: int(r, "jobtype")?,
                base_level: int(r, "baselv")?,
                post_due: Some(r.try_get("postdue")?),
                comment: r.try_get("comment")?,
                renters,
            });
        }
        Ok(out)
    }

    /// Last lender of a char's tamaire rental; None without a row.
    pub async fn get_tamaire_last_lender(&self, char_id: u32) -> Result<Option<u32>> {
        let v: Option<i64> = sqlx::query_scalar("SELECT lastlender FROM tamairerental WHERE char_id=$1 LIMIT 1")
            .bind(i64::from(char_id))
            .fetch_optional(&self.pool)
            .await?;
        v.map(|v| conv(v, "lastlender")).transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ContainerType;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn md5_hex_matches_ascii() {
        // python: hashlib.md5(b"secret").hexdigest()
        assert_eq!(md5_hex("secret"), "5ebe2294ecd0e0f08eab7690d2a6ee69");
        // 'á' (one UTF-16 unit) becomes '?': md5(b"p?ss")
        assert_eq!(md5_hex("páss"), "f20540fdb360ba9e744cfdce0e5bdd79");
        // U+1F600 is a surrogate pair, replaced once -> "?": python hashlib.md5(b"?").hexdigest()
        assert_eq!(md5_hex("\u{1F600}"), "d1457b72c3fb323a2671125aef3eab5d");
    }

    #[test]
    fn challenge_is_sha1_over_front_md5_back() {
        // str = "12345" + "5ebe2294ecd0e0f08eab7690d2a6ee69" + "4294967295"
        // python: hashlib.sha1(str.encode()).hexdigest()
        let want = "28a943813537636cc43ebba58df04d8cf2109c3b";
        assert_eq!(password_challenge("5ebe2294ecd0e0f08eab7690d2a6ee69", 12345, u32::MAX), want);
        // stored value is lower-cased first
        assert_eq!(password_challenge("5EBE2294ECD0E0F08EAB7690D2A6EE69", 12345, u32::MAX), want);
    }

    #[test]
    fn rebirth_follows_job3() {
        for j in [7, 17, 27, 37, 47, 57, 67, 77, 87, 97, 107, 117, 120] {
            assert!(is_rebirth(j), "{j}");
        }
        for j in [0, 1, 3, 5, 11, 45, 115, 119, 121, 255] {
            assert!(!is_rebirth(j), "{j}");
        }
    }

    #[test]
    fn clip_counts_chars() {
        assert_eq!(clip(&Some("aé".repeat(30)), 50).unwrap().chars().count(), 50);
        assert_eq!(clip(&Some("abc".into()), 50).as_deref(), Some("abc"));
        assert_eq!(clip(&None, 5), None);
    }

    // ---- integration (PostgreSQL at LUMERIS_TEST_PG; skipped when unset) ------------------

    struct TestDb {
        db: Db,
        admin: PgPool,
        name: String,
    }

    async fn test_db(tag: &str) -> TestDb {
        static N: AtomicU32 = AtomicU32::new(0);
        let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
        let name = format!("lumeris_test_{tag}_{}_{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
        let admin = PgPool::connect(&base).await.expect("PostgreSQL at LUMERIS_TEST_PG reachable");
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"))).execute(&admin).await.unwrap();
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE \"{name}\""))).execute(&admin).await.unwrap();
        let db = Db::connect(&format!("{base}/{name}")).await.unwrap();
        db.migrate().await.unwrap();
        TestDb { db, admin, name }
    }

    impl TestDb {
        async fn exec(&self, sql: &str) {
            sqlx::query(sqlx::AssertSqlSafe(sql.to_owned())).execute(self.db.pool()).await.unwrap();
        }
        async fn count(&self, sql: &str) -> i64 {
            sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned())).fetch_one(self.db.pool()).await.unwrap()
        }
        async fn finish(self) {
            self.db.pool().close().await;
            crate::pg::drop_database(&self.admin, &self.name).await.unwrap();
        }
    }

    fn new_char(account_id: u32, name: &str, slot: u8) -> NewChar {
        NewChar {
            account_id,
            name: name.into(),
            slot,
            race: 1,
            gender: 1,
            hair_style: 7,
            hair_color: 60,
            face: 3,
            map_id: 10023000,
            x: 128,
            y: 129,
            str_: 8,
            dex: 3,
            int: 6,
            vit: 4,
            agi: 5,
            mag: 7,
            start_items: vec![(ContainerType::UpperBody, 50000001, 1)],
        }
    }

    #[tokio::test]
    async fn schema_superset_and_idempotent_migrate() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("schema").await;
        t.db.migrate().await.unwrap(); // second run is a no-op
        // 0002 drops the tables no live code uses; later migrations may add tables
        for gone in ["questinfo", "npcstates", "levellimit", "titlestates", "titleprerequisites"] {
            let n = t.count(&format!("SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='public' AND table_name='{gone}'")).await;
            assert_eq!(n, 0, "{gone}");
        }
        for (table, col) in [("login", "exstorage"), ("login", "lastip2"), ("char", "ncpoint"), ("char", "dualjobid"), ("char", "exstatpoint"), ("char", "exskillpoint"), ("char", "pageexp"), ("tamairelending", "postdue"), ("tamairerental", "currentlender")] {
            let n = t.count(&format!("SELECT COUNT(*) FROM information_schema.columns WHERE table_schema='public' AND table_name='{table}' AND column_name='{col}'")).await;
            assert_eq!(n, 1, "{table}.{col}");
        }
        // no column of the schema keeps a timezone-dependent type
        assert_eq!(t.count("SELECT COUNT(*) FROM information_schema.columns WHERE table_schema='public' AND table_name<>'_sqlx_migrations' AND data_type LIKE '%with time zone'").await, 0);
        // dualjob has a natural key
        t.exec("INSERT INTO dualjob(char_id,series_id) VALUES (1,2)").await;
        assert!(sqlx::query("INSERT INTO dualjob(char_id,series_id) VALUES (1,2)").execute(t.db.pool()).await.is_err());
        t.finish().await;
    }

    #[tokio::test]
    async fn accounts() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("accounts").await;
        let db = &t.db;
        let id = db.create_account("Alice", "secret").await.unwrap();
        for dup in ["alice", "ALICE"] {
            let e = db.create_account(dup, "x").await.unwrap_err();
            assert!(matches!(&e, DbError::Sql(sqlx::Error::Database(d)) if d.is_unique_violation()), "{dup}: {e}");
        }

        let a = db.get_account("ALICE").await.unwrap().unwrap();
        assert_eq!((a.account_id, a.username.as_str()), (id, "Alice"));
        assert_eq!(a.password, "5ebe2294ecd0e0f08eab7690d2a6ee69");
        // the client sends the delete PIN as md5 hex: this is md5("0000")
        assert_eq!(a.delete_password, "4a7d1ed414474e4033ac29ccb8653d9b");
        assert_eq!((a.gm_level, a.bank, a.banned, a.ex_storage), (0, 0, false, 0));
        assert!(db.get_account("bob").await.unwrap().is_none());

        let good = password_challenge(&md5_hex("secret"), 7, 9);
        assert!(db.check_password("alice", &good, 7, 9).await.unwrap());
        assert!(!db.check_password("alice", &good, 7, 10).await.unwrap());
        assert!(!db.check_password("bob", &good, 7, 9).await.unwrap());

        let mut a2 = a.clone();
        a2.bank = 500;
        a2.banned = true;
        a2.ex_storage = 3;
        a2.last_ip = Some("10.1.2.3".into());
        a2.mac_address = Some("1a2b3c4d5e6f".into());
        a2.player_names = Some("Ab'c\\,".repeat(20)); // quotes and >50 chars
        db.write_account_login(&a2).await.unwrap();
        let all = db.get_all_accounts().await.unwrap();
        assert_eq!(all.len(), 1);
        let b = &all[0];
        assert_eq!((b.bank, b.banned, b.ex_storage), (500, true, 3));
        assert_eq!(b.last_ip.as_deref(), Some("10.1.2.3"));
        assert_eq!(b.mac_address.as_deref(), Some("1a2b3c4d5e6f"));
        assert_eq!(b.player_names.as_deref().unwrap(), &"Ab'c\\,".repeat(20)[..50]);
        assert_eq!(b.quest_reset_time, a.quest_reset_time);
        assert!(b.last_login_time.is_some());

        // security: the map's logout write keeps a ban and a password set meanwhile
        let mut stale = a.clone();
        stale.bank = 7;
        sqlx::query("UPDATE login SET banned=1, password='x' WHERE account_id=$1").bind(i64::from(id)).execute(&db.pool).await.unwrap();
        write_account_map(&mut db.pool.acquire().await.unwrap(), &stale).await.unwrap();
        let b = db.get_account("alice").await.unwrap().unwrap();
        assert_eq!((b.bank, b.banned, b.password.as_str()), (7, true, "x"));

        // account_id order, also after a login rewrote the first row (heap order would move it last)
        let id2 = db.create_account("bob", "pw").await.unwrap();
        db.write_account_login(&a2).await.unwrap();
        let ids: Vec<u32> = db.get_all_accounts().await.unwrap().iter().map(|a| a.account_id).collect();
        assert_eq!(ids, [id, id2]);
        t.finish().await;
    }

    #[tokio::test]
    async fn chars_create_list_delete() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("chars").await;
        let db = &t.db;
        let acc = db.create_account("u", "p").await.unwrap();
        let inv = [1u8, 2, 3];
        let wh = [9u8; 57];
        let c1 = db.create_char(&new_char(acc, "Hero", 0), &inv, &wh).await.unwrap();
        let c2 = db.create_char(&new_char(acc, "Mage", 2), &[4], &[8u8; 57]).await.unwrap();
        assert!(db.char_name_exists("hero").await.unwrap());
        assert!(!db.char_name_exists("nobody").await.unwrap());
        let e = db.create_char(&new_char(acc, "HERO", 1), &inv, &wh).await.unwrap_err();
        // the variant session.rs maps to CREATE_NAME_CONFLICT
        assert!(matches!(&e, DbError::Sql(sqlx::Error::Database(d)) if d.is_unique_violation()), "{e}");

        // warehouse written once, by the first char
        let wdata: Vec<u8> = sqlx::query_scalar("SELECT data FROM warehouse WHERE account_id=$1")
            .bind(i64::from(acc))
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(wdata, wh);

        // initial values of a new char
        let r = sqlx::query("SELECT wig,job,lv,jlv1,jlv2x,jlv2t,jlv3,questremaining,dir,hp,max_hp,mp,max_mp,sp,max_sp,statspoint,skillpoint,gold,ep,eplogindate::text AS epl,x,y,str,mag,questresettime FROM \"char\" WHERE char_id=$1")
            .bind(i64::from(c1))
            .fetch_one(db.pool())
            .await
            .unwrap();
        let got: Vec<u32> = ["wig", "job", "lv", "jlv1", "jlv2x", "jlv2t", "jlv3", "questremaining", "dir", "hp", "max_hp", "mp", "max_mp", "sp", "max_sp", "statspoint", "skillpoint", "ep", "x", "y", "str", "mag"].iter().map(|c| int(&r, c).unwrap()).collect();
        assert_eq!(got, [255, 0, 1, 1, 1, 1, 0, 9, 0, 120, 120, 120, 220, 100, 100, 2, 3, 100, 128, 129, 8, 7]);
        assert_eq!(r.try_get::<i64, _>("gold").unwrap(), 0);
        // a DEM starts at EP 0 (the tutorial tops it up)
        let other = db.create_account("dem", "p").await.unwrap();
        let mut dem = new_char(other, "Demy", 0);
        dem.race = crate::global::PcRace::Dem as u8;
        let d = db.create_char(&dem, &inv, &wh).await.unwrap();
        let ep: i64 = sqlx::query_scalar("SELECT ep FROM \"char\" WHERE char_id=$1")
            .bind(i64::from(d))
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(ep, 0);
        assert_eq!(r.try_get::<String, _>("epl").unwrap(), "0001-01-01 00:00:00");
        assert_eq!(r.try_get::<NaiveDateTime, _>("questresettime").unwrap().to_string(), "2000-01-01 00:00:00");

        t.exec(&format!("UPDATE \"char\" SET job=117, ring=42, tailstyle=5 WHERE char_id={c2}")).await;
        let list = db.get_chars(acc).await.unwrap();
        assert_eq!(list.len(), 2);
        let (h, hinv) = &list[0];
        assert_eq!((h.char_id, h.name.as_str(), h.slot, h.race, h.gender, h.form), (c1, "Hero", 0, 1, 1, 0));
        assert_eq!((h.hair_style, h.hair_color, h.wig, h.face, h.map_id), (7, 60, 255, 3, 10023000));
        assert_eq!((h.level, h.job_level1, h.job_level2x, h.job_level2t, h.job_level3, h.quest_remaining), (1, 1, 1, 1, 0, 9));
        assert!(!h.rebirth);
        assert_eq!(hinv.as_deref(), Some(&inv[..]));
        let (m, minv) = &list[1];
        assert_eq!((m.slot, m.job, m.rebirth, m.ring_id, m.tail_style), (2, 117, true, 42, 5));
        assert_eq!(minv.as_deref(), Some(&[4u8][..]));
        assert_eq!(db.get_account_id(c2).await.unwrap(), acc);
        assert_eq!(db.get_account_id(9999).await.unwrap(), 0);

        // NULL slot: listed without ring and inventory
        t.exec(&format!("UPDATE \"char\" SET slot=NULL WHERE char_id={c2}")).await;
        let (m, minv) = db.get_chars(acc).await.unwrap().remove(1);
        assert_eq!((m.slot, m.ring_id, minv), (0, 0, None));

        // delete removes char/inventory/skill/cvar/friend and every per-char side row, keeps warehouse
        for sql in [
            "INSERT INTO skill(char_id,skills,jobbasic) VALUES ({c},'x',1)",
            "INSERT INTO skill(char_id,skills,jobbasic) VALUES ({c},'x',11)",
            "INSERT INTO cvar(char_id,\"values\") VALUES ({c},'x')",
            "INSERT INTO another_paper(char_id,paper_id) VALUES ({c},7)",
            "INSERT INTO stamp(char_id,stamp_id) VALUES ({c},1)",
            "INSERT INTO mobstates(char_id,mob_id) VALUES ({c},10000000)",
            "INSERT INTO navi(char_id,category_id,event_id,state,display_steps,finished_steps) VALUES ({c},1,5,1,3,2)",
            "INSERT INTO tamairelending(char_id) VALUES ({c})",
            "INSERT INTO tamairerental(char_id) VALUES ({c})",
            "INSERT INTO dualjob(char_id,series_id) VALUES ({c},1)",
            "INSERT INTO dualjob_skill(char_id,series_id,skill_id,skill_level) VALUES ({c},1,2,3)",
        ] {
            t.exec(&sql.replace("{c}", &c1.to_string())).await;
        }
        db.add_friend(c1, c2).await.unwrap();
        db.add_friend(c2, c1).await.unwrap();
        assert!(db.delete_char(c1).await.unwrap());
        assert!(!db.delete_char(c1).await.unwrap());
        for tbl in [
            "\"char\"", "inventory", "skill", "cvar", "another_paper", "stamp", "mobstates", "navi", "tamairelending",
            "tamairerental", "dualjob", "dualjob_skill",
        ] {
            assert_eq!(t.count(&format!("SELECT COUNT(*) FROM {tbl} WHERE char_id={c1}")).await, 0, "{tbl}");
        }
        assert_eq!(t.count("SELECT COUNT(*) FROM friend").await, 0);
        assert_eq!(t.count(&format!("SELECT COUNT(*) FROM warehouse WHERE account_id={acc}")).await, 1);
        assert_eq!(db.get_chars(acc).await.unwrap().len(), 1);
        t.finish().await;
    }

    #[tokio::test]
    async fn create_char_is_atomic() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("atomic").await;
        let db = &t.db;
        let c1 = db.create_char(&new_char(1, "A", 0), &[1], &[2]).await.unwrap();
        // the identity sequence hands out c1+1 next: make its inventory insert fail
        t.exec(&format!("INSERT INTO inventory(char_id,data) VALUES ({},'x')", c1 + 1)).await;
        assert!(db.create_char(&new_char(2, "B", 0), &[1], &[2]).await.is_err());
        assert!(!db.char_name_exists("B").await.unwrap(), "char row rolled back");
        assert_eq!(t.count("SELECT COUNT(*) FROM warehouse WHERE account_id=2").await, 0);
        t.finish().await;
    }

    #[tokio::test]
    async fn friends() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("friends").await;
        let db = &t.db;
        let a = db.create_char(&new_char(1, "A", 0), &[], &[]).await.unwrap();
        let b = db.create_char(&new_char(2, "B", 0), &[], &[]).await.unwrap();
        let c = db.create_char(&new_char(3, "C", 0), &[], &[]).await.unwrap();
        t.exec(&format!("UPDATE \"char\" SET job=13, lv=50, jlv1=40, jlv2x=20, jlv2t=10, jlv3=5 WHERE char_id={b}")).await;
        db.add_friend(a, b).await.unwrap();
        db.add_friend(a, b).await.unwrap(); // idempotent
        db.add_friend(a, 777).await.unwrap(); // dangling id: skipped by the list
        db.add_friend(c, a).await.unwrap();
        assert_eq!(t.count("SELECT COUNT(*) FROM friend").await, 3);
        assert!(db.is_friend(a, b).await.unwrap());
        assert!(!db.is_friend(b, a).await.unwrap());

        let l = db.get_friend_list(a).await.unwrap();
        assert_eq!(l.len(), 1);
        let f = &l[0];
        assert_eq!((f.char_id, f.name.as_str(), f.job, f.level, f.job_level1, f.job_level2x, f.job_level2t, f.job_level3), (b, "B", 13, 50, 40, 20, 10, 0));
        let l2 = db.get_friend_list2(b).await.unwrap();
        assert_eq!(l2.iter().map(|f| f.char_id).collect::<Vec<_>>(), [a]);
        let l2 = db.get_friend_list2(a).await.unwrap();
        assert_eq!((l2.len(), l2[0].char_id), (1, c));
        t.exec(&format!("UPDATE \"char\" SET jlv3=9 WHERE char_id={c}")).await;
        assert_eq!(db.get_friend_list2(a).await.unwrap()[0].job_level3, 9);

        // sorted by friend id, not by char heap order (an UPDATE moves the tuple)
        let d = db.create_char(&new_char(4, "D", 0), &[], &[]).await.unwrap();
        for x in [d, b, c] {
            db.add_friend(x, a).await.unwrap();
        }
        db.add_friend(a, d).await.unwrap();
        db.add_friend(a, c).await.unwrap();
        t.exec(&format!("UPDATE \"char\" SET lv=2 WHERE char_id IN ({b},{c})")).await;
        let ids = |l: Vec<FriendInfo>| l.iter().map(|f| f.char_id).collect::<Vec<_>>();
        assert_eq!(ids(db.get_friend_list(a).await.unwrap()), [b, c, d]);
        assert_eq!(ids(db.get_friend_list2(a).await.unwrap()), [b, c, d]);

        db.delete_friend(a, b).await.unwrap();
        assert!(!db.is_friend(a, b).await.unwrap());
        assert!(db.is_friend(c, a).await.unwrap());
        t.finish().await;
    }

    #[tokio::test]
    async fn ring_emblem() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("ring").await;
        let db = &t.db;
        let d = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap();
        t.exec("INSERT INTO ring(ring_id,name,emblem,emblem_date) VALUES (1,'r','\\x0102','2024-05-01 10:00:00')").await;
        t.exec("INSERT INTO ring(ring_id,name) VALUES (2,'no emblem')").await;
        t.exec("INSERT INTO ring(ring_id,name,emblem) VALUES (3,'no date','x')").await;
        let date = d("2024-05-01 10:00:00");
        let data: Vec<u8> = sqlx::query_scalar("SELECT emblem FROM ring WHERE ring_id=1").fetch_one(db.pool()).await.unwrap();
        assert_eq!(db.get_ring_emblem(1, d("2024-05-01 09:59:59")).await.unwrap(), RingEmblem::Changed { data, date });
        assert_eq!(db.get_ring_emblem(1, date).await.unwrap(), RingEmblem::UpToDate { date });
        assert_eq!(db.get_ring_emblem(1, d("2030-01-01 00:00:00")).await.unwrap(), RingEmblem::UpToDate { date });
        assert_eq!(db.get_ring_emblem(2, date).await.unwrap(), RingEmblem::None);
        assert!(matches!(db.get_ring_emblem(3, date).await, Err(DbError::BadRow(_))));
        assert_eq!(db.get_ring_emblem(99, date).await.unwrap(), RingEmblem::None);
        t.finish().await;
    }

    #[tokio::test]
    async fn gifts() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("gifts").await;
        let db = &t.db;
        let mut g = Gift { account_id: 5, sender: "GM's".into(), title: "hello".into(), ..Default::default() };
        g.items = vec![(100, 2), (0, 9), (200, 1)];
        let before = Utc::now().naive_utc().trunc_subsecs(0);
        let id1 = db.add_gift(&g).await.unwrap();
        // id-0 entry consumed slot 2
        assert_eq!(t.count(&format!("SELECT (itemid1*1000000+itemid2*1000+itemid3)::int8 FROM gifts WHERE giftid={id1}")).await, 100_000_200);
        assert_eq!(t.count(&format!("SELECT (count1*100+count2*10+count3)::int8 FROM gifts WHERE giftid={id1}")).await, 201);
        g.items = (1..=11).map(|i| (i, 1)).collect();
        assert!(matches!(db.add_gift(&g).await, Err(DbError::TooManyGiftItems(11))));
        t.exec("INSERT INTO gifts(a_id,mail_id,sender,title,postdate,itemid1,itemid2,itemid3,itemid4,itemid5,itemid6,itemid7,itemid8,itemid9,itemid10,count1,count2,count3,count4,count5,count6,count7,count8,count9,count10) VALUES (5,7,'s','old','2001-01-01 00:00:00',300,300,0,0,0,0,0,0,0,400,3,4,0,0,0,0,0,0,0,5)").await;
        t.exec("INSERT INTO gifts(a_id,sender,title,postdate,itemid1,itemid2,itemid3,itemid4,itemid5,itemid6,itemid7,itemid8,itemid9,itemid10,count1,count2,count3,count4,count5,count6,count7,count8,count9,count10) VALUES (6,'s','other','2001-01-01',1,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0)").await;

        let list = db.get_gifts(5).await.unwrap();
        assert_eq!(list.len(), 2);
        let n = &list[0]; // newest first
        assert_eq!((n.gift_id, n.mail_id, n.account_id, n.sender.as_str(), n.title.as_str()), (id1, 0, 5, "GM's", "hello"));
        assert_eq!(n.items, [(100, 2), (200, 1)]);
        assert!(n.post_date.unwrap() >= before && n.post_date.unwrap() <= Utc::now().naive_utc());
        let o = &list[1];
        assert_eq!((o.mail_id, o.title.as_str()), (7, "old"));
        assert_eq!(o.items, [(300, 3), (400, 5)]); // duplicate id: first wins
        assert!(db.get_gifts(99).await.unwrap().is_empty());
        // a count outside u16 written by another tool is a BadRow, not truncated
        t.exec("UPDATE gifts SET count1=70000 WHERE a_id=6").await;
        assert!(matches!(db.get_gifts(6).await, Err(DbError::BadRow(_))));
        t.finish().await;
    }

    #[tokio::test]
    async fn wrp_ranking() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("wrp").await;
        let db = &t.db;
        for (i, wrp) in [(0u32, 10i32), (1, -5), (2, 300)] {
            let id = db.create_char(&new_char(i, &format!("c{i}"), 0), &[], &[]).await.unwrap();
            t.exec(&format!("UPDATE \"char\" SET wrp={wrp}, jlv3={i}, job={} WHERE char_id={id}", 40 + i)).await;
        }
        let r = db.get_wrp_ranking().await.unwrap();
        assert_eq!(r.iter().map(|e| (e.name.as_str(), e.wrp, e.job_level3, e.job, e.level)).collect::<Vec<_>>(), [("c2", 300, 2, 42, 1), ("c0", 10, 0, 40, 1), ("c1", -5, 1, 41, 1)]);
        t.finish().await;
    }

    #[tokio::test]
    async fn tamaire_lendings() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("tamaire").await;
        let db = &t.db;
        let a = db.create_char(&new_char(1, "Lender", 0), &[], &[]).await.unwrap();
        let b = db.create_char(&new_char(2, "Other", 0), &[], &[]).await.unwrap();
        t.exec(&format!("INSERT INTO tamairelending VALUES ({a},1,30,'2025-01-02 03:04:05','hi',0,7,0,9)")).await;
        t.exec(&format!("INSERT INTO tamairelending(char_id,jobtype,baselv,comment) VALUES ({b},2,40,'yo')")).await;
        t.exec("INSERT INTO tamairelending(char_id,comment) VALUES (999,'orphan')").await;
        let l = db.get_tamaire_lendings().await.unwrap();
        assert_eq!(l.len(), 2, "rows are distinct and the orphan is skipped");
        let x = &l[0];
        assert_eq!((x.lender, x.lender_name.as_str(), x.job_type, x.base_level, x.comment.as_str()), (a, "Lender", 1, 30, "hi"));
        assert_eq!(x.post_due.unwrap().to_string(), "2025-01-02 03:04:05");
        assert_eq!(x.renters, [7, 9]);
        let y = &l[1];
        assert_eq!((y.lender, y.lender_name.as_str(), y.job_type, y.base_level, y.renters.len()), (b, "Other", 2, 40, 0));
        assert_eq!(y.post_due.unwrap().to_string(), "2000-01-01 00:00:00");
        t.finish().await;
    }

    fn is_unique_violation(e: &DbError) -> bool {
        matches!(e, DbError::Sql(sqlx::Error::Database(d)) if d.is_unique_violation())
    }

    #[tokio::test]
    async fn names_are_case_insensitive() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("ci").await;
        let db = &t.db;
        // login: lookup and password check of "Tester" find "tester"; "TESTER" is a duplicate
        let id = db.create_account("tester", "pw").await.unwrap();
        let a = db.get_account("Tester").await.unwrap().unwrap();
        assert_eq!((a.account_id, a.username.as_str()), (id, "tester"));
        assert!(db.check_password("TeStEr", &password_challenge(&md5_hex("pw"), 1, 2), 1, 2).await.unwrap());
        assert!(is_unique_violation(&db.create_account("TESTER", "x").await.unwrap_err()));
        // non-ASCII letters fold too (Unicode simple case mapping), other scripts are left alone
        db.create_account("Ärger", "x").await.unwrap();
        assert!(db.get_account("äRGER").await.unwrap().is_some());
        assert!(is_unique_violation(&db.create_account("ÄRGER", "x").await.unwrap_err()));
        db.create_account("あいう", "x").await.unwrap();
        db.create_account("アイウ", "x").await.unwrap(); // hiragana and katakana stay distinct
        // accents still count
        assert!(db.get_account("tëster").await.unwrap().is_none());

        // char names: exists and UNIQUE are case-insensitive, also across accounts
        db.create_char(&new_char(id, "Zed", 0), &[], &[]).await.unwrap();
        for n in ["zed", "ZED", "zEd"] {
            assert!(db.char_name_exists(n).await.unwrap(), "{n}");
            assert!(is_unique_violation(&db.create_char(&new_char(id + 1, n, 0), &[], &[]).await.unwrap_err()), "{n}");
        }
        // trailing spaces are ignored: same lookup, same unique key
        assert!(db.char_name_exists("zed  ").await.unwrap());
        assert!(is_unique_violation(&db.create_char(&new_char(id + 1, "Zed ", 0), &[], &[]).await.unwrap_err()));
        assert!(db.get_account("tester ").await.unwrap().is_some());
        assert!(!db.char_name_exists(" zed").await.unwrap()); // leading spaces still count
        assert_eq!(t.count("SELECT COUNT(*) FROM \"char\"").await, 1);
        t.finish().await;
    }

    #[tokio::test]
    async fn unsigned_round_trip_and_range() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let t = test_db("uint").await;
        let db = &t.db;
        // u32::MAX fits a u32 column and comes back unchanged
        let c = db.create_char(&new_char(u32::MAX, "Max", 255), &[], &[]).await.unwrap();
        t.exec(&format!("UPDATE \"char\" SET ring=4294967295, mapid=4294967295, hairstyle=65535, wig=65535 WHERE char_id={c}")).await;
        let (m, _) = db.get_chars(u32::MAX).await.unwrap().remove(0);
        assert_eq!((m.account_id, m.ring_id, m.map_id, m.hair_style, m.wig, m.slot), (u32::MAX, u32::MAX, u32::MAX, 65535, 65535, 255));
        assert_eq!(db.get_account_id(c).await.unwrap(), u32::MAX);
        // the domains refuse values outside the Rust type
        for bad in ["ring=4294967296", "ring=-1", "job=256", "hairstyle=65536", "slot=-1"] {
            let r = sqlx::query(sqlx::AssertSqlSafe(format!("UPDATE \"char\" SET {bad} WHERE char_id={c}"))).execute(db.pool()).await;
            assert!(r.is_err(), "{bad}");
        }
        // reading never truncates: an out-of-range value is a BadRow
        let r = sqlx::query("SELECT 300::int2 AS a, (-1)::int8 AS b, 70000::int4 AS c, NULL::int2 AS d").fetch_one(db.pool()).await.unwrap();
        assert!(matches!(int::<u8>(&r, "a"), Err(DbError::BadRow(_))));
        assert!(matches!(int::<u32>(&r, "b"), Err(DbError::BadRow(_))));
        assert!(matches!(int::<u16>(&r, "c"), Err(DbError::BadRow(_))));
        assert!(matches!(int::<u8>(&r, "d"), Err(DbError::BadRow(_))));
        assert_eq!(opt_int::<u8>(&r, "d").unwrap(), None);
        assert_eq!(int::<u32>(&r, "c").unwrap(), 70000);
        t.finish().await;
    }
}
