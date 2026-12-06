//! The hook table the binary installs: registry dispatch for the four per-skill hooks, and the `engine`, `mob_ai`
//! and `partner_ai` modules for the rest.

use lumeris_map_core::hooks::{AiHooks, Hooks, PartnerAiHooks, SkillHooks};

use crate::mob_ai::hooks_impl as ai;
use crate::{engine, partner_ai, registry};

pub const HOOKS: Hooks = Hooks {
    skill: SkillHooks {
        init: engine::init,
        cast_passive_skills: engine::cast_passive_skills,
        add_skill_nosave: engine::add_skill_nosave,
        remove_skill: engine::remove_skill,
        on_pc_die: engine::on_pc_die,
        reset_skill: engine::reset_skill,
        try_cast: registry::try_cast,
        has_handler: engine::has_player_handler,
        proc_skill: registry::proc_skill,
        mob_before_cast: registry::mob_before_cast,
        item_use: engine::item_use,
        skill_cast: engine::skill_cast,
        check_buff_valid: engine::check_buff_valid,
    },
    ai: AiHooks {
        on_actor_appears: ai::on_actor_appears,
        on_actor_disappears: ai::on_actor_disappears,
        on_actor_starts_moving: ai::on_actor_starts_moving,
        on_actor_stops_moving: ai::on_actor_stops_moving,
        on_map_event: ai::on_map_event,
        on_delete: ai::on_delete,
        ai_busy: ai::ai_busy,
        first_attacker: ai::first_attacker,
        damage_by: ai::damage_by,
        init_spawned: ai::init_spawned,
        on_attacked: ai::on_attacked,
        start: ai::start,
        pause: ai::pause,
        ensure_runner: ai::ensure_runner,
        drop_runner: ai::drop_runner,
        destroy_map_spawns: ai::destroy_map_spawns,
        remove_ai: ai::remove_ai,
        cast_skill: ai::cast_skill,
        can_attack: ai::can_attack,
        state: ai::state,
        state_mut: ai::state_mut,
        mode_mask: ai::mode_mask,
        set_mode_mask: ai::set_mode_mask,
        reapply_activity: ai::reapply_activity,
        on_path_interrupt: crate::mob_ai::on_path_interrupt,
    },
    partner_ai: PartnerAiHooks { new_partner_ai: partner_ai::new_partner_ai },
};
