//! Joker skill 3437: a 420 s style buff with level-specific stat bonuses.
//! Registered ids: 3437.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const BONUS: [i16; 6] = [0, 1, 2, 3, 5, 8];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// On the possession host (else the caster) removes "DivineProtection" and "StyleChange", then puts a 420000 ms
/// "StyleChange" buff on it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // only a PC caster does anything
    if w.pc(s).is_err() {
        return;
    }
    let real = get_possessed_actor(w, s);
    additions::remove(w, real, "DivineProtection");
    additions::remove(w, real, "StyleChange");
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, real, default_buff(arg.skill.clone(), "StyleChange", 420000, 420000, beh));
}

/// The level's stat list: (key, field, value).
fn list(lv: u8, pool: i32, b: i16) -> Vec<(&'static str, var_stat::Field, i32)> {
    let v = |n: i16| i32::from(n.wrapping_add(b));
    match lv {
        1 => vec![
            ("StyleChange_mp", |s| &mut s.mp_skill, pool),
            ("StyleChange_dex", |s| &mut s.dex_skill, v(5)),
            ("StyleChange_int", |s| &mut s.int_skill, v(5)),
            ("StyleChange_vit", |s| &mut s.vit_skill, v(2)),
            ("StyleChange_mag", |s| &mut s.mag_skill, v(6)),
        ],
        2 => vec![
            ("StyleChange_sp", |s| &mut s.sp_skill, pool),
            ("StyleChange_str", |s| &mut s.str_skill, v(5)),
            ("StyleChange_int", |s| &mut s.int_skill, v(5)),
            ("StyleChange_vit", |s| &mut s.vit_skill, v(3)),
            ("StyleChange_agi", |s| &mut s.agi_skill, v(5)),
        ],
        3 => vec![
            ("StyleChange_hp", |s| &mut s.hp_skill, pool),
            ("StyleChange_str", |s| &mut s.str_skill, v(5)),
            ("StyleChange_dex", |s| &mut s.dex_skill, v(5)),
            ("StyleChange_vit", |s| &mut s.vit_skill, v(5)),
            ("StyleChange_agi", |s| &mut s.agi_skill, v(3)),
        ],
        _ => Vec::new(),
    }
}

/// Applies the level's stat list. The caster is always a PC here (`proc` returns for others), so the bonus of the
/// "DivineProtection" skill (3410) is read from the buffed PC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = c.skill.as_ref().map_or(0, |s| s.level);
    let dp = w.pc(a).ok().and_then(|p| p.skills3.get(&3410).map(|s| usize::from(s.level)));
    let b = match dp {
        // intentional: a level past the bonus table ends the handler here
        Some(i) => match BONUS.get(i) {
            Some(&b) => b,
            None => return,
        },
        None => 0,
    };
    let Some(x) = w.resolve(a).map(|m| &m.actor) else { return };
    let pool = match lv {
        // intentional (client-visible): lv 2 adds 30 % of max MP (not max SP) to `sp_skill`
        1 | 2 => cast_i32_f32(x.max_mp as f32 * 0.3f32),
        _ => cast_i32_f32(x.max_hp as f32 * 0.3f32),
    };
    // the addition variable holds each value truncated to i16
    let l: Vec<_> = list(lv, pool, b).into_iter().map(|(k, f, v)| (k, f, i32::from(cast_i16(v)))).collect();
    var_stat::start(w, a, c, &l);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// Reverts the level's stat list.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = c.skill.as_ref().map_or(0, |s| s.level);
    let l: Vec<_> = list(lv, 0, 0).into_iter().map(|(k, f, _)| (k, f)).collect();
    var_stat::end(w, a, c, &l);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 3 on the PC (max HP 1000): hp_skill +300, str/dex/vit +5, agi +3 for 420000 ms; no draw; reverted at end.
    #[tokio::test(start_paused = true)]
    async fn style_change_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let before = status(&fx, pc);
        assert_eq!(cast(&mut fx, 3437, pc, mob, 3).0, 0);
        let rm = |n: &str| Tr::Remove { name: n.into() };
        assert_eq!(fx.trace(), [rm("DivineProtection"), rm("StyleChange"), apply("StyleChange", pc, 420000)]);
        assert!(fx.rng_args().is_empty());
        let st = status(&fx, pc);
        assert_eq!((st.hp_skill, st.str_skill, st.dex_skill, st.vit_skill, st.agi_skill), (300, 5, 5, 5, 3));
        fx.t.advance(420_001).await;
        let st = status(&fx, pc);
        assert_eq!((st.hp_skill, st.str_skill, st.agi_skill), (before.hp_skill, before.str_skill, before.agi_skill));
        fx.check_clean("3437 lv3");
    }

    /// lv 2 adds 30 % of max MP (not max SP) to `sp_skill`, plus the "DivineProtection" lv 4 bonus of 5.
    #[test]
    fn style_change_lv2_uses_max_mp_and_bonus() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.max_mp = 200;
            p.max_sp = 900;
            p.skills3.insert(3410, lumeris_db::skill::Skill { level: 4, ..Default::default() });
        }
        cast(&mut fx, 3437, pc, mob, 2);
        let st = status(&fx, pc);
        assert_eq!((st.sp_skill, st.str_skill, st.vit_skill), (60, 10, 8));
    }
}
