//! Frustrate: strips defence buffs and lowers defence of the enemies around the target.
//! Registered ids: 3373.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::area;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{at, bc, buff, flag};

const RANGE: [i16; 6] = [0, 100, 200, 100, 200, 100];
const STRIP: [&str; 26] = [
    "PetPlantDefupSelf",
    "PetDefupSelf",
    "MarioDamUp",
    "Caution",
    "Warn",
    "RobotDefUp",
    "HeavyArmor",
    "Concentricity",
    "PoisonReate2",
    "PetDogDefUp",
    "DefUpAvoDown",
    "SolidBody",
    "EvilSpirit",
    "RustBody",
    "EnergyShield",
    "Sacrifice",
    "DivineBarrier",
    "EnergyBarrier",
    "StrVitAgiDownOne",
    "DefUpCircle",
    "AtkUp_DefUp_SpdDown_AvoDown",
    "SoulOfEarth",
    "SpeedEnchant",
    "Frustrate",
    "BarrierShield",
    "ForceShield",
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within `RANGE[lv]` of `d` gets "Frustrate" for 180000 ms (20000 ms from a mob caster).
/// No random draws.
// A level above 5 does nothing.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(range) = at(&RANGE, lv) else { return };
    let life = if w
        .resolve(s)
        .is_some_and(|a| a.actor.actor_type() == ActorType::Mob)
    {
        20000
    } else {
        180000
    };
    for a in area::targets(w, s, d, range, true) {
        let beh = FnBehavior {
            start: Some(start),
            end: Some(end),
            ..Default::default()
        };
        additions::apply(w, a, buff(arg, "Frustrate", life, beh));
    }
}

fn is_pc(w: &World, a: ActorKey) -> bool {
    w.resolve(a)
        .is_some_and(|x| x.actor.actor_type() == ActorType::Pc)
}

/// Takes 0.09 + 0.03 * level of def/mdef off `def_skill`/`mdef_skill`, and for non-PCs also 0.16 + 0.08 * level of
/// def_add/mdef_add off the add parts; a PC first loses the 26 defence buffs of `STRIP`. Sets the defence-down flags
/// (a PC also loses DefRateUp and MagicDefRateUp).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let level = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let (rank, sub) = (0.09f32 + 0.03f32 * level, 0.16f32 + 0.08f32 * level);
    let pc = is_pc(w, a);
    if pc {
        for n in STRIP {
            // removes it from the additions map; its end handler runs only when it is active
            if additions::has(w, a, n) {
                additions::remove(w, a, n);
            }
        }
    }
    let Ok(x) = w.actor(a) else { return };
    let st = &x.status;
    let def = cast_i32_f32(f32::from(st.def) * rank);
    let mdef = cast_i32_f32(f32::from(st.mdef) * rank);
    let (def_add, mdef_add) = (
        cast_i32_f32(f32::from(st.def_add) * sub),
        cast_i32_f32(f32::from(st.mdef_add) * sub),
    );
    c.set_var("Frustrate_DEF", def);
    add(w, a, |s| &mut s.def_skill, def.wrapping_neg());
    if !pc {
        c.set_var("Frustrate_DEF_ADD", def_add);
        add(w, a, |s| &mut s.def_add_skill, def_add.wrapping_neg());
    }
    c.set_var("Frustrate_MDEF", mdef);
    add(w, a, |s| &mut s.mdef_skill, mdef.wrapping_neg());
    if pc {
        flag(w, a, BuffFlag::DefRateDown, true);
        flag(w, a, BuffFlag::MagicDefRateDown, true);
        flag(w, a, BuffFlag::DefRateUp, false);
        flag(w, a, BuffFlag::MagicDefRateUp, false);
    } else {
        c.set_var("Frustrate_MDEF_ADD", mdef_add);
        add(w, a, |s| &mut s.mdef_add_skill, mdef_add.wrapping_neg());
        for f in [
            BuffFlag::DefRateDown,
            BuffFlag::DefDown,
            BuffFlag::MagicDefRateDown,
            BuffFlag::MagicDefDown,
        ] {
            flag(w, a, f, true);
        }
    }
    bc(w, a, true);
}

/// Gives the stored defence back and clears the defence-down flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.def_skill, c.var("Frustrate_DEF"));
    add(w, a, |s| &mut s.mdef_skill, c.var("Frustrate_MDEF"));
    if is_pc(w, a) {
        flag(w, a, BuffFlag::DefRateDown, false);
        flag(w, a, BuffFlag::MagicDefRateDown, false);
    } else {
        add(w, a, |s| &mut s.def_add_skill, c.var("Frustrate_DEF_ADD"));
        add(w, a, |s| &mut s.mdef_add_skill, c.var("Frustrate_MDEF_ADD"));
        for f in [
            BuffFlag::DefRateDown,
            BuffFlag::DefDown,
            BuffFlag::MagicDefRateDown,
            BuffFlag::MagicDefDown,
        ] {
            flag(w, a, f, false);
        }
    }
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob (def 100, def_add 50): def_skill -(100 * 0.12) = -12, def_add_skill -(50 * 0.24) = -12 for
    /// 180 s, DefDown; all restored. No draw.
    #[tokio::test(start_paused = true)]
    async fn frustrate_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(m) = fx.t.w.actor_mut(mob) {
            (m.status.def, m.status.def_add) = (100, 50);
        }
        assert_eq!(cast(&mut fx, 3373, 1, pc, mob), 0);
        let t = fx.trace();
        assert!(t.contains(&apply("Frustrate", mob, 180_000)));
        let s = status(&fx, mob);
        assert_eq!((s.def_skill, s.def_add_skill), (-12, -12));
        assert!(buff_on(&fx, mob, BuffFlag::DefDown));
        fx.t.advance(180_001).await;
        let s = status(&fx, mob);
        assert_eq!((s.def_skill, s.def_add_skill), (0, 0));
        assert!(fx.rng_args().is_empty());
    }
}
