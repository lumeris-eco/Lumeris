//! Groove: the shared bullet body of the groove skills.
//! Not registered itself; the registered groove skills call `proc_sub`.

pub use lumeris_skill::kit::groove::proc_sub;

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_map_core::events::MoveType;
    use lumeris_map_core::world::movement::{MoveKind, move_actor};
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;

    fn fire(fx: &mut SkillFixture, to: (u8, u8), lv: u8) {
        let pc = fx.pc;
        let mut arg = fx.arg(3002, lv, pc, pc);
        arg.skill = Some(Skill { level: lv, ..arg.skill.unwrap_or_default() });
        (arg.x, arg.y) = to;
        fx.t.step(|w| proc_sub(w, pc, pc, &mut arg, lv, Element::Neutral));
    }

    fn actors(fx: &SkillFixture) -> Option<usize> {
        fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.actors_by_id.len())
    }

    /// PC (228,27) fires at (231,27) at lv 1 through the mob at (229,27): path (229..231) + (232); three ticks each
    /// push and hit the mob (the default mob data is a boss: Stiff once, then BOSSImmunityStiff blocks it), the
    /// fourth deletes the bullet.
    #[tokio::test(start_paused = true)]
    async fn groove_trace() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Some(m) = fx.w().actor_mut(mob).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(std::sync::Arc::default());
        }
        fx.script([]);
        fire(&mut fx, (231, 27), 1);
        assert_eq!(fx.trace(), [Tr::Task { name: "Groove".into(), due: 200 }]);
        assert_eq!(actors(&fx), Some(4));
        fx.script(TICKS);
        fx.t.advance(200 * 3).await;
        assert_eq!(fx.rng_args(), TICK_ARGS);
        let tr = fx.trace();
        assert_eq!(tr.iter().filter(|t| matches!(t, Tr::Magic { .. })).count(), 3, "{tr:?}");
        assert!(tr.contains(&Tr::Magic { n: 1, element: Element::Neutral as u8, k: 1.9 }), "{tr:?}");
        fx.t.advance(200).await;
        assert_eq!(actors(&fx), Some(3));
        fx.check_clean("Groove");
    }

    const TICKS: [i32; 6] = [0, 6000, 0, 6000, 0, 6000];
    const TICK_ARGS: [(i32, i32); 6] = [(0, 0), (0, 6000), (0, 0), (0, 6000), (0, 0), (0, 6000)];

    /// Casting on the caster's own cell: path `[from]` + the extrapolated `from` again; the first tick sees its own
    /// cell occupied (sets stop) and moves nothing else, the second deletes it.
    #[tokio::test(start_paused = true)]
    async fn groove_on_own_cell() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fire(&mut fx, (228, 27), 5);
        fx.t.advance(200 * 3).await;
        assert_eq!(actors(&fx), Some(3));
    }

    /// A partner target has no mob event handler, so the tick ends after its Stiff and push: no magic attack, no
    /// draw. The mob at (228,25) fires down through the partner (228,26) and the PC (228,27).
    #[tokio::test(start_paused = true)]
    async fn groove_partner_target_aborts_tick() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        if let Some(m) = fx.w().actor_mut(mob).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(std::sync::Arc::default());
        }
        move_actor(fx.w(), MoveKind::Start, mob, [10050, 10250, 0], 0, 0, false, MoveType::RUN);
        let mut arg = fx.arg(3002, 1, mob, mob);
        arg.skill = Some(Skill { level: 1, ..arg.skill.unwrap_or_default() });
        (arg.x, arg.y) = (228, 28);
        fx.t.step(|w| proc_sub(w, mob, mob, &mut arg, 1, Element::Neutral));
        fx.trace();
        fx.t.advance(200).await;
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Stiff".into(), target: fx.partner, life: 400 }), "{tr:?}");
        assert!(!tr.iter().any(|t| matches!(t, Tr::Magic { .. })), "{tr:?}");
        assert!(fx.rng_args().is_empty());
    }
}
