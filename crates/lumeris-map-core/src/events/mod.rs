//! Map events: the event types, their argument structs, and the one `match` that routes an event to its
//! viewer. A PC viewer goes to the PC arm table (one arm per PC-visible event), each arm calling the owning
//! module's function. Mob, pet, partner and skill viewers go to the hooks.

use lumeris_db::global::MotionType;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::Item;
use lumeris_db::skill::Skill;

use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::world::{HandlerKind, World};
use crate::{combat, item, partner, pc, social};

/// Map event kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventType {
    Appear,
    Disappear,
    Motion,
    Emotion,
    Chat,
    Skill,
    ChangeEquip,
    ChangeStatus,
    BuffChange,
    ActorSelection,
    YawUpdate,
    CharInfoUpdate,
    PlayerSizeUpdate,
    Attack,
    HpmpspUpdate,
    LevelUp,
    PlayerMode,
    ShowEffect,
    Possession,
    PartyNameUpdate,
    SpeedUpdate,
    SignUpdate,
    RingNameUpdate,
    WrpRankingUpdate,
    AttackTypeChange,
    PlayershopChange,
    PlayershopChangeClose,
    Waittype,
    FurnitureSit,
    PaperChange,
    Teleport,
    SkillCancel,
}

/// Movement type (wire u16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MoveType(pub u16);

impl MoveType {
    pub const NONE: Self = Self(0);
    pub const CHANGE_DIR: Self = Self(1);
    pub const WALK: Self = Self(6);
    pub const RUN: Self = Self(7);
    pub const FORCE_MOVEMENT: Self = Self(8);
    pub const SMOKE: Self = Self(13);
    pub const WARP: Self = Self(14);
    pub const QUICKEN: Self = Self(16);
    pub const BATTLE_MOTION: Self = Self(17);
    pub const VANISH: Self = Self(18);
    pub const VANISH2: Self = Self(23);
}

/// Chat event argument.
#[derive(Debug, Clone, Default)]
pub struct ChatArg {
    pub content: String,
    pub motion: MotionType,
    pub r#loop: u8,
    pub emotion: u32,
    pub expression: u8,
}

/// Effect event argument; 0xFF / 0xFFFF mean unset.
#[derive(Debug, Clone)]
pub struct EffectArg {
    pub actor_id: u32,
    pub effect_id: u32,
    pub x: u8,
    pub y: u8,
    pub one_time: bool,
    pub height: u16,
}

impl Default for EffectArg {
    fn default() -> Self {
        Self { actor_id: 0, effect_id: 0, x: 0xFF, y: 0xFF, one_time: true, height: 0xFFFF }
    }
}

/// Possession event argument.
#[derive(Debug, Clone, Default)]
pub struct PossessionArg {
    pub from_id: u32,
    pub to_id: u32,
    pub result: i32,
    pub comment: String,
    pub cancel: bool,
    pub x: u8,
    pub y: u8,
    pub dir: u8,
}

/// A skill cast automatically after another one.
#[derive(Debug, Clone)]
pub struct AutoCastInfo {
    pub skill_id: u32,
    pub level: u8,
    pub delay: i32,
    pub x: u8,
    pub y: u8,
}

impl Default for AutoCastInfo {
    fn default() -> Self {
        Self { skill_id: 0, level: 0, delay: 0, x: 0xFF, y: 0xFF }
    }
}

/// Kind of a skill event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkillArgType {
    #[default]
    Attack,
    Cast,
    Active,
    ItemCast,
    ItemActive,
    ActorActive,
}

/// Skill event argument; the combat module gives it meaning. `affected_actors` is a copy in every clone, never
/// shared.
#[derive(Debug, Clone)]
pub struct SkillArg {
    pub arg_type: SkillArgType,
    pub s_actor: u32,
    pub d_actor: u32,
    pub affected_actors: Vec<ActorKey>,
    pub item: Option<Item>,
    pub skill: Option<Skill>,
    pub x: u8,
    pub y: u8,
    /// attack type, as its enum ordinal
    pub attack_type: u8,
    pub hp: Vec<i32>,
    pub mp: Vec<i32>,
    pub sp: Vec<i32>,
    /// attack flag bits
    pub flag: Vec<u32>,
    pub delay: u32,
    pub result: i16,
    pub inventory_slot: u32,
    pub auto_cast: Vec<AutoCastInfo>,
    pub use_mpsp: bool,
    pub show_effect: bool,
    pub delay_rate: f32,
}

impl SkillArg {
    /// Copies only `s_actor`, `d_actor`, `skill`, `x`, `y`, `arg_type` and the affected list; `attack_type`, `delay`,
    /// `delay_rate`, `result` and the hp/mp/sp/flag lists are defaults (they reach the packets). The affected list is
    /// a copy, so later changes are not shared (this only shows when a mob earth-durable skill has an empty first
    /// tick).
    pub fn partial_clone(&self) -> Self {
        Self {
            arg_type: self.arg_type,
            s_actor: self.s_actor,
            d_actor: self.d_actor,
            affected_actors: self.affected_actors.clone(),
            skill: self.skill.clone(),
            x: self.x,
            y: self.y,
            ..Self::default()
        }
    }
}

impl Default for SkillArg {
    fn default() -> Self {
        Self {
            arg_type: SkillArgType::Attack,
            s_actor: 0,
            d_actor: 0,
            affected_actors: Vec::new(),
            item: None,
            skill: None,
            x: 0,
            y: 0,
            attack_type: 0,
            hp: Vec::new(),
            mp: Vec::new(),
            sp: Vec::new(),
            flag: Vec::new(),
            delay: 0,
            result: 0,
            inventory_slot: 0,
            auto_cast: Vec::new(),
            use_mpsp: true,
            show_effect: true,
            delay_rate: 1.0,
        }
    }
}

/// Map event arguments. Move events carry their fields as plain parameters instead.
#[derive(Debug, Clone)]
pub enum MapEventArgs {
    Chat(ChatArg),
    Effect(EffectArg),
    Possession(PossessionArg),
    Skill(Box<SkillArg>),
}

/// A PC arm: the viewer's session, the actor the event is about, the event argument.
pub type PcArm = fn(&mut World, SessionId, ActorKey, Option<&MapEventArgs>);

/// The PC arm an event reaches. `None` = a PC viewer gets nothing for this event.
pub fn pc_arm(e: EventType) -> Option<PcArm> {
    use EventType as E;
    Some(match e {
        E::Appear => crate::world::pc_view::on_actor_appears,
        E::Disappear => crate::world::pc_view::on_actor_disappears,
        E::Motion => social::chat::on_actor_change_motion,
        E::Emotion => social::chat::on_actor_change_emotion,
        E::Chat => crate::world::pc_view::on_actor_chat,
        E::Skill => combat::pc_view::on_actor_skill_use,
        E::ChangeEquip => item::pc_view::on_actor_change_equip,
        E::ChangeStatus => combat::pc_view::on_player_change_status,
        E::BuffChange => crate::world::pc_view::on_actor_change_buff,
        E::CharInfoUpdate => pc::view::on_char_info_update,
        E::PlayerSizeUpdate => pc::view::on_player_size_change,
        E::Attack => combat::pc_view::on_attack,
        E::HpmpspUpdate => pc::view::on_hpmpsp_update,
        E::LevelUp => combat::pc_view::on_level_up,
        E::PlayerMode => pc::view::on_player_mode,
        E::ShowEffect => crate::world::pc_view::on_show_effect,
        E::Possession => partner::pc_view::on_actor_possession,
        E::PartyNameUpdate => social::party::on_actor_party_update,
        E::SpeedUpdate => pc::view::on_actor_speed_change,
        E::SignUpdate => social::chat::on_sign_update,
        E::RingNameUpdate => social::ring::on_actor_ring_update,
        E::WrpRankingUpdate => pc::view::on_actor_wrp_ranking_update,
        E::AttackTypeChange => combat::pc_view::on_actor_change_attack_type,
        E::PlayershopChange => social::shop::on_player_shop_change,
        E::PlayershopChangeClose => social::shop::on_player_shop_change_close,
        E::Waittype => social::chat::on_actor_change_wait_type,
        E::FurnitureSit => crate::world::pc_view::on_actor_furniture_sit,
        E::PaperChange => pc::view::on_actor_paper_change,
        E::SkillCancel => combat::pc_view::on_actor_skill_cancel,
        E::ActorSelection | E::YawUpdate | E::Teleport => return None,
    })
}

/// Routes one event to one broadcast viewer. Fictitious PCs, items and actors without a handler receive
/// nothing.
pub fn dispatch(w: &mut World, e: EventType, viewer: ActorKey, src: ActorKey, args: Option<&MapEventArgs>) {
    let Some(kind) = w.resolve(viewer).map(|a| a.rt.handler) else { return };
    match kind {
        HandlerKind::Pc(Some(sid)) => {
            if let Some(arm) = pc_arm(e) {
                arm(w, sid, src, args);
            }
        }
        HandlerKind::Mob | HandlerKind::Pet | HandlerKind::Partner | HandlerKind::Skill => match e {
            EventType::Appear => (hooks().ai.on_actor_appears)(w, viewer, src),
            EventType::Disappear => (hooks().ai.on_actor_disappears)(w, viewer, src),
            _ => (hooks().ai.on_map_event)(w, e, viewer, src, args),
        },
        HandlerKind::Pc(None) | HandlerKind::Item | HandlerKind::Null => {}
    }
}

fn kind(w: &World, a: ActorKey) -> Option<HandlerKind> {
    w.resolve(a).map(|m| m.rt.handler)
}

fn is_ai(k: HandlerKind) -> bool {
    matches!(k, HandlerKind::Mob | HandlerKind::Pet | HandlerKind::Partner | HandlerKind::Skill)
}

/// A viewer sees `mover` start moving; AI viewers only get RUN moves.
pub fn on_actor_starts_moving(
    w: &mut World,
    viewer: ActorKey,
    mover: ActorKey,
    pos: [i16; 3],
    dir: u16,
    speed: u16,
    move_type: MoveType,
) {
    match kind(w, viewer) {
        Some(HandlerKind::Pc(Some(sid))) => {
            crate::world::pc_view::on_actor_starts_moving(w, sid, mover, pos, dir, speed, move_type)
        }
        Some(k) if is_ai(k) && move_type == MoveType::RUN => (hooks().ai.on_actor_starts_moving)(w, viewer, mover, pos, dir, speed),
        _ => {}
    }
}

/// A viewer sees `mover` stop moving.
pub fn on_actor_stops_moving(w: &mut World, viewer: ActorKey, mover: ActorKey, pos: [i16; 3], dir: u16, speed: u16) {
    match kind(w, viewer) {
        Some(HandlerKind::Pc(Some(sid))) => crate::world::pc_view::on_actor_stops_moving(w, sid, mover, pos, dir, speed),
        Some(k) if is_ai(k) => (hooks().ai.on_actor_stops_moving)(w, viewer, mover, pos, dir, speed),
        _ => {}
    }
}

/// The actor was registered on its map (`success` = the register worked); PC only.
pub fn on_create(w: &mut World, actor: ActorKey, success: bool) {
    if let Some(HandlerKind::Pc(Some(sid))) = kind(w, actor) {
        pc::view::on_create(w, sid, success);
    }
}

/// The actor was teleported to `(x, y)`; PC only.
pub fn on_teleport(w: &mut World, actor: ActorKey, x: i16, y: i16) {
    if let Some(HandlerKind::Pc(Some(sid))) = kind(w, actor) {
        crate::world::pc_view::on_teleport(w, sid, x, y);
    }
}

/// The actor died.
pub fn on_die(w: &mut World, actor: ActorKey) {
    match kind(w, actor) {
        Some(HandlerKind::Pc(Some(sid))) => pc::view::on_die(w, sid),
        Some(HandlerKind::Mob) => combat::mob::on_die(w, actor),
        Some(HandlerKind::Partner) => partner::partner_on_die(w, actor),
        _ => {}
    }
}

/// An AI-driven actor is deleted.
pub fn on_delete(w: &mut World, actor: ActorKey) {
    if kind(w, actor).is_some_and(is_ai) {
        (hooks().ai.on_delete)(w, actor);
    }
}

/// A viewer receives the furniture list of a map.
pub fn on_actor_furniture_list(w: &mut World, viewer: ActorKey, list: &[ActorKey]) {
    if let Some(HandlerKind::Pc(Some(sid))) = kind(w, viewer) {
        crate::world::pc_view::on_actor_furniture_list(w, sid, list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `partial_clone` keeps only `s_actor`, `d_actor`, `skill`, `x`, `y`, `arg_type` and the affected list.
    #[test]
    fn partial_clone_resets_the_rest() {
        let a = SkillArg {
            arg_type: SkillArgType::Active,
            s_actor: 1,
            d_actor: 2,
            affected_actors: vec![ActorKey::default()],
            x: 3,
            y: 4,
            attack_type: 2,
            hp: vec![5],
            flag: vec![6],
            delay: 700,
            result: -1,
            use_mpsp: false,
            show_effect: false,
            delay_rate: 2.0,
            ..Default::default()
        };
        let c = a.partial_clone();
        assert_eq!((c.arg_type, c.s_actor, c.d_actor, c.affected_actors.len(), c.x, c.y), (SkillArgType::Active, 1, 2, 1, 3, 4));
        assert_eq!((c.attack_type, c.hp.len(), c.flag.len(), c.delay, c.result), (0, 0, 0, 0, 0));
        assert!(c.use_mpsp && c.show_effect && c.delay_rate == 1.0);
    }
}
