//! Party, ring, BBS and gift queries, each write in one transaction.

use chrono::{NaiveDateTime, SubsecRound, Utc};
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::{Db, DbError, Result, conv, int, opt_int};
use crate::bitmask::BitMask;
use crate::global::PcJob;
use crate::ids::{CharId, PartyId, RingId};
use crate::social::{Mail, MemberRef, NO_SLOT, Party, Post, Ring, RingElection, RingFameTable};

/// Over-long names are truncated to the column width; PostgreSQL would reject the row otherwise.
fn cut(s: &str, width: usize) -> String {
    s.chars().take(width).collect()
}

fn now_utc() -> NaiveDateTime {
    Utc::now().naive_utc().trunc_subsecs(0)
}

/// A member's char id, name and job, read from a join with `char`.
fn member(r: &PgRow) -> Result<MemberRef> {
    Ok(MemberRef {
        char_id: CharId(int(r, "char_id")?),
        name: r.try_get("name")?,
        job: PcJob(u16::from(int::<u8>(r, "job")?)),
    })
}

impl Db {
    /// Creates the party row plus the leader as first member; sets `party.id`.
    pub async fn new_party(&self, party: &mut Party) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        let id: i64 = sqlx::query_scalar("INSERT INTO party(name,leader) VALUES ($1,$2) RETURNING party_id")
            .bind(cut(&party.name, 30))
            .bind(i64::from(party.leader.0))
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO partymember(party_id,char_id) VALUES ($1,$2)")
            .bind(id)
            .bind(i64::from(party.leader.0))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        party.id = PartyId(conv(id, "party_id")?);
        Ok(())
    }

    /// Saves a party: one DELETE of its members plus one insert per member in slot order.
    pub async fn save_party(&self, party: &Party) -> Result<()> {
        let id = i64::from(party.id.0);
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE party SET name=$1,leader=$2 WHERE party_id=$3")
            .bind(cut(&party.name, 30))
            .bind(i64::from(party.leader.0))
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM partymember WHERE party_id=$1").bind(id).execute(&mut *tx).await?;
        for m in party.members.values() {
            sqlx::query("INSERT INTO partymember(party_id,char_id) VALUES ($1,$2)")
                .bind(id)
                .bind(i64::from(m.char_id.0))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Loads a party with its leader set, so a party survives a restart. Members whose char still exists take
    /// slots 0.. in `partymember.index` order; `None` when the leader is not among them.
    pub async fn get_party(&self, id: PartyId) -> Result<Option<Party>> {
        let pid = i64::from(id.0);
        let Some(r) =
            sqlx::query("SELECT name,leader FROM party WHERE party_id=$1").bind(pid).fetch_optional(&self.pool).await?
        else {
            return Ok(None);
        };
        let mut party = Party { id, name: r.try_get("name")?, leader: CharId(int(&r, "leader")?), ..Party::default() };
        let rows = sqlx::query(
            "SELECT m.char_id,c.name,c.job FROM partymember m JOIN \"char\" c ON c.char_id=m.char_id \
             WHERE m.party_id=$1 ORDER BY m.index",
        )
        .bind(pid)
        .fetch_all(&self.pool)
        .await?;
        for r in &rows {
            if party.new_member(member(r)?) == NO_SLOT {
                break;
            }
        }
        Ok(party.is_member(party.leader).then_some(party))
    }

    /// Deletes a party and its members.
    pub async fn delete_party(&self, id: PartyId) -> Result<()> {
        let id = i64::from(id.0);
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM party WHERE party_id=$1").bind(id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM partymember WHERE party_id=$1").bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Creates a ring with leader 0. Returns false when the name is taken case-insensitively; the unique
    /// index decides, so two concurrent creates of the same name cannot both succeed.
    pub async fn new_ring(&self, ring: &mut Ring) -> Result<bool> {
        let id: Option<i64> = sqlx::query_scalar(
            "INSERT INTO ring(leader,name) VALUES (0,$1) ON CONFLICT (ci(name)) DO NOTHING RETURNING ring_id",
        )
        .bind(cut(&ring.name, 50))
        .fetch_optional(&self.pool)
        .await?;
        let Some(id) = id else { return Ok(false) };
        ring.id = RingId(conv(id, "ring_id")?);
        Ok(true)
    }

    /// Saves a ring; members in key order, the key kept in `slot`.
    pub async fn save_ring(&self, ring: &Ring, save_members: bool) -> Result<()> {
        let id = i64::from(ring.id.0);
        let mut tx = self.pool.begin().await?;
        let e = ring.election.as_ref();
        sqlx::query(
            "UPDATE ring SET leader=$1,name=$2,fame=$3,ff_id=$4,candidate=$5,vote_end=$6 WHERE ring_id=$7",
        )
        .bind(i64::from(ring.leader.0))
        .bind(cut(&ring.name, 50))
        .bind(i64::from(ring.fame))
        .bind(i64::from(ring.ff_id))
        .bind(i64::from(e.map_or(0, |e| e.candidate.0)))
        .bind(e.map(|e| e.ends))
        .bind(id)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM ringvote WHERE ring_id=$1").bind(id).execute(&mut *tx).await?;
        for c in e.iter().flat_map(|e| &e.votes) {
            sqlx::query("INSERT INTO ringvote(ring_id,char_id) VALUES ($1,$2)")
                .bind(id)
                .bind(i64::from(c.0))
                .execute(&mut *tx)
                .await?;
        }
        if save_members {
            sqlx::query("DELETE FROM ringmember WHERE ring_id=$1").bind(id).execute(&mut *tx).await?;
            for (&k, m) in &ring.members {
                let slot =
                    u8::try_from(k).map_err(|_| DbError::BadRow(format!("ring {}: member key {k}", ring.id.0)))?;
                // the i32 rights mask is stored bit-for-bit in an unsigned column
                let right = ring.rights.get(&k).map_or(0, |b| b.value) as u32;
                sqlx::query("INSERT INTO ringmember(ring_id,char_id,\"right\",slot) VALUES ($1,$2,$3,$4)")
                    .bind(id)
                    .bind(i64::from(m.char_id.0))
                    .bind(i64::from(right))
                    .bind(i16::from(slot))
                    .execute(&mut *tx)
                    .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }

    /// Loads a ring: members whose char still exists are re-seated with `new_member`
    /// (keys 8, 9, … capped by the fame table), leader first, then by `slot`. Seating the leader first means the
    /// leader always has a seat in `members`, even when the ring is full. `None` when the leader's char is gone.
    pub async fn get_ring(&self, id: RingId, fame: &RingFameTable) -> Result<Option<Ring>> {
        let rid = i64::from(id.0);
        let Some(r) = sqlx::query("SELECT leader,name,fame,ff_id,candidate,vote_end FROM ring WHERE ring_id=$1")
            .bind(rid)
            .fetch_optional(&self.pool)
            .await?
        else {
            return Ok(None);
        };
        let mut ring = Ring {
            id,
            name: r.try_get("name")?,
            leader: CharId(int(&r, "leader")?),
            fame: int(&r, "fame")?,
            ff_id: opt_int(&r, "ff_id")?.unwrap_or(0),
            ..Ring::default()
        };
        let candidate = CharId(int(&r, "candidate")?);
        let ends: Option<NaiveDateTime> = r.try_get("vote_end")?;
        if let (true, Some(ends)) = (candidate.0 != 0, ends) {
            let votes: Vec<i64> = sqlx::query_scalar("SELECT char_id FROM ringvote WHERE ring_id=$1")
                .bind(rid)
                .fetch_all(&self.pool)
                .await?;
            let votes = votes.into_iter().map(|v| conv(v, "ringvote.char_id").map(CharId)).collect::<Result<_>>()?;
            ring.election = Some(RingElection { candidate, ends, votes });
        }
        let rows = sqlx::query(
            "SELECT m.char_id,m.\"right\",c.name,c.job FROM ringmember m JOIN \"char\" c ON c.char_id=m.char_id \
             WHERE m.ring_id=$1 ORDER BY m.char_id=$2 DESC, m.slot, m.char_id",
        )
        .bind(rid)
        .bind(i64::from(ring.leader.0))
        .fetch_all(&self.pool)
        .await?;
        for r in &rows {
            let key = ring.new_member(member(r)?, fame);
            if key < 0 {
                break;
            }
            ring.rights.insert(key, BitMask::new(int::<u32>(r, "right")? as i32));
        }
        Ok(ring.is_member(ring.leader).then_some(ring))
    }

    /// Deletes a ring and its members.
    pub async fn delete_ring(&self, id: RingId) -> Result<()> {
        let id = i64::from(id.0);
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM ring WHERE ring_id=$1").bind(id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM ringmember WHERE ring_id=$1").bind(id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM ringvote WHERE ring_id=$1").bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Stores a new ring emblem: `emblem_date` is naive UTC, which login's `get_ring_emblem`
    /// compares against. The map handler caps the client-supplied size before calling this.
    pub async fn ring_emblem_update(&self, id: RingId, emblem: &[u8]) -> Result<()> {
        sqlx::query("UPDATE ring SET emblem=$1,emblem_date=$2 WHERE ring_id=$3")
            .bind(emblem)
            .bind(now_utc())
            .bind(i64::from(id.0))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// One BBS page: 5 posts per page, newest first. `page <= 0` (a client value) returns an empty page.
    /// `postid` breaks same-second ties.
    pub async fn get_bbs_page(&self, bbs_id: u32, page: i32) -> Result<Vec<Post>> {
        if page <= 0 {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(
            "SELECT postdate,name,title,content FROM bbs WHERE bbsid=$1 ORDER BY postdate DESC, postid DESC \
             LIMIT 5 OFFSET $2",
        )
        .bind(i64::from(bbs_id))
        .bind((i64::from(page) - 1) * 5)
        .fetch_all(&self.pool)
        .await?;
        rows.iter()
            .map(|r| {
                Ok(Post {
                    date: r.try_get("postdate")?,
                    name: r.try_get("name")?,
                    title: r.try_get("title")?,
                    content: r.try_get("content")?,
                })
            })
            .collect()
    }

    /// Adds a BBS post dated UTC now. False when a value exceeds its column (name 30,
    /// title/content 256 chars); the post handler then refunds the fee.
    pub async fn bbs_new_post(
        &self,
        char_id: CharId,
        name: &str,
        bbs_id: u32,
        title: &str,
        content: &str,
    ) -> Result<bool> {
        let len = |s: &str| s.chars().count();
        if len(name) > 30 || len(title) > 256 || len(content) > 256 {
            return Ok(false);
        }
        sqlx::query("INSERT INTO bbs(bbsid,postdate,charid,name,title,content) VALUES ($1,$2,$3,$4,$5,$6)")
            .bind(i64::from(bbs_id))
            .bind(now_utc())
            .bind(i64::from(char_id.0))
            .bind(name)
            .bind(title)
            .bind(content)
            .execute(&self.pool)
            .await?;
        Ok(true)
    }

    /// Mail list: always empty. Nothing ever inserts into `mails`.
    pub fn get_mail(&self, _char_id: CharId) -> Vec<Mail> {
        Vec::new()
    }

    /// Deletes one gift by `giftid` (`mail_id` is always 0, so it cannot identify a gift). Returns whether a row
    /// was deleted.
    pub async fn delete_gift(&self, gift_id: u32) -> Result<bool> {
        let Ok(id) = i32::try_from(gift_id) else {
            return Ok(false);
        };
        let n = sqlx::query("DELETE FROM gifts WHERE giftid=$1").bind(id).execute(&self.pool).await?;
        Ok(n.rows_affected() > 0)
    }
}
