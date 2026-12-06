//! Command skill 2141: a four-hit blow rush on the target.
//! Registered ids: 2141.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{self, at, weapon_element};

const BOTH: [f32; 6] = [0.0, 1.85, 2.15, 2.46, 2.76, 3.08];
const MARTIAL: [f32; 6] = [0.0, 1.17, 1.36, 1.56, 1.75, 1.95];
const ERASER: [f32; 6] = [0.0, 1.42, 1.65, 1.89, 2.13, 2.37];
const BASE: [f32; 6] = [0.0, 0.9, 1.05, 1.2, 1.35, 1.5];

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// Picks the factor table by skill 125 (martial art damage up) at level 3 (`skills2_2` or dual job) and skill 984 at
/// level 5 (`skills3` only); arg type Attack, attack type BLOW, `delay_rate = 4.5`; four physical attacks on `d` with
/// the weapon element at that factor. RNG: [`physical_attack_2` draws] × 4.
// intentional: skill 984 counts only from `skills3`; a dual-job 984 is ignored.
// A non-PC caster uses the base table.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (martial, eraser) = w.pc(s).map_or((false, false), |p| {
        let dual = p.dual_job_skills.iter().find(|k| k.id() == 125).map_or(0, |k| k.level);
        let main = p.skills2_2.get(&125).map_or(0, |k| k.level);
        let main3 = p.skills3.get(&984).map_or(0, |k| k.level);
        (main == 3 || dual == 3, main3 == 5)
    });
    let table = match (martial, eraser) {
        (true, true) => &BOTH,
        (true, false) => &MARTIAL,
        (false, true) => &ERASER,
        (false, false) => &BASE,
    };
    let factor = at(table, lv).unwrap_or(0.0);
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Blow as u8;
    arg.delay_rate = 4.5;
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &[d; 4], arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// 125 at level 3 in `skills2_2`, 984 at level 5 only as dual job: the `MARTIAL` table (lv 2 → 1.36).
    #[test]
    fn rush_dual_eraser_ignored() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().repeat(4));
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_2.insert(125, sk(125, 3));
            p.dual_job_skills.push(sk(984, 5));
        }
        let mut arg = fx.arg(2141, 2, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 4, element: 0, atk_bonus: 1.36, def_type: 0, overload: 2 }]);
        assert_eq!(arg.delay_rate, 4.5);
    }

    #[test]
    fn rush_base_table_for_partner() {
        let mut fx = SkillFixture::new();
        fx.script(phys_npc().repeat(4));
        let (p, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(2141, 1, p, mob);
        fx.t.step(|w| super::proc(w, p, mob, &mut arg, 1));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 4, element: 0, atk_bonus: 0.9, def_type: 0, overload: 2 }]);
    }

}
