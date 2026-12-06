//! Bond / mentorship: master and pupil invites, answers, breaks and lists.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_lib::Packet;

use super::{find_client, in_script, me, social_mut};
use crate::HResult;
use crate::db_writer::DbJob;
use crate::ids::SessionId;
use crate::packets::social::bond as pk;
use crate::server::{Server, StepKind};
use crate::world::World;

/// Master-eligible: level 55+, reborn, or a third job level.
fn master_ok(p: &ActorPc) -> bool {
    p.level() >= 55 || p.rebirth() || p.job_level3() > 0
}

/// Pupil-eligible: below level 50, not reborn, no 2T/2X/third job level.
fn pupil_ok(p: &ActorPc) -> bool {
    p.level() < 50 && !p.rebirth() && p.job_level2t() == 0 && p.job_level2x() == 0 && p.job_level3() == 0
}

/// Loads the bond fields from the PC's `c_int` vars.
pub fn load_bond_data(pc: &mut ActorPc) {
    pc.master = pc.c_int["BondMaster"] as u32;
    pc.pupilins =
        (0..3).map(|i| pc.c_int[format!("BondPupilin{i}").as_str()] as u32).filter(|&id| id != 0).collect();
    pc.bond_teaching_point = pc.c_int["BondTeachingPoint"];
    pc.bond_achievement_point = pc.c_int["BondAchievementPoint"];
    pc.bond_first_reward = pc.c_int["BondFirstReward"] != 0;
    recalc_pupilin_limit(pc);
}

/// Stores the bond fields into the PC's `c_int` vars (memory only; the character save persists them).
fn save_bond_data(pc: &mut ActorPc) {
    pc.c_int["BondMaster"] = pc.master as i32;
    for i in 0..3 {
        pc.c_int[format!("BondPupilin{i}").as_str()] = pc.pupilins.get(i).map_or(0, |&id| id as i32);
    }
    pc.c_int["BondTeachingPoint"] = pc.bond_teaching_point;
    pc.c_int["BondAchievementPoint"] = pc.bond_achievement_point;
    pc.c_int["BondFirstReward"] = i32::from(pc.bond_first_reward);
}

/// Pupil limit from achievement points: 3 at 240000, 2 at 4800, else 1.
pub fn recalc_pupilin_limit(pc: &mut ActorPc) {
    pc.pupilin_limit = match pc.bond_achievement_point {
        p if p >= 240_000 => 3,
        p if p >= 4800 => 2,
        _ => 1,
    };
}

fn busy(w: &World, s: SessionId) -> bool {
    in_script(w, s) || w.sessions.get(&s).is_some_and(|x| x.social.trade.trading)
}

/// Handles a master's invite of a pupil (0x1FE0).
pub fn on_bond_request_from_master(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let pupil = CharId(p.get_u32_at(2)?);
    let (k, c) = me(w, sid)?;
    let m = w.pc(k)?;
    let target = find_client(w, pupil);
    let result = match target.map(|(s, k)| (s, w.pc(k))) {
        None => -2,
        Some((_, Err(_))) => -2,
        Some((ts, Ok(t))) => {
            let pending = w.sessions.get(&ts).map_or(0, |s| s.social.bond_pending_master);
            if !t.can_mentor {
                -10
            } else if busy(w, ts) {
                -9
            } else if m.pupilins.len() >= usize::from(m.pupilin_limit) {
                -7
            } else if !master_ok(m) || !pupil_ok(t) {
                -6
            } else if t.master != 0 || pending != 0 {
                -5
            } else if m.pupilins.contains(&pupil.0) {
                -3
            } else {
                -11
            }
        }
    };
    if result == -11
        && let Some((ts, _)) = target
    {
        w.send(ts, pk::invite_to_pupilin(c.0));
        if let Some(s) = social_mut(w, sid) {
            (s.bond_pending_pupil, s.bond_invited_by_pupil) = (pupil.0, false);
        }
        if let Some(s) = social_mut(w, ts) {
            (s.bond_pending_master, s.bond_invited_by_master) = (c.0, true);
        }
    }
    w.send(sid, pk::invite_master_result(result));
    Ok(())
}

/// Handles a pupil's request to a master (0x1FE4).
pub fn on_bond_request_from_pupilin(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let master = CharId(p.get_u32_at(2)?);
    let (k, c) = me(w, sid)?;
    let me_pc = w.pc(k)?;
    let my_pending = w.session(sid)?.social.bond_pending_master;
    let target = find_client(w, master);
    let mut name = None;
    let result = match target.map(|(s, k)| (s, w.pc(k))) {
        None | Some((_, Err(_))) => -2,
        Some((ts, Ok(m))) => {
            name = Some(m.name.clone());
            let pending = w.sessions.get(&ts).map_or(0, |s| s.social.bond_pending_pupil);
            if !m.can_mentor {
                -10
            } else if busy(w, ts) {
                -9
            } else if !pupil_ok(me_pc) || !master_ok(m) {
                -6
            } else if m.pupilins.len() >= usize::from(m.pupilin_limit) {
                -7
            } else if me_pc.master != 0 || my_pending != 0 {
                -3
            } else if pending != 0 {
                -5
            } else {
                -11
            }
        }
    };
    if result == -11
        && let Some((ts, _)) = target
    {
        w.send(ts, pk::invite_to_master(c.0));
        if let Some(s) = social_mut(w, sid) {
            (s.bond_pending_master, s.bond_invited_by_master) = (master.0, false);
        }
        if let Some(s) = social_mut(w, ts) {
            (s.bond_pending_pupil, s.bond_invited_by_pupil) = (c.0, true);
        }
    }
    w.send(sid, pk::invite_pupilin_result(result, name.as_deref()));
    Ok(())
}

/// Parses a bond request answer: (rejected, id).
pub fn parse_answer(p: &mut Packet) -> Result<(bool, u32), lumeris_lib::PacketError> {
    Ok((p.get_u8_at(2)? == 1, p.get_u32_at(3)?))
}

/// Handles the pupil's answer to a master's invite (0x1FE3: self = pupil, id = master).
pub fn on_bond_pupilin_answer(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (rejected, id) = parse_answer(p)?;
    // security: only an answer to a pending invite from that master counts, so a crafted answer cannot force a bond
    let s = &w.session(sid)?.social;
    if s.bond_pending_master != id || !s.bond_invited_by_master {
        return Ok(());
    }
    let (_, c) = me(w, sid)?;
    let m = find_client(w, CharId(id));
    let r = resolve_bond(w, rejected, CharId(id), c);
    if let Some((ms, _)) = m {
        w.send(ms, pk::invite_master_result(r));
    }
    Ok(())
}

/// Handles the master's answer to a pupil's request (0x1FE7: self = master, id = pupil).
pub fn on_bond_master_answer(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (rejected, id) = parse_answer(p)?;
    // security: only an answer to a pending request from that pupil counts, so a crafted answer cannot force a bond
    let s = &w.session(sid)?.social;
    if s.bond_pending_pupil != id || !s.bond_invited_by_pupil {
        return Ok(());
    }
    let (_, c) = me(w, sid)?;
    let r = resolve_bond(w, rejected, c, CharId(id));
    if let Some((ps, pk_)) = find_client(w, CharId(id)) {
        // intentional: the client is sent the recipient's own name
        let name = w.pc(pk_)?.name.clone();
        w.send(ps, pk::invite_pupilin_result(r, Some(&name)));
    }
    Ok(())
}

/// Clears both pending invites, re-checks eligibility and forms the bond; returns the result code (0 = bonded).
fn resolve_bond(w: &mut World, rejected: bool, master: CharId, pupil: CharId) -> i32 {
    let (m, p) = (find_client(w, master), find_client(w, pupil));
    for (s, pending_pupil) in [(m, true), (p, false)] {
        if let Some(x) = s.and_then(|(s, _)| social_mut(w, s)) {
            if pending_pupil {
                (x.bond_pending_pupil, x.bond_invited_by_pupil) = (0, false);
            } else {
                (x.bond_pending_master, x.bond_invited_by_master) = (0, false);
            }
        }
    }
    let (Some((ms, mk)), Some((ps, pk_))) = (m, p) else { return -2 };
    if rejected {
        return -4;
    }
    let (Ok(mp), Ok(pp)) = (w.pc(mk), w.pc(pk_)) else { return -2 };
    let r = if !mp.can_mentor || !pp.can_mentor {
        -10
    } else if !master_ok(mp) || !pupil_ok(pp) {
        -6
    } else if mp.pupilins.len() >= usize::from(mp.pupilin_limit) {
        -7
    } else if pp.master != 0 {
        -3
    } else {
        0
    };
    if r != 0 {
        return r;
    }
    if let Ok(pp) = w.pc_mut(pk_) {
        pp.master = master.0;
        save_bond_data(pp);
    }
    if let Ok(mp) = w.pc_mut(mk) {
        if !mp.pupilins.contains(&pupil.0) {
            mp.pupilins.push(pupil.0);
        }
        save_bond_data(mp);
    }
    send_bond_list(w, ms);
    send_bond_list(w, ps);
    0
}

/// Removes `other` from `pc`'s bond (pupil list and/or master); true if anything changed.
fn unbond(pc: &mut ActorPc, other: u32) -> bool {
    let n = pc.pupilins.len();
    pc.pupilins.retain(|&id| id != other);
    let mut changed = pc.pupilins.len() != n;
    if pc.master == other {
        pc.master = 0;
        changed = true;
    }
    if changed {
        save_bond_data(pc);
    }
    changed
}

/// Handles a bond break (0x1FE8).
pub fn on_bond_break(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        srv.step(StepKind::Packet(0x1FE8), |w| {
            let _ = bond_break(w, sid, &mut Packet::from_data(data));
        });
    })
}

/// The step of 0x1FE8; an offline target is edited through a queued `update_cvar`.
pub fn bond_break(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let target = p.get_u32_at(2)?;
    let (k, c) = me(w, sid)?;
    let changed = unbond(w.pc_mut(k)?, target);
    if changed {
        crate::combat::additions::remove(w, k, "MasterProtection");
    }
    w.send(sid, pk::break_result(if changed { 0 } else { -1 }));
    send_bond_list(w, sid);
    match find_client(w, CharId(target)) {
        Some((ts, tk)) => {
            if unbond(w.pc_mut(tk)?, c.0) {
                crate::combat::additions::remove(w, tk, "MasterProtection");
                w.send(ts, pk::break_result(0));
                send_bond_list(w, ts);
            }
        }
        // only the bond vars of the offline character are touched, never the whole character
        None => w.db.push(DbJob::Write {
            name: "bond_break_offline",
            run: Box::new(move |db| {
                Box::pin(async move {
                    db.update_cvar(target, |v| {
                        for key in ["BondMaster", "BondPupilin0", "BondPupilin1", "BondPupilin2"] {
                            if let Some(x) = v.ints.get_mut(key).filter(|x| **x == c.0 as i32) {
                                *x = 0;
                            }
                        }
                    })
                    .await
                })
            }),
        }),
    }
    Ok(())
}

/// Sends the bond points and the pupil limit.
pub fn send_bond_points(w: &mut World, s: SessionId) {
    let Some(b) = w.session_pc(s).ok().and_then(|k| w.pc(k).ok()).map(|p| {
        pk::points(p.bond_teaching_point, p.bond_achievement_point, p.pupilin_limit)
    }) else {
        return;
    };
    w.send(s, b);
}

/// Sends the master and the three pupil rows. Offline names are read through `w.spawn.db_then`.
pub fn send_bond_list(w: &mut World, s: SessionId) {
    let Ok(k) = w.session_pc(s) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let ids: Vec<u32> = std::iter::once(pc.master).chain((0..3).map(|i| pc.pupilins.get(i).copied().unwrap_or(0))).collect();
    let mut names: Vec<Option<String>> = ids
        .iter()
        .map(|&id| (id == 0).then(String::new).or_else(|| Some(find_client(w, CharId(id))?.1).and_then(|k| w.pc(k).ok()).map(|p| p.name.clone())))
        .collect();
    let missing: Vec<(usize, u32)> = names.iter().enumerate().filter(|(_, n)| n.is_none()).map(|(i, _)| (i, ids[i])).collect();
    if missing.is_empty() {
        return send_bond_rows(w, s, k, &ids, names.into_iter().map(Option::unwrap_or_default).collect());
    }
    w.spawn.db_then(
        move |db| {
            Box::pin(async move {
                let mut out = Vec::new();
                for (i, id) in missing {
                    out.push((i, db.get_char_name(id).await.ok().flatten().unwrap_or_default()));
                }
                out
            })
        },
        move |w, got| {
            for (i, n) in got {
                names[i] = Some(n);
            }
            if w.session_pc(s).ok() == Some(k) {
                send_bond_rows(w, s, k, &ids, names.into_iter().map(Option::unwrap_or_default).collect());
            }
        },
    );
}

fn send_bond_rows(w: &mut World, s: SessionId, _k: ActorKey, ids: &[u32], names: Vec<String>) {
    for (i, (&id, name)) in ids.iter().zip(names).enumerate() {
        w.send(s, pk::info_index(id, i as u8));
        if id != 0 {
            w.send(s, pk::info(id, &name));
        }
    }
    send_bond_points(w, s);
}

/// Grants a master with pupils skill 10501 Lv1 (not saved); removes it otherwise.
pub fn update_master_skill(w: &mut World, s: SessionId) {
    let Ok(k) = w.session_pc(s) else { return };
    let Ok(pc) = w.pc_mut(k) else { return };
    if master_ok(pc) && !pc.pupilins.is_empty() {
        if !pc.skills.contains_key(&10501)
            && let Some(mut sk) = lumeris_db::gd().skills.get_skill(10501, 1)
        {
            sk.no_save = true;
            pc.skills.insert(10501, sk);
        }
    } else {
        pc.skills.remove(&10501);
    }
}
