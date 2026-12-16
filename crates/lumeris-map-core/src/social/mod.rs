//! Chat, party, ring, trade, community, bond, protect, team, tamaire, player shop, WRP.

use std::collections::{BTreeMap, HashMap};

use lumeris_db::actor::ActorPc;
use lumeris_db::ids::{ActorKey, CharId, PartyId, RingId};
use lumeris_db::model::WrpEntry;
use lumeris_db::social::{PProtect, Party, Ring, Team};

use crate::HResult;
use crate::ids::SessionId;
use crate::world::World;

pub mod bond;
pub mod chat;
pub mod community;
pub mod party;
pub mod pprotect;
pub mod ring;
pub mod shop;
pub mod tamaire;
pub mod team;
pub mod trade;
pub mod wrp;

/// Per-session social state. The player shop switch and title live in `PcSession` (the PC info packet reads
/// them); an NPC trade waits in the script's `Pending::Trade` slot.
#[derive(Debug, Default)]
pub struct SocialSession {
    /// The other side of a pending party invite or application
    pub party_partner: Option<CharId>,
    /// The other side of a pending ring invite
    pub ring_partner: Option<CharId>,
    /// The other side of a pending team request
    pub team_partner: Option<CharId>,
    pub trade: trade::TradeState,
    /// The pending master (on the pupil), 0 = none
    pub bond_pending_master: u32,
    /// The pending pupil (on the master), 0 = none
    pub bond_pending_pupil: u32,
    /// a master invited this side as pupil, so only it may answer 0x1FE3 (security: the inviter cannot answer)
    pub bond_invited_by_master: bool,
    /// a pupil asked this side to be master, so only it may answer 0x1FE7 (security: the asker cannot answer)
    pub bond_invited_by_pupil: bool,
    /// The pprotect room this session is in
    pub pprotect: Option<u32>,
    /// Char id whose equipment list is open here (security: the open/close notices are sent once per view)
    pub equip_view: Option<u32>,
    pub bbs: community::BbsCtx,
    /// The login-time steps (`on_login`) ran.
    pub logged_in: bool,
}

/// World-wide social state: parties, rings, teams, pprotect rooms, recruitments and the WRP ranking.
#[derive(Debug, Default)]
pub struct SocialWorld {
    pub parties: HashMap<PartyId, Party>,
    pub rings: HashMap<RingId, Ring>,
    /// keyed by the leader's `CharId`
    pub teams: HashMap<CharId, Team>,
    pub pprotects: BTreeMap<u32, PProtect>,
    /// insertion order (client-visible list order)
    pub pprotect_order: Vec<u32>,
    /// The next pprotect room id, starts at 1
    pub pprotect_now_id: u32,
    pub recruits: Vec<community::Recruitment>,
    pub wrp_ranking: Option<Vec<WrpEntry>>,
    pub wrp_loading: bool,
    /// Lenders with a tamaire rental request in flight (`tamaire`).
    pub tamaire_busy: std::collections::HashSet<u32>,
    /// Master handovers offered at the ring manager: the member asked and when the offer lapses.
    pub ring_leader_offers: HashMap<RingId, (CharId, chrono::NaiveDateTime)>,
}

/// The online session (any map) of char `c` and its PC.
pub fn find_client(w: &World, c: CharId) -> Option<(SessionId, ActorKey)> {
    let k = *w.pc_by_char.get(&c)?;
    let sid = w.session_of(k).filter(|s| w.sessions.contains_key(s))?;
    Some((sid, k))
}

/// Actor `actor` on the session's map, PCs only.
pub fn pc_on_my_map(w: &World, sid: SessionId, actor: u32) -> Option<ActorKey> {
    let map = w.pc(w.session_pc(sid).ok()?).ok()?.map_id;
    let k = w.maps.get(&map)?.get_actor(lumeris_db::ids::ActorId(actor))?;
    w.pc(k).is_ok().then_some(k)
}

/// The session's PC key and char id.
pub fn me(w: &World, sid: SessionId) -> Result<(ActorKey, CharId), crate::HErr> {
    let k = w.session_pc(sid)?;
    Ok((k, w.pc(k)?.char_id))
}

/// The session's GM level (0 without an account).
pub fn gm_level(w: &World, sid: SessionId) -> u8 {
    w.sessions.get(&sid).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level)
}

/// Whether the session has a dialog run.
pub fn in_script(w: &World, sid: SessionId) -> bool {
    w.sessions.get(&sid).is_some_and(|s| s.script.dialog.is_some())
}

pub fn social_mut(w: &mut World, sid: SessionId) -> Option<&mut SocialSession> {
    w.sessions.get_mut(&sid).map(|s| &mut s.social)
}

/// A party/ring member reference of a PC.
pub fn member_ref(pc: &ActorPc) -> lumeris_db::social::MemberRef {
    lumeris_db::social::MemberRef { char_id: pc.char_id, name: pc.name.clone(), job: pc.job }
}

/// Social cleanup on disconnect: board, recruitment, party and ring offline notices, trade, pprotect room and team.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    if let Some(s) = social_mut(w, sid) {
        s.bbs.open = false;
    }
    let Ok((_, c)) = me(w, sid) else { return Ok(()) };
    community::delete_recruitment(w, c);
    party::player_offline(w, c);
    ring::player_offline(w, c);
    // an open trade, pprotect room and team are cleaned up at logout too
    trade::on_logout(w, sid);
    pprotect::out(w, sid);
    team::on_logout(w, c);
    Ok(())
}

/// Social steps after a map load: bond list, party and ring info, member positions.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    if me(w, sid).is_err() {
        return Ok(());
    }
    let (k, c) = me(w, sid)?;
    bond::send_bond_list(w, sid);
    party::send_party_info(w, sid);
    ring::send_ring_info(w, sid, ring::RingInfoReason::None);
    party::update_member_position(w, c);
    if crate::content::dungeon::is_dungeon(w, w.pc(k)?.map_id) {
        party::update_member_dungeon_position(w, c);
    }
    Ok(())
}

/// Social steps at login: `load_bond_data`, the party and the ring with their online notices. A party or ring not
/// cached yet is read without the lock and joined in the continuation. Called once by `enter_world`.
pub fn on_login(w: &mut World, sid: SessionId) -> HResult {
    if social_mut(w, sid).is_none_or(|s| std::mem::replace(&mut s.logged_in, true)) {
        return Ok(());
    }
    let (k, c) = me(w, sid)?;
    bond::load_bond_data(w.pc_mut(k)?);
    if w.social.wrp_ranking.is_none() {
        wrp::update_ranking(w);
    }
    party::get_party(w, sid, c);
    ring::get_ring(w, sid, c);
    Ok(())
}
