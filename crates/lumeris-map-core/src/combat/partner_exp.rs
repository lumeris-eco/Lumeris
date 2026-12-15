//! Partner level, rank and trust exp.

use lumeris_db::global::Race;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::EquipSlot;

use crate::partner::{TalkEvent, basic_detail, calc, now, partner_mut, partner_ref, save};
use crate::world::World;

/// The caps of partner level, rank and trust (reliability).
const LV_MAX: u8 = 110;
const RANK_MAX: u8 = 110;
const RELIABILITY_MAX: u8 = 9;

/// Cumulative trust exp per reliability, index = reliability.
const RELIABILITY_EXP: [u64; 10] = [0, 2400, 12000, 48000, 96000, 144000, 192000, 240000, 360000, 480000];

/// Cumulative partner level exp, index = level - 1.
const LV_EXP: [u64; 120] = [
    0, 6, 16, 35, 68, 117, 184, 271, 402, 564,
    770, 1026, 1348, 1761, 2291, 2976, 3819, 4853, 6093, 7533,
    9218, 11181, 13455, 16073, 19069, 22487, 26374, 30775, 35736, 41315,
    47569, 54567, 62377, 71119, 80913, 91880, 104141, 117818, 133034, 149911,
    168573, 189145, 211752, 236519, 263572, 293037, 325043, 359717, 397187, 437583,
    481036, 527678, 577641, 631060, 688069, 748805, 813405, 882008, 954753, 1031784,
    1113251, 1199310, 1290120, 1385846, 1486658, 1592731, 1704246, 1821388, 1944347, 2073364,
    2208730, 2350786, 2499922, 2656580, 2821250, 2994474, 3176843, 3361472, 3548497, 3738154,
    3929711, 4123345, 4319648, 4518312, 4721530, 4928993, 5139893, 5353513, 5570333, 5821362,
    6086712, 6359076, 6635708, 6916633, 7217203, 7522671, 7842730, 8158073, 8578393, 9080382,
    9606734, 10236141, 10959297, 11769895, 12710048, 14081020, 15905723, 17919749, 20932026, 24435942,
    28500000, 33100000, 38400000, 44500000, 51500000, 59500000, 68700000, 79200000, 91200000, 105000000,
];

/// Cumulative partner level exp after rebirth, index = level - 1.
const LV_EXP_REBIRTH: [u64; 110] = [
    0, 12, 34, 76, 148, 266, 426, 636, 950, 1340,
    1856, 2496, 3302, 4334, 5660, 7372, 9478, 12064, 15164, 18764,
    25337, 32993, 41861, 52070, 63752, 77084, 92240, 109403, 128750, 150506,
    175835, 204176, 235808, 271214, 310880, 355295, 404951, 460343, 521966, 590318,
    668699, 755102, 850049, 954068, 1067690, 1191446, 1325870, 1471499, 1628873, 1798538,
    1987559, 2190449, 2407787, 2640158, 2888147, 3152348, 3433358, 3731780, 4048220, 4495000,
    4983804, 5500156, 6045012, 6619364, 7224232, 7860668, 8529756, 9232604, 9970360, 10744464,
    11583732, 12464476, 13389120, 14360396, 15381352, 16455340, 17586010, 18743112, 19921268, 22149283,
    24507968, 26939568, 29511203, 32243178, 35161788, 38299338, 41694133, 45097573, 48671413, 52367758,
    56681618, 61430428, 66323333, 71411798, 76661953, 83651107, 91493311, 100429363, 110776795, 122929867,
    138276403, 156626725, 178644949, 205076794, 243480250, 285506794, 335592705, 390039051, 449553793, 526876568,
];

/// Cumulative partner rank exp, index = rank - 1.
const RANK_EXP: [u64; 110] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
    10, 12, 15, 18, 22, 27, 32, 38, 44, 51,
    59, 68, 77, 86, 95, 104, 113, 123, 133, 143,
    153, 183, 243, 333, 423, 543, 693, 843, 1023, 1233,
    1473, 1743, 2043, 2343, 2643, 2943, 3343, 3743, 4223, 4783,
    5423, 6143, 6863, 7583, 8303, 9023, 9743, 10543, 11343, 12143,
    12943, 14443, 16443, 18943, 21443, 23943, 26943, 29943, 32943, 36443,
    40443, 44943, 49443, 53943, 58443, 62943, 67443, 72443, 77443, 82443,
    88443, 100443, 121443, 142443, 166443, 190443, 217443, 244443, 271443, 301443,
    331443, 471443, 611443, 751443, 911443, 1071443, 1251443, 1431443, 1611443, 1811443,
    2011443, 2291443, 2641443, 2991443, 3411443, 3971443, 4601443, 5231443, 5861443, 6561443,
];

/// Cumulative growth points per rank, index = rank - 1 (the lowest rank = 0 .. SSS10 = 320). Points come from rank only.
const RANK_POINTS: [u16; 110] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 10,
    11, 12, 13, 14, 15, 16, 17, 18, 19, 21,
    22, 23, 24, 25, 26, 27, 28, 29, 30, 34,
    36, 38, 40, 42, 46, 48, 50, 52, 54, 58,
    60, 62, 64, 66, 70, 72, 74, 76, 78, 83,
    86, 89, 92, 95, 99, 102, 105, 108, 111, 115,
    118, 121, 124, 127, 131, 134, 137, 140, 143, 147,
    150, 153, 156, 159, 163, 166, 169, 172, 175, 179,
    182, 185, 188, 191, 195, 198, 201, 204, 207, 215,
    219, 223, 227, 231, 236, 240, 244, 248, 252, 262,
    267, 272, 277, 282, 292, 297, 302, 307, 312, 320,
];

/// Growth points a rank-up from `from` to `to` awards.
fn rank_points(from: u8, to: u8) -> u16 {
    let at = |r: u8| RANK_POINTS[usize::from(r.clamp(1, RANK_MAX)) - 1];
    at(to).saturating_sub(at(from))
}

/// Levels passed from `level` with cumulative `exp`, at most `max - level`.
/// `at(n)` is the chart value for level `n`; the walk stops at the first level missing from the chart.
fn spec_delta(level: u8, exp: u64, max: u8, at: impl Fn(u8) -> Option<u64>) -> u8 {
    let cap = max.saturating_sub(level);
    let mut d = 0;
    while d < cap && level.checked_add(d + 1).and_then(&at).is_some_and(|need| exp >= need) {
        d += 1;
    }
    d
}

fn lv_chart(rebirth: bool) -> impl Fn(u8) -> Option<u64> {
    move |n| {
        let i = usize::from(n).checked_sub(1)?;
        if rebirth { LV_EXP_REBIRTH.get(i) } else { LV_EXP.get(i) }.copied()
    }
}

/// Cumulative exp at the start of `level` and of the next level on the partner's own chart (equal at the cap).
pub fn lv_exp_bounds(level: u8, rebirth: bool) -> (u64, u64) {
    let at = lv_chart(rebirth);
    let base = at(level).unwrap_or(0);
    (base, if level >= LV_MAX { base } else { at(level + 1).unwrap_or(base) })
}

fn rank_chart(n: u8) -> Option<u64> {
    RANK_EXP.get(usize::from(n).checked_sub(1)?).copied()
}

/// The summoned partner of a PC whose PET slot holds a partner item.
fn partner_of(w: &World, pc: ActorKey) -> Option<ActorKey> {
    let p = w.pc(pc).ok()?;
    let it = p.inventory.equipment(EquipSlot::Pet)?;
    it.base_data(&lumeris_db::gd().items.items).item_type.is_partner().then_some(p.partner?)
}

/// Adds kill/quest exp to the PC's summoned partner (one tenth after boosts) and applies its level-ups.
pub fn apply_partner_lv_exp(w: &mut World, pc: ActorKey, exp: u64, show: bool) {
    let Some(k) = partner_of(w, pc) else { return };
    let Ok(p) = w.pc(pc) else { return };
    let t = now();
    let mut exp = exp;
    if p.t_int["PartnerExpUPRate"] > 0 && crate::combat::additions::has(w, pc, "PartnerExpUP") {
        exp += (exp as f32 * (p.t_int["PartnerExpUPRate"] as f32 / 100.0)) as u64;
    }
    let veggie = crate::timed::boost::VeggieBoost::factor(p, t);
    if veggie > 0.0 {
        exp += (exp as f32 * veggie) as u64;
    }
    if crate::timed::NetCafe::is_active(p, t) {
        exp += (exp as f32 * 0.5) as u64;
    }
    exp /= 10;
    let Some(a) = partner_mut(w, k) else { return };
    if a.level() >= LV_MAX {
        return;
    }
    a.exp = a.exp.saturating_add(exp);
    let up = spec_delta(a.level(), a.exp, LV_MAX, lv_chart(a.rebirth));
    let (level, name) = (a.level() + up, a.name.clone());
    let sid = w.session_of(pc);
    if up > 0 {
        if let Some(a) = partner_mut(w, k) {
            a.set_level(level);
        }
        w.flush_events();
        crate::combat::skill::show_effect_on_actor(w, k, 9964);
        calc(w, k);
        if let Some(a) = partner_mut(w, k) {
            (a.base.hp, a.base.mp, a.base.sp) = (a.base.max_hp, a.base.max_mp, a.base.max_sp);
        }
        save(w, k);
        if let Some(sid) = sid {
            basic_detail(w, sid);
            crate::partner::partner_talking(w, sid, TalkEvent::LVUP, 100, 0);
        }
    }
    let slot = w.pc_mut(pc).ok().and_then(|p| p.inventory.equipment_mut(EquipSlot::Pet)).map(|it| {
        it.partner_level = level;
        it.slot
    });
    if let Some(slot) = slot {
        crate::item::send_item_info(w, pc, slot, true);
    }
    if show && let Some(sid) = sid {
        crate::social::chat::send_system_text(w, sid, &format!("Partner {name} gained {exp} EXP"));
    }
}

/// Adds food exp to the partner's rank and applies its rank-ups.
pub fn apply_partner_food_exp(w: &mut World, pc: ActorKey, exp: u64) {
    let Some(k) = partner_of(w, pc) else { return };
    let Some(a) = partner_mut(w, k) else { return };
    let exp = if a.rank >= RANK_MAX { 0 } else { exp };
    // a stored rank exp below the current rank's cumulative base (such as a save without rank exp) is raised to it
    if let Some(floor) = rank_chart(a.rank) {
        a.rank_exp = a.rank_exp.max(floor);
    }
    a.rank_exp = a.rank_exp.saturating_add(exp);
    let up = spec_delta(a.rank, a.rank_exp, RANK_MAX, rank_chart);
    if up > 0 {
        a.perk_point = a.perk_point.saturating_add(rank_points(a.rank, a.rank + up));
        a.rank += up;
        let (rank, perk) = (a.rank, a.perk_point);
        calc(w, k);
        let slot = w.pc(pc).ok().and_then(|p| p.inventory.equipment(EquipSlot::Pet)).map(|i| i.slot);
        if let (Some(sid), Some(slot)) = (w.session_of(pc), slot) {
            w.send(sid, crate::packets::partner::rank_update(slot, rank, perk));
            basic_detail(w, sid);
        }
    }
    save(w, k);
}

/// The trust a kill of a mob at `mob_level` gives.
pub fn mob_trust_value(mob_level: u32) -> u32 {
    match mob_level {
        0..=20 => 1,
        21..=40 => 2,
        41..=60 => 3,
        61..=80 => 4,
        _ => 5,
    }
}

/// Adds trust exp to the owner's partner, with trust boosts, and applies its reliability-ups.
pub fn apply_partner_reliability_exp(w: &mut World, pc: ActorKey, v: u32, show: bool, mob_race: Race) {
    let Some(k) = w.pc(pc).ok().and_then(|p| p.partner) else { return };
    let Some(a) = partner_ref(w, k) else { return };
    let v = if a.reliability >= RELIABILITY_MAX {
        0
    } else {
        let mut mult = 1.0f64;
        if let Ok(p) = w.pc(pc) {
            let feeru = crate::timed::boost::TrustBoost::multiplier(p, now());
            if feeru > 1.0 {
                mult += f64::from(feeru) - 1.0;
            }
            if a.reliability_up_rate > 100 {
                mult += f64::from(a.reliability_up_rate) / 100.0 - 1.0;
            }
            mult += f64::from(crate::content::knight_army::army_bonus(w, p, now()).2) - 1.0;
            let iris = crate::content::iris::partner_reliability_iris_bonus(p, mob_race);
            mult += f64::from(iris) / 100.0;
        }
        if mult > 1.0 { (f64::from(v) * mult).ceil() as u32 } else { v }
    };
    let Some(a) = partner_mut(w, k) else { return };
    a.reliability_exp = a.reliability_exp.saturating_add(u64::from(v));
    let name = a.name.clone();
    let up = spec_delta(a.reliability, a.reliability_exp, RELIABILITY_MAX, |n| RELIABILITY_EXP.get(usize::from(n)).copied());
    let sid = w.session_of(pc);
    if show && v > 0 && let Some(sid) = sid {
        crate::social::chat::send_system_text(w, sid, &format!("Partner {name} gained {v} trust"));
    }
    if up > 0 && partner_ref(w, k).is_some_and(|a| a.reliability < RELIABILITY_MAX) {
        if let Some(a) = partner_mut(w, k) {
            a.reliability += up;
        }
        crate::combat::skill::show_effect_on_actor(w, k, 9913);
        calc(w, k);
        if let Some(sid) = sid {
            basic_detail(w, sid);
        }
    }
    save(w, k);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_delta_walks_the_chart() {
        assert_eq!(spec_delta(1, 15, LV_MAX, lv_chart(false)), 1);
        assert_eq!(spec_delta(1, 16, LV_MAX, lv_chart(false)), 2);
        assert_eq!(spec_delta(1, 12, LV_MAX, lv_chart(true)), 1);
        assert_eq!(spec_delta(109, u64::MAX, LV_MAX, lv_chart(false)), 1, "capped at 110");
        assert_eq!(spec_delta(110, u64::MAX, LV_MAX, lv_chart(false)), 0);
        assert_eq!(spec_delta(0, 12000, RELIABILITY_MAX, |n| RELIABILITY_EXP.get(usize::from(n)).copied()), 2);
        assert_eq!(spec_delta(11, 12, RANK_MAX, rank_chart), 1);
        assert_eq!([0, 20, 21, 60, 61, 81].map(mob_trust_value), [1, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn exp_bar_uses_the_partner_chart() {
        assert_eq!(lv_exp_bounds(2, false), (6, 16));
        assert_eq!(lv_exp_bounds(2, true), (12, 34));
        assert_eq!(crate::partner::status::exp_pct(10, 6, 16), 400);
        let (b, n) = lv_exp_bounds(LV_MAX, false);
        assert_eq!(b, n, "no bar at the cap");
    }

    #[test]
    fn growth_points_come_from_rank_and_total_320() {
        assert_eq!(rank_points(1, 110), 320);
        assert_eq!(rank_points(1, 10), 10, "H10");
        assert_eq!(rank_points(29, 30), 4, "F9 -> F10");
        assert_eq!(rank_points(100, 101), 5, "SS10 -> SSS1");
        assert_eq!(rank_points(0, 2), 1, "rank 0 counts as H1");
        assert!(RANK_POINTS.windows(2).all(|w| w[0] <= w[1]));
    }
}
