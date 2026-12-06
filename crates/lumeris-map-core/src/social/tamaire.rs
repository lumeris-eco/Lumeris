//! Tamaire rental: renting a lender's stats bonus for two days, the rental info and termination.

use std::sync::Arc;

use chrono::{Duration, Local, NaiveDateTime};
use futures::future::BoxFuture;
use lumeris_db::econ::tamaire::{TamaireBonus, TamaireRental};
use lumeris_db::persist::{TamaireLendingRow, TamaireRentalRow};
use lumeris_lib::Packet;

use super::me;
use crate::HResult;
use crate::db_writer::DbJob;
use crate::ids::SessionId;
use crate::packets::social::tamaire as pk;
use crate::server::{Server, StepKind};
use crate::world::World;

fn epoch_secs(t: NaiveDateTime) -> i32 {
    // intentional: the local wall clock is read as if it were UTC
    t.and_utc().timestamp() as i32
}

fn row(r: &TamaireRental) -> TamaireRentalRow {
    TamaireRentalRow {
        char_id: r.renter,
        rentdue: r.rent_due,
        currentlender: r.current_lender,
        lastlender: r.last_lender,
    }
}

fn save_rental(w: &World, r: &TamaireRental) {
    let r = row(r);
    w.db.push(DbJob::Write {
        name: "save_tamaire_rental",
        run: Box::new(move |db| {
            let r = r.clone();
            Box::pin(async move { db.save_tamaire_rental(&r).await })
        }),
    });
}

/// The rental bonus: the status row of `level` and the lender's job type, scaled by the level-gap factor. `None` =
/// no status row.
fn bonus(level: u8, l: &TamaireLendingRow) -> Option<TamaireBonus> {
    let f = pk::calc_factor(i32::from(l.baselv) - i32::from(level));
    let s = lumeris_db::gd().econ.tamaire_status.get(level, l.jobtype)?;
    let m = |x: i32| (x as f32 * f) as i16;
    Some(TamaireBonus {
        hp: m(s.hp),
        sp: m(s.sp),
        mp: m(s.mp),
        atk_min: m(s.atk_min),
        atk_max: m(s.atk_max),
        matk_min: m(s.matk_min),
        matk_max: m(s.matk_max),
        def: m(s.def),
        mdef: m(s.mdef),
        hit_melee: m(s.hit_melee),
        hit_range: m(s.hit_range),
        avoid_melee: m(s.avoid_melee),
        avoid_range: m(s.avoid_range),
        aspd: m(s.aspd),
        cspd: m(s.cspd),
    })
}

/// Handles a rental request (0x22B2). The writes go through the DB writer (FIFO with `terminate`), the lending
/// read-modify-write inside its job, so two renters of one lender cannot overwrite each other.
pub fn on_tamaire_rental_request(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let Ok(lender) = Packet::from_data(data).get_u32_at(2) else { return };
        let op = StepKind::Packet(0x22B2);
        let Some((c, level, rental, dbq)) = srv.step(op.clone(), |w| {
            let (k, c) = me(w, sid).ok()?;
            let pc = w.pc(k).ok()?;
            let r = (c, pc.level(), pc.tamaire_rental.clone(), w.db.clone());
            // security: one rental request per lender at a time, so the renter cap read below cannot be passed by
            // several renters at once (each reading 3 renters before any append runs).
            w.social.tamaire_busy.insert(lender).then_some(r)
        }) else {
            return;
        };
        let lending = async {
            // security: no renting oneself, and a running rental must be terminated (0x22B4) before the next one, so
            // it cannot be renewed forever.
            let now = Local::now().naive_local();
            if lender == c.0 || rental.as_ref().is_some_and(|r| r.current_lender != 0 && r.rent_due >= now) {
                return None;
            }
            let db = srv.db.clone()?;
            dbq.barrier().await;
            match db.get_tamaire_lending(lender).await {
                // security: an expired post or a lender with all 4 renter slots taken lends nothing
                Ok(l) => Some(l.filter(|l| l.postdue >= now && (l.renters.len() < 4 || l.renters.contains(&c.0)))),
                Err(e) => {
                    tracing::warn!("get_tamaire_lending: {e}");
                    None
                }
            }
        }
        .await;
        srv.step(op, |w| {
            w.social.tamaire_busy.remove(&lender);
            let Some(lending) = lending else { return };
            let mut rental = match rental {
                Some(r) => r,
                None => {
                    let r = TamaireRental { renter: c.0, ..TamaireRental::default() };
                    let created = row(&r);
                    w.db.push(DbJob::Write {
                        name: "create_tamaire_rental",
                        run: Box::new(move |db| {
                            let r = created.clone();
                            Box::pin(async move { db.create_tamaire_rental(&r).await })
                        }),
                    });
                    r
                }
            };
            if let Some(l) = lending {
                let old = rental.current_lender;
                rental.rent_due = Local::now().naive_local() + Duration::days(2);
                rental.current_lender = lender;
                save_rental(w, &rental);
                w.db.push(DbJob::Write {
                    name: "tamaire_lending_renter",
                    run: Box::new(move |db| {
                        Box::pin(async move {
                            let Some(mut l) = db.get_tamaire_lending(lender).await? else { return Ok(()) };
                            if l.renters.contains(&c.0) {
                                return Ok(());
                            }
                            l.renters.push(c.0);
                            db.save_tamaire_lending(&l).await
                        })
                    }),
                });
                // security: the earlier lender drops the renter from its list, so stale renters cannot fill its slots
                if old != 0 && old != lender {
                    w.db.push(DbJob::Write {
                        name: "tamaire_lending_renter",
                        run: Box::new(move |db| {
                            Box::pin(async move {
                                let Some(mut l) = db.get_tamaire_lending(old).await? else { return Ok(()) };
                                l.renters.retain(|&x| x != c.0);
                                db.save_tamaire_lending(&l).await
                            })
                        }),
                    });
                }
                let Some(b) = bonus(level, &l) else { return set_rental(w, sid, rental) };
                rental.bonus = b;
            }
            set_rental(w, sid, rental);
            send_tamaire(w, sid);
            refresh(w, sid);
        });
    })
}

fn set_rental(w: &mut World, sid: SessionId, r: TamaireRental) {
    if let Ok(pc) = w.session_pc(sid).and_then(|k| w.pc_mut(k)) {
        pc.tamaire_rental = Some(r);
    }
}

fn refresh(w: &mut World, sid: SessionId) {
    if let Ok(k) = w.session_pc(sid) {
        crate::status_calc::calc_status(w, k);
        crate::pc::info::send_player_info(w, sid);
    }
}

/// Sends the running rental; the lending row is read off-lock. An expired rental is terminated with reason 0
/// instead.
pub fn send_tamaire(w: &mut World, s: SessionId) {
    let Ok((k, _)) = me(w, s) else { return };
    let Some(r) = w.pc(k).ok().and_then(|p| p.tamaire_rental.clone()).filter(|r| r.current_lender != 0) else {
        return;
    };
    if r.rent_due < Local::now().naive_local() {
        return terminate(w, s, 0);
    }
    let lender = r.current_lender;
    w.spawn.db_then(
        move |db| Box::pin(async move { db.get_tamaire_lending(lender).await }),
        move |w, l| {
            let (Ok(Some(l)), Ok(level)) = (l, w.session_pc(s).and_then(|k| w.pc(k)).map(|p| p.level())) else {
                return;
            };
            let factor = pk::factor_field(i32::from(l.baselv) - i32::from(level));
            w.send(s, pk::rental(epoch_secs(r.rent_due), factor, l.jobtype));
        },
    );
}

/// Handles a rental termination (0x22B4).
pub fn on_tamaire_rental_terminate_request(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    // `terminate` ends the rental and clears its bonus, then sends the packet
    terminate(w, sid, 1);
    Ok(())
}

/// Ends the running rental: the bonus is cleared, the lender drops the renter (the lender is captured before it is
/// cleared), and the terminate packet with `reason` is sent.
fn terminate(w: &mut World, sid: SessionId, reason: u8) {
    let Ok((k, c)) = me(w, sid) else { return };
    let Ok(pc) = w.pc_mut(k) else { return };
    if let Some(r) = pc.tamaire_rental.as_mut().filter(|r| r.current_lender != 0) {
        let lender = r.current_lender;
        r.last_lender = lender;
        r.current_lender = 0;
        r.bonus = TamaireBonus::default();
        let r = r.clone();
        save_rental(w, &r);
        w.db.push(DbJob::Write {
            name: "tamaire_lending_renter",
            run: Box::new(move |db| {
                Box::pin(async move {
                    let Some(mut l) = db.get_tamaire_lending(lender).await? else { return Ok(()) };
                    l.renters.retain(|&x| x != c.0);
                    db.save_tamaire_lending(&l).await
                })
            }),
        });
    }
    w.send(sid, pk::rental_terminate(reason));
    refresh(w, sid);
}
