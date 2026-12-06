//! The partner injury debuff, name `PartnerInjury`, on a partner. It is created only when an injured partner is
//! restored from the DB, so its start neither marks the injury nor saves.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;

use super::{bc, new_buff};
use crate::combat::additions::{AdditionCore, Buff, Class, FnBehavior};
use crate::world::World;

/// The injury debuff of a restored partner, for the remaining `lifetime` ms; no skill.
pub fn partner_injury_debuff(lifetime: i32) -> Buff {
    let mut b = new_buff("PartnerInjury", None, lifetime, lifetime, Class::PartnerInjuryDebuff);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// The owner's session and the partner's name.
fn owner(w: &World, a: ActorKey) -> Option<(crate::ids::SessionId, String)> {
    let p = w.actor(a).ok()?.as_partner()?;
    Some((w.session_of(p.owner?)?, p.name.clone()))
}

/// Recalculates the partner, BUFF_CHANGE, and reminds the owner that the partner is still recovering.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if w.actor(a).ok().and_then(|x| x.as_partner()).is_none() {
        return;
    }
    crate::partner::calc(w, a);
    bc(w, a);
    if let Some((sid, name)) = owner(w, a) {
        let text = format!("Partner {name} is still recovering from injury.");
        crate::social::chat::send_system_text(w, sid, &text);
    }
}

/// Clears the injury, recalculates, BUFF_CHANGE, tells the owner the partner recovered, and saves the partner.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Some(p) = w.actor_mut(a).ok().and_then(|x| x.as_partner_mut()) else {
        return;
    };
    p.is_injured = false;
    p.injury_start_time = None;
    p.base.buff.set(BuffFlag::INJURED, false);
    crate::partner::calc(w, a);
    bc(w, a);
    if let Some((sid, name)) = owner(w, a)
        && let Some(t) = crate::l10n::strings().partner_recovered
    {
        crate::social::chat::send_system_text(w, sid, &t.replace("{0}", &name));
    }
    crate::partner::save(w, a);
}
