//! Cabalist skill 3273 (player) and 7731 (mob): Stone Skin, a timed marker buff on the target.
//! Registered ids: 3273, 7731.

use lumeris_skill::prelude::*;

use super::hit_and_away::marker;

const LIFETIME: [i32; 6] = [0, 30000, 30000, 45000, 45000, 60000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Level forced to 5 for mob use; marker buff "StoneSkin" for `LIFETIME[lv]` ms on `d`, empty handlers.
/// RNG: none.
// a level past the table applies nothing
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    marker(w, d, arg, "StoneSkin", life);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::super::hit_and_away::tests::marker_case;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[tokio::test(start_paused = true)]
    async fn stone_skin_player_trace() {
        marker_case(3273, 3, "StoneSkin", 45000).await;
    }

    /// 7731: level forced to 5 (60000) even when cast at 1.
    #[tokio::test(start_paused = true)]
    async fn stone_skin_mob_trace() {
        marker_case(7731, 1, "StoneSkin", 60000).await;
    }

    #[test]
    fn stone_skin_level_out_of_table() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        run(&mut fx, 3273, 6, pc, pc);
        assert!(fx.trace().is_empty());
    }
}
