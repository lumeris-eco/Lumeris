//! Event skill 3067: power up.
//! Holds the body shared by power up (3067), HP up (3069), speed up (3071) and magic up (3145).
//! Registered ids: 3067.

use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC caster gives `d` 60 s of `str_skill + skill level`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    level_buff(w, s, d, arg, "PowerUP", start, end);
}

/// The shared body: only a PC caster puts the buff `name` on `d` for 60000 ms.
pub(crate) fn level_buff(w: &mut World, s: ActorKey, d: ActorKey, arg: &SkillArg, name: &str, start: BehFn, end: BehFn) {
    if w.pc(s).is_err() {
        return;
    }
    let b = default_buff(arg.skill.clone(), name, 60000, 60000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// The skill level of the buff; 0 when the buff carries no skill.
pub(crate) fn level(c: &AdditionCore) -> u8 {
    c.skill.as_ref().map_or(0, |s| s.level)
}

fn add(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.str_skill = x.status.str_skill.wrapping_add(v);
    }
}

/// Adds the skill level to `str_skill`, as `i16`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, i16::from(level(c)));
}

/// Takes the skill level back off `str_skill`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, -i16::from(level(c)));
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::status::Status;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// Casts `id` at level 3 on the PC (skill level 3 in the arg) and reads `field` while the buff runs and after.
    pub(crate) async fn check(id: u32, name: &str, field: fn(&Status) -> i32) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == id).expect("registered");
        let pc = fx.pc;
        let mut arg = fx.arg(id, 3, pc, pc);
        arg.skill = Some(lumeris_db::skill::Skill { level: 3, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 3));
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 60000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| field(&a.status)), Ok(3));
        fx.t.advance(60_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| field(&a.status)), Ok(0));
        // a mob caster applies nothing
        let (mob, mut arg) = (fx.mob, SkillArg::default());
        fx.t.step(|w| (e.proc)(w, mob, mob, &mut arg, 3));
        assert!(fx.trace().is_empty());
        fx.check_clean(name);
    }

    #[tokio::test(start_paused = true)]
    async fn power_up_trace() {
        check(3067, "PowerUP", |s| i32::from(s.str_skill)).await;
    }
}
