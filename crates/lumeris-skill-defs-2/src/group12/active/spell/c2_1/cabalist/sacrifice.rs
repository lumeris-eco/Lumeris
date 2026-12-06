//! Cabalist skill 3346: Sacrifice, trades caster HP for attack, magic attack and defence.
//! Registered ids: 3346.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Buff, Class};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32, cast_i32_f64, cast_u32_f32, cast_u32_f64};
use lumeris_map_core::combat::damage::AttackResult;
use lumeris_map_core::combat::skill_util::{get_possessed_actor, show_vessel};
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{flags_bc, level};

const FIELDS: [(&str, var_stat::Field); 10] = [
    ("Sacrifice_Max_ATK1", |s| &mut s.max_atk1_skill),
    ("Sacrifice_Max_ATK2", |s| &mut s.max_atk2_skill),
    ("Sacrifice_Max_ATK3", |s| &mut s.max_atk3_skill),
    ("Sacrifice_Min_ATK1", |s| &mut s.min_atk1_skill),
    ("Sacrifice_Min_ATK2", |s| &mut s.min_atk2_skill),
    ("Sacrifice_Min_ATK3", |s| &mut s.min_atk3_skill),
    ("Sacrifice_Max_MATK", |s| &mut s.max_matk_skill),
    ("Sacrifice_Min_MATK", |s| &mut s.min_matk_skill),
    ("Sacrifice_Min_LDEF", |s| &mut s.def_skill),
    ("Sacrifice_Min_LMDEF", |s| &mut s.mdef_skill),
];

const FLAGS: [BuffFlag; 7] = [
    BuffFlag::MaxAtkUp,
    BuffFlag::MinAtkUp,
    BuffFlag::MinMagicAtkUp,
    BuffFlag::MaxMagicAtkUp,
    BuffFlag::DefUp,
    BuffFlag::MagicDefUp,
    BuffFlag::NoRegen,
];

/// HP cost checked by `try_cast`: `max_hp * 0.08 * lv` in f64, truncated to u32.
fn cost(max_hp: u32, lv: u8) -> u32 {
    cast_u32_f64(f64::from(max_hp) * 0.08 * f64::from(lv))
}

/// -12 when HP is below the cost or the caster holds `"ForceMaster"`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let lv = arg.skill.as_ref().map_or(0, |k| k.level);
    let Some(a) = w.resolve(s).map(|a| &a.actor) else { return -12 };
    if a.hp < cost(a.max_hp, lv) || additions::has(w, s, "ForceMaster") { -12 } else { 0 }
}

/// On the possession host (else the caster) puts the default buff "Sacrifice" for `24000 + 12000 * lv` ms, carrying
/// the previous Sacrifice's values; then the caster pays `max_hp * (0.08 * lv)` HP (truncated), shown with
/// `show_vessel`. RNG: none.
// the previous buff's values travel inside the new buff's behaviour, so no handler state is shared between casts
// a non-PC caster does nothing
// intentional: HP equal to the cost leaves the caster alive at 0 HP
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(max_hp) = w.pc(s).map(|p| p.max_hp) else { return };
    let t = get_possessed_actor(w, s);
    #[allow(clippy::cast_possible_truncation)]
    let hpdmg = (f64::from(max_hp) * (0.08 * f64::from(lv))) as f32;
    let old = additions::get(w, t, "Sacrifice").map(|b| FIELDS.map(|(k, _)| b.core.var(k)));
    let life = 24000 + 12000 * i32::from(lv);
    let core = AdditionCore::new("Sacrifice", additions::BaseKind::Buff, arg.skill.clone(), life, life);
    additions::apply(w, t, Buff { core, class: Class::DefaultBuff, beh: vec![Box::new(Beh { old })] });
    // security: saturating, so a cast that skipped `try_cast` cannot wrap the HP around
    if let Ok(a) = w.actor_mut(s) {
        a.hp = a.hp.saturating_sub(cast_u32_f32(hpdmg));
    }
    show_vessel(w, s, cast_i32_f32(hpdmg), 0, 0, AttackResult::Hit);
}

/// The Sacrifice handlers with the previous cast's ten values.
struct Beh {
    old: Option<[i32; 10]>,
}

impl Behavior for Beh {
    /// Ends "ForceMaster", adds the level-scaled attack, magic attack and defence values (a stronger previous cast's
    /// values win) and sets the buff flags.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        additions::end_and_remove(w, a, "ForceMaster");
        let lv = level(c);
        let k = 0.8 + 0.4 * f64::from(lv);
        let Some(st) = w.resolve(a).map(|x| &x.actor.status) else { return };
        let scale = |v: u16| cast_i32_f64(f64::from(v) * k);
        let (max, min) = (scale(st.max_atk_bs), scale(st.min_atk_bs));
        let (ldef, lmdef) = match lv {
            1 => (5, 5),
            2 => (10, 15),
            3 => (15, 25),
            _ => (0, 0),
        };
        let mut v = [max, max, max, min, min, min, scale(st.max_matk_bs), scale(st.min_matk_bs), ldef, lmdef];
        if let Some(old) = self.old
            && old[0] > v[0]
        {
            v = old;
            v[8] = i32::from(cast_i16(old[8]));
            v[9] = i32::from(cast_i16(old[9]));
        }
        let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
        var_stat::start(w, a, c, &list);
        flags_bc(w, a, &FLAGS, true);
    }

    /// Reverts the ten values and clears the buff flags.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        var_stat::end(w, a, c, &FIELDS);
        flags_bc(w, a, &FLAGS, false);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    fn set_bs(fx: &mut SkillFixture, atk: u16) {
        let pc = fx.pc;
        let st = &mut fx.t.w.actor_mut(pc).expect("pc").status;
        (st.max_atk_bs, st.min_atk_bs, st.max_matk_bs, st.min_matk_bs) = (atk, atk, atk, atk);
    }

    fn max_atk1(fx: &SkillFixture) -> i16 {
        fx.t.w.actor(fx.pc).map_or(0, |a| a.status.max_atk1_skill)
    }

    /// lv 1: cost 80 of 1000 HP; buff 36000 with k 1.2; values reverted at the end. The buff recalculates the bare
    /// fixture PC to 50 HP, so the 80 HP cost saturates at 0 (security: an unsigned wrap would give ~4.29e9 HP).
    #[tokio::test(start_paused = true)]
    async fn sacrifice_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        set_bs(&mut fx, 100);
        assert_eq!(tc(&mut fx, 3346, 1, pc, Some(pc)), 0);
        run(&mut fx, 3346, 1, pc, pc);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [apply("Sacrifice", pc, 36000)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.hp, a.max_hp)), Ok((0, 50)));
        let st = fx.t.w.actor(pc).map(|a| (a.status.max_atk1_skill, a.status.min_matk_skill, a.status.def_skill)).ok();
        assert_eq!(st, Some((120, 120, 5)));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::NoRegen)));
        fx.t.advance(36_001).await;
        assert_eq!(max_atk1(&fx), 0);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(BuffFlag::NoRegen)));
    }

    /// A weaker recast keeps the stronger previous values (the old buff's variables survive its end).
    #[test]
    fn sacrifice_recast_keeps_stronger_values() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        set_bs(&mut fx, 100);
        run(&mut fx, 3346, 3, pc, pc);
        assert_eq!(max_atk1(&fx), 200);
        run(&mut fx, 3346, 1, pc, pc);
        assert_eq!(max_atk1(&fx), 200);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_skill), Ok(15));
    }

    /// `try_cast`: HP below the cost or ForceMaster is -12; HP == cost passes and leaves the caster at 0 HP.
    #[test]
    fn sacrifice_try_cast_and_zero_hp() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").hp = 79;
        assert_eq!(tc(&mut fx, 3346, 1, pc, Some(pc)), -12);
        fx.t.w.actor_mut(pc).expect("pc").hp = 80;
        assert_eq!(tc(&mut fx, 3346, 1, pc, Some(pc)), 0);
        run(&mut fx, 3346, 1, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp), Ok(0));
        fx.t.w.actor_mut(pc).expect("pc").hp = 1000;
        additions::apply(&mut fx.t.w, pc, lumeris_map_core::combat::additions::concrete::default_buff(None, "ForceMaster", 1000));
        assert_eq!(tc(&mut fx, 3346, 1, pc, Some(pc)), -12);
    }

    /// A mob caster does nothing.
    #[test]
    fn sacrifice_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        run(&mut fx, 3346, 1, mob, mob);
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn sacrifice_cost_groupings_agree() {
        for hp in [1u32, 999, 12345, 300_000] {
            for lv in 1..=5u8 {
                #[allow(clippy::cast_possible_truncation)]
                let p = cast_u32_f32((f64::from(hp) * (0.08 * f64::from(lv))) as f32);
                assert_eq!(cost(hp, lv), p, "{hp} {lv}");
            }
        }
    }
}
