//! The player character. Hooked properties are private fields with a getter and a `set_` setter; the setters post an
//! `UpdateEvent`. Everything else is a `pub` field. Fields marked "runtime" hold live state only and are never
//! persisted.

use std::collections::BTreeMap;

use chrono::NaiveDateTime;

use super::common::ActorCommon;
use super::dict::SlotDict;
use super::event::UpdateEvent;
use super::job;
use super::stamp::Stamp;
use super::vars::{MaskVars, VarHolder, VarHolderA};
use crate::econ::garden::FGarden;
use crate::econ::tamaire::{TamaireLending, TamaireRental};
use crate::global::{DATETIME_MIN, DemForm, JobType, MotionType, PcGender, PcJob, PcRace, PossessionPosition};
use crate::ids::{AccountId, ActorId, ActorKey, CharId, PartyId, RingId};
use crate::item::{Inventory, Item};
use crate::marionette::Marionette;
use crate::model::Gift;
use crate::navi::Navi;
use crate::quest::Quest;
use crate::skill::Skill;

/// Maximum sight range, in world units.
pub const MAX_SIGHT_RANGE: u32 = 8000;

/// Kind of shop the player is using.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum PlayerUsingShopType {
    #[default]
    None = 0,
    GShop = 1,
    NcShop = 2,
    GShopAction = 3,
}

/// Battle status values; `ActorPc::battle_status` stays the raw byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BattleStatus {
    Normal = 0,
    Battle = 1,
}

/// Player mode: normal, knight war sides, coliseum, WRP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum PlayerMode {
    #[default]
    Normal = 0,
    KnightWar = 1,
    ColiseumMode = 2,
    Wrp = 3,
    KnightEast = 4,
    KnightWest = 5,
    KnightSouth = 6,
    KnightNorth = 7,
    KnightFlower = 8,
    KnightRock = 9,
}

/// One player shop entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerShopItem {
    pub inventory_id: u32,
    pub item_id: u32,
    pub count: u16,
    pub price: u64,
}

/// Illusion target look. NONE / 0xFF / 0 mean "keep own".
#[derive(Debug, Clone)]
pub struct Appearance {
    pub race: PcRace,
    pub gender: PcGender,
    pub form: DemForm,
    pub tail_style: u8,
    pub wing_style: u8,
    pub wing_color: u8,
    pub hair_style: u16,
    pub hair_color: u8,
    pub wig: u16,
    pub face: u16,
    pub marionette_pict_id: u32,
    /// Keyed by equip slot value; `None` hides the slot (sends 0), an absent key keeps it.
    pub equips: BTreeMap<u8, Option<Item>>,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            race: PcRace::None,
            gender: PcGender::None,
            form: DemForm::None,
            tail_style: 0xFF,
            wing_style: 0xFF,
            wing_color: 0xFF,
            hair_style: 0,
            hair_color: 0,
            wig: 0,
            face: 0,
            marionette_pict_id: 0,
            equips: BTreeMap::new(),
        }
    }
}

/// One dual-job entry: job id, level and EXP.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerDualJobInfo {
    pub dual_job_id: u8,
    pub dual_job_level: u8,
    pub dual_job_exp: u64,
}

/// Kill-quest progress for one mob.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KillInfo {
    pub is_finish: bool,
    pub count: i32,
    pub total_count: i32,
}

#[derive(Debug, Clone)]
pub struct ActorPc {
    pub base: ActorCommon,
    /// Pending gifts.
    pub gifts: Vec<Gift>,
    /// Dual-job skills.
    pub dual_job_skills: Vec<Skill>,
    /// Current dual job id; 0 = none.
    pub dual_job_id: u8,
    /// Current dual job level.
    pub dual_job_level: u8,
    /// Every dual job the player has, by dual job id.
    pub player_dual_job_list: BTreeMap<u8, PlayerDualJobInfo>,
    /// Furniture in use (runtime).
    pub now_use_furniture_id: u32,
    /// Monster guide: mob id -> unlocked.
    pub monster_guide: BTreeMap<u32, bool>,
    /// Shop the player is using (runtime).
    pub using_shop_type: PlayerUsingShopType,
    /// Character id.
    pub char_id: CharId,
    /// Account id; the session holds the rest of the account.
    pub account_id: AccountId,
    /// PC race. Hides the shared `ActorCommon::race`, which stays NONE for a PC.
    pub race: PcRace,
    /// Gender.
    pub gender: PcGender,
    tail_style: u8,
    wing_style: u8,
    wing_color: u8,
    /// Furniture being placed (runtime).
    pub furniture_id: u32,
    /// Previous furniture id (runtime).
    pub furniture_id_old: u32,
    /// Illusion look.
    pub appearance: Appearance,
    hair_style: u16,
    hair_color: u8,
    wig: u16,
    face: u16,
    /// Current job.
    pub job: PcJob,
    /// Joint job.
    pub job_joint: PcJob,
    level: u8,
    dominion_level: u8,
    dominion_job_level: u8,
    joint_job_level: u8,
    job_level1: u8,
    job_level2x: u8,
    job_level2t: u8,
    fame: u32,
    /// Signboard text.
    pub sign: String,
    /// DEM form.
    pub form: DemForm,
    /// Cost limit, normal and dominion.
    pub cl: i16,
    pub dominion_cl: i16,
    /// EP used, normal and dominion.
    pub ep_used: i16,
    pub dominion_ep_used: i16,
    /// Tent placed by this PC (runtime).
    pub tent_actor: Option<ActorKey>,
    /// Current motion.
    pub motion: MotionType,
    /// Loop the motion.
    pub motion_loop: bool,
    /// Emotion and its loop flag, sent in the PC info packet.
    pub e_motion: u8,
    pub e_motion_loop: bool,
    /// The player is online.
    pub online: bool,
    /// Online time stamps; `None` by default (runtime).
    pub time_online: Option<Vec<NaiveDateTime>>,
    /// Trade, party, possession, ring, revive, work, mentor, equipment, partner-display and friend permissions; all
    /// true by default.
    pub can_trade: bool,
    pub can_party: bool,
    pub can_possession: bool,
    pub can_ring: bool,
    pub show_revive: bool,
    pub can_work: bool,
    pub can_mentor: bool,
    pub show_equipment: bool,
    pub can_change_partner_display: bool,
    pub can_friend: bool,
    /// Partner's current target (runtime).
    pub partner_target: Option<ActorKey>,
    /// Base stats; intelligence is stored in the `intel` column.
    pub str: u16,
    pub dex: u16,
    pub int: u16,
    pub vit: u16,
    pub agi: u16,
    pub mag: u16,
    /// Dominion base stats.
    pub dominion_str: u16,
    pub dominion_dex: u16,
    pub dominion_int: u16,
    pub dominion_vit: u16,
    pub dominion_agi: u16,
    pub dominion_mag: u16,
    stats_point: u16,
    skill_point: u16,
    skill_point2x: u16,
    skill_point2t: u16,
    dominion_stats_point: u16,
    /// Extra stat points.
    pub ex_stat_point: u16,
    /// Extra skill points.
    pub ex_skill_point: u8,
    /// Dominion reserve skill flag.
    pub dominion_reserve_skill: bool,
    /// WRP ranking.
    pub wrp_ranking: u32,
    /// Active marionette (runtime).
    pub marionette: Option<Marionette>,
    /// When the next marionette may be used; set to now when created (runtime).
    pub next_marionette_time: NaiveDateTime,
    /// Summoned pet (runtime).
    pub pet: Option<ActorKey>,
    /// Summoned partner (runtime).
    pub partner: Option<ActorKey>,
    /// Partner unit (runtime).
    pub partner_unit: Option<ActorKey>,
    /// In capture mode (runtime).
    pub is_in_capture_mode: bool,
    /// Current quest.
    pub quest: Option<Quest>,
    /// Next quest point reset.
    pub quest_next_reset_time: NaiveDateTime,
    /// EP login time.
    pub ep_login_time: NaiveDateTime,
    /// EP greeting time.
    pub ep_greeting_time: NaiveDateTime,
    /// Iris ability values keyed by ability vector id; rebuilt by the status calculation (runtime).
    pub iris_ability_values: BTreeMap<u32, i32>,
    /// Iris ability levels (runtime).
    pub iris_ability_levels: BTreeMap<u32, i32>,
    /// A fictitious (placed) PC.
    pub fictitious: bool,
    /// Last actor this PC attacked (runtime).
    pub last_attack_actor_id: ActorId,
    /// Auto-attack on (runtime).
    pub auto_attack: bool,
    /// Weapon MP-heal cap (runtime).
    pub max_heal_mp_for_weapon: i16,
    /// Possession partner slot ids for right hand, left hand, clothes and accessory (runtime).
    pub possession_partner_slot_id_in_right_hand: u32,
    pub possession_partner_slot_id_in_left_hand: u32,
    pub possession_partner_slot_id_in_clothes: u32,
    pub possession_partner_slot_id_in_accesory: u32,
    /// Possession partner item slot per position (runtime).
    pub possession_partner_item_slot: BTreeMap<PossessionPosition, u32>,
    /// Navigation tree; hydration installs the player's copy of the master tree.
    pub navi: Navi,
    /// Equip item ids; `None` except on fictitious PCs.
    pub equips: Option<[u32; 12]>,
    /// Another papers: paper id -> unlocked state.
    pub another_papers: BTreeMap<u32, AnotherDetail>,
    /// Paper in use.
    pub using_paper_id: u16,
    /// Unspent Another page EXP.
    pub page_exp: u64,
    /// Title id.
    pub player_title_id: u16,
    /// Title text.
    pub player_title: String,
    /// First name.
    pub first_name: String,
    /// Kill-quest progress per mob id.
    pub kill_list: BTreeMap<u32, KillInfo>,
    /// Player shop items (runtime).
    pub player_shop_list: SlotDict<u32, PlayerShopItem>,
    /// Skill lists: base, 2-x, reserve, 2-x first and second line, 3rd job. Slot order reaches the client.
    pub skills: SlotDict<u32, Skill>,
    pub skills2: SlotDict<u32, Skill>,
    pub skills_reserve: SlotDict<u32, Skill>,
    pub skills2_1: SlotDict<u32, Skill>,
    pub skills2_2: SlotDict<u32, Skill>,
    pub skills3: SlotDict<u32, Skill>,
    skill_point3: u16,
    job_level3: u8,
    /// Level before rebirth.
    pub level1: u8,
    /// Character size.
    pub size: u32,
    cp: u32,
    ecoin: u32,
    ncpoint: u32,
    /// Base and job EXP, dominion base and job EXP, joint job EXP.
    pub cexp: u64,
    pub jexp: u64,
    pub dominion_cexp: u64,
    pub dominion_jexp: u64,
    pub joint_jexp: u64,
    /// Explorer EXP.
    pub explorer_exp: u64,
    wrp: i32,
    gold: i64,
    /// Character slot on the account.
    pub slot: u8,
    /// Battle status (runtime).
    pub battle_status: u8,
    /// Save point map and cell.
    pub save_map: u32,
    pub save_x: u8,
    pub save_y: u8,
    /// Equipped fishing bait (runtime).
    pub equiped_bait_id: u32,
    /// Story field level sync (runtime): the stats count at most this base level; 0 = none.
    pub level_sync: u8,
    /// Inventory.
    pub inventory: Inventory,
    /// Account variables: strings, integers, longs, masks.
    pub a_str: VarHolder<String>,
    pub a_int: VarHolder<i32>,
    /// Never written nor persisted, so its three readers always see 0.
    pub a_long: VarHolder<i64>,
    pub a_mask: MaskVars,
    /// Character variables: strings, masks, integers.
    pub c_str: VarHolder<String>,
    pub c_mask: MaskVars,
    pub c_int: VarHolder<i32>,
    /// Nested account map; used only by the server-variable PC.
    pub a_dict: VarHolderA<String, VarHolderA<String, i32>>,
    /// Nested char map of integers (not persisted).
    pub ci_dict: VarHolderA<String, VarHolderA<i32, i32>>,
    /// Actor id of the possessed actor, 0 = none.
    pub possession_target: u32,
    /// Possession position (runtime).
    pub possession_position: PossessionPosition,
    /// Party.
    pub party_id: Option<PartyId>,
    /// Ring (guild).
    pub ring_id: Option<RingId>,
    /// Team, keyed by the leader's char id (runtime).
    pub team_id: Option<CharId>,
    /// Flying gardens; `fgarden` is always the active one.
    pub fgarden: Option<FGarden>,
    pub fgarden2: Option<FGarden>,
    /// Active garden number (1 or 2).
    pub active_garden_no: u8,
    /// Virtual shop points and points spent. Plain fields: no database access on read or write.
    pub vshop_points: u32,
    pub used_vshop_points: u32,
    /// Golem actor id; loading the character fills only this id.
    pub golem_id: Option<ActorId>,
    /// Current dungeon (runtime).
    pub dungeon_id: u32,
    /// Trance id.
    pub trance_id: u32,
    /// Stamp card.
    pub stamp: Stamp,
    mode: PlayerMode,
    /// NPC states: npc id -> state.
    pub npc_states: BTreeMap<u32, bool>,
    /// Tamaire lending.
    pub tamaire_lending: Option<TamaireLending>,
    /// Tamaire rental.
    pub tamaire_rental: Option<TamaireRental>,
    /// Abyss floor.
    pub abyss_floor: i32,
    /// Mentor char id.
    pub master: u32,
    /// Pupil char ids.
    pub pupilins: Vec<u32>,
    /// Pupil limit.
    pub pupilin_limit: u8,
    /// Bond teaching points.
    pub bond_teaching_point: i32,
    /// Bond achievement points.
    pub bond_achievement_point: i32,
    /// Bond first reward taken.
    pub bond_first_reward: bool,
    // Not kept: job levels for GLADIATOR / HAWKEYE / FORCEMASTER / CARDINAL, mail, first-name display, the NPC
    // show list, per-PC temp var holders, groups, dungeon difficulty and revive count, gold and CP limits, variable
    // clearing, item stats.
}

/// One entry of `ActorPc::another_papers`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AnotherDetail {
    pub lv: u8,
    /// Unlocked-piece bits.
    pub value: u64,
    // Per-paper skills are not kept: nothing reads them and they are not persisted.
}

impl Default for ActorPc {
    /// Sight range `MAX_SIGHT_RANGE`, speed 410.
    fn default() -> Self {
        let mut base = ActorCommon::default();
        base.sight_range = MAX_SIGHT_RANGE;
        base.set_speed(410);
        Self {
            base,
            gifts: Vec::new(),
            dual_job_skills: Vec::new(),
            dual_job_id: 0,
            dual_job_level: 0,
            player_dual_job_list: BTreeMap::new(),
            now_use_furniture_id: 0,
            monster_guide: BTreeMap::new(),
            using_shop_type: PlayerUsingShopType::None,
            char_id: CharId(0),
            account_id: AccountId(0),
            race: PcRace::Emil,
            gender: PcGender::Male,
            tail_style: 0,
            wing_style: 0,
            wing_color: 0,
            furniture_id: 0,
            furniture_id_old: 0,
            appearance: Appearance::default(),
            hair_style: 0,
            hair_color: 0,
            wig: 0,
            face: 0,
            job: PcJob::NOVICE,
            job_joint: PcJob::NONE,
            level: 0,
            dominion_level: 0,
            dominion_job_level: 0,
            joint_job_level: 0,
            job_level1: 0,
            job_level2x: 0,
            job_level2t: 0,
            fame: 0,
            sign: String::new(),
            form: DemForm::Normal,
            cl: 0,
            dominion_cl: 0,
            ep_used: 0,
            dominion_ep_used: 0,
            tent_actor: None,
            motion: MotionType::NONE,
            motion_loop: false,
            e_motion: 0,
            e_motion_loop: false,
            online: false,
            time_online: None,
            can_trade: true,
            can_party: true,
            can_possession: true,
            can_ring: true,
            show_revive: true,
            can_work: true,
            can_mentor: true,
            show_equipment: true,
            can_change_partner_display: true,
            can_friend: true,
            partner_target: None,
            str: 0,
            dex: 0,
            int: 0,
            vit: 0,
            agi: 0,
            mag: 0,
            dominion_str: 0,
            dominion_dex: 0,
            dominion_int: 0,
            dominion_vit: 0,
            dominion_agi: 0,
            dominion_mag: 0,
            stats_point: 0,
            skill_point: 0,
            skill_point2x: 0,
            skill_point2t: 0,
            dominion_stats_point: 0,
            ex_stat_point: 0,
            ex_skill_point: 0,
            dominion_reserve_skill: false,
            wrp_ranking: 0,
            marionette: None,
            next_marionette_time: chrono::Local::now().naive_local(),
            pet: None,
            partner: None,
            partner_unit: None,
            is_in_capture_mode: false,
            quest: None,
            quest_next_reset_time: DATETIME_MIN,
            ep_login_time: DATETIME_MIN,
            ep_greeting_time: DATETIME_MIN,
            iris_ability_values: BTreeMap::new(),
            iris_ability_levels: BTreeMap::new(),
            fictitious: false,
            last_attack_actor_id: ActorId(0),
            auto_attack: false,
            max_heal_mp_for_weapon: 0,
            possession_partner_slot_id_in_right_hand: 0,
            possession_partner_slot_id_in_left_hand: 0,
            possession_partner_slot_id_in_clothes: 0,
            possession_partner_slot_id_in_accesory: 0,
            possession_partner_item_slot: BTreeMap::new(),
            navi: Navi::default(),
            equips: None,
            another_papers: BTreeMap::new(),
            using_paper_id: 0,
            page_exp: 0,
            player_title_id: 0,
            player_title: String::new(),
            first_name: String::new(),
            kill_list: BTreeMap::new(),
            player_shop_list: SlotDict::new(),
            skills: SlotDict::new(),
            skills2: SlotDict::new(),
            skills_reserve: SlotDict::new(),
            skills2_1: SlotDict::new(),
            skills2_2: SlotDict::new(),
            skills3: SlotDict::new(),
            skill_point3: 0,
            job_level3: 0,
            level1: 0,
            size: 0,
            cp: 0,
            ecoin: 0,
            ncpoint: 0,
            cexp: 0,
            jexp: 0,
            dominion_cexp: 0,
            dominion_jexp: 0,
            joint_jexp: 0,
            explorer_exp: 0,
            wrp: 0,
            gold: 0,
            slot: 0,
            battle_status: 0,
            save_map: 0,
            save_x: 0,
            save_y: 0,
            equiped_bait_id: 0,
            level_sync: 0,
            inventory: Inventory::default(),
            a_str: VarHolder::default(),
            a_int: VarHolder::default(),
            a_long: VarHolder::default(),
            a_mask: MaskVars::default(),
            c_str: VarHolder::default(),
            c_mask: MaskVars::default(),
            c_int: VarHolder::default(),
            a_dict: VarHolderA::default(),
            ci_dict: VarHolderA::default(),
            possession_target: 0,
            possession_position: PossessionPosition::RightHand,
            party_id: None,
            ring_id: None,
            team_id: None,
            fgarden: None,
            fgarden2: None,
            active_garden_no: 1,
            vshop_points: 0,
            used_vshop_points: 0,
            golem_id: None,
            dungeon_id: 0,
            trance_id: 0,
            stamp: Stamp::default(),
            mode: PlayerMode::Normal,
            npc_states: BTreeMap::new(),
            tamaire_lending: None,
            tamaire_rental: None,
            abyss_floor: 0,
            master: 0,
            pupilins: Vec::new(),
            pupilin_limit: 1,
            bond_teaching_point: 0,
            bond_achievement_point: 0,
            bond_first_reward: false,
        }
    }
}

deref_base!(ActorPc => ActorCommon);

/// Getter and event-posting setter for plain hooked properties: the setter stores the value and posts `(event, 0)`.
macro_rules! hooked {
    ($($field:ident, $set:ident: $t:ty => $ev:ident;)*) => {
        impl ActorPc {$(
            pub fn $field(&self) -> $t {
                self.$field
            }
            pub fn $set(&mut self, v: $t) {
                self.$field = v;
                self.base.notify(UpdateEvent::$ev, 0);
            }
        )*}
    };
}

hooked! {
    tail_style, set_tail_style: u8 => CharInfo;
    wing_style, set_wing_style: u8 => CharInfo;
    wing_color, set_wing_color: u8 => CharInfo;
    hair_style, set_hair_style: u16 => CharInfo;
    hair_color, set_hair_color: u8 => CharInfo;
    wig, set_wig: u16 => CharInfo;
    face, set_face: u16 => CharInfo;
    level, set_level: u8 => Level;
    dominion_level, set_dominion_level: u8 => Level;
    dominion_job_level, set_dominion_job_level: u8 => Level;
    joint_job_level, set_joint_job_level: u8 => Level;
    job_level1, set_job_level1: u8 => Level;
    job_level2x, set_job_level2x: u8 => Level;
    job_level2t, set_job_level2t: u8 => Level;
    job_level3, set_job_level3: u8 => Level;
    stats_point, set_stats_point: u16 => StatPoint;
    dominion_stats_point, set_dominion_stats_point: u16 => StatPoint;
    skill_point, set_skill_point: u16 => StatPoint;
    skill_point2x, set_skill_point2x: u16 => StatPoint;
    skill_point2t, set_skill_point2t: u16 => StatPoint;
    skill_point3, set_skill_point3: u16 => StatPoint;
    mode, set_mode: PlayerMode => Mode;
}

/// Cap for CP, ecoin and NC points.
const POINT_CAP: u32 = 99_999_999;
/// Cap for Abyss Matter points.
pub const AM_CAP: u32 = 99_999_999;
/// Elekitel Lab grades (Part-timer, Spelunker, Elekitel Rider, Ruin Diver) and each one's Lab Point cap.
pub const LAB_CLASSES: [(&str, u32); 4] =
    [("Part-timer", 4999), ("Spelunker", 9999), ("Elekitel Rider", 14999), ("Ruin Diver", 19999)];

impl ActorPc {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn gold(&self) -> i64 {
        self.gold
    }

    /// Clamps to `0..=999_999_999_999` and always posts GOLD(0).
    pub fn set_gold(&mut self, v: i64) {
        // Assigning gold records no income/expense char vars and logs nothing; the value is only clamped.
        self.gold = v.clamp(0, 999_999_999_999);
        self.base.notify(UpdateEvent::Gold, 0);
    }

    pub fn cp(&self) -> u32 {
        self.cp
    }

    /// Clamps, then posts CP(balance) where balance is the u32-wrapped delta read as i32.
    pub fn set_cp(&mut self, v: u32) {
        let v = v.min(POINT_CAP);
        let balance = v.wrapping_sub(self.cp) as i32;
        self.cp = v;
        self.base.notify(UpdateEvent::Cp, balance);
    }

    pub fn ecoin(&self) -> u32 {
        self.ecoin
    }

    pub fn set_ecoin(&mut self, v: u32) {
        let v = v.min(POINT_CAP);
        let balance = v.wrapping_sub(self.ecoin) as i32;
        self.ecoin = v;
        self.base.notify(UpdateEvent::ECoin, balance);
    }

    pub fn ncpoint(&self) -> u32 {
        self.ncpoint
    }

    pub fn set_ncpoint(&mut self, v: u32) {
        let v = v.min(POINT_CAP);
        let balance = v.wrapping_sub(self.ncpoint) as i32;
        self.ncpoint = v;
        self.base.notify(UpdateEvent::NcPoint, balance);
    }

    pub fn wrp(&self) -> i32 {
        self.wrp
    }

    /// No clamp; posts WRP(value - old), wrapping on i32 overflow.
    pub fn set_wrp(&mut self, v: i32) {
        let balance = v.wrapping_sub(self.wrp);
        self.wrp = v;
        self.base.notify(UpdateEvent::Wrp, balance);
    }

    pub fn fame(&self) -> u32 {
        self.fame
    }

    /// intentional: fame above `i32::MAX` resets to 0 instead of clamping, and the client shows 0.
    pub fn set_fame(&mut self, v: u32) {
        self.fame = if v > i32::MAX as u32 { 0 } else { v };
    }

    pub fn job_basic(&self) -> PcJob {
        job::job_basic(self.job)
    }

    pub fn job_2x(&self) -> PcJob {
        job::job_2x(self.job)
    }

    pub fn job_2t(&self) -> PcJob {
        job::job_2t(self.job)
    }

    pub fn job_3(&self) -> PcJob {
        job::job_3(self.job)
    }

    pub fn job_type(&self) -> JobType {
        job::job_type(self.job)
    }

    pub fn rebirth(&self) -> bool {
        job::is_rebirth(self.job)
    }

    /// The base level the stats are computed at: the level, capped by a story field's level sync.
    pub fn stat_level(&self) -> u8 {
        if self.level_sync > 0 { self.level.min(self.level_sync) } else { self.level }
    }

    /// Level of the current job: the dual job level when a dual job is active, else the level of the job tier.
    pub fn current_job_level(&self) -> u8 {
        if self.dual_job_id != 0 {
            // a dual job missing from the list falls through to the job chain
            if let Some(d) = self.player_dual_job_list.get(&self.dual_job_id) {
                return d.dual_job_level;
            }
        }
        let j = self.job;
        if j == self.job_basic() {
            self.job_level1
        } else if j == self.job_2x() {
            self.job_level2x
        } else if j == self.job_2t() {
            self.job_level2t
        } else if j == self.job_3() {
            self.job_level3
        } else {
            self.job_level1
        }
    }

    /// Char var `WaitType`, truncated to u8.
    pub fn wait_type(&self) -> u8 {
        self.c_int["WaitType"] as u8
    }

    pub fn set_wait_type(&mut self, v: u8) {
        self.c_int["WaitType"] = i32::from(v);
    }

    /// Abyss Matter (AM) points, kept in the saved char var `AbyssMatter`.
    pub fn am(&self) -> u32 {
        self.c_int["AbyssMatter"].max(0) as u32
    }

    /// Adds `n` AM points, capped at [`AM_CAP`]; returns the new total.
    pub fn add_am(&mut self, n: u32) -> u32 {
        let v = self.am().saturating_add(n).min(AM_CAP);
        self.c_int["AbyssMatter"] = v as i32;
        v
    }

    /// Elekitel Lab class index into [`LAB_CLASSES`], kept in the saved char var `LabClass`.
    pub fn lab_class(&self) -> usize {
        (self.c_int["LabClass"].max(0) as usize).min(LAB_CLASSES.len() - 1)
    }

    /// Elekitel Lab Points, kept in the saved char var `LabPoints`.
    pub fn lab_points(&self) -> u32 {
        self.c_int["LabPoints"].max(0) as u32
    }

    /// Adds `n` Lab Points, capped at the class cap; returns the new total.
    pub fn add_lab_points(&mut self, n: u32) -> u32 {
        let v = self.lab_points().saturating_add(n).min(LAB_CLASSES[self.lab_class()].1);
        self.c_int["LabPoints"] = v as i32;
        v
    }

    /// Account var `RemainingQuestPoints`, truncated to u16.
    pub fn quest_remaining(&self) -> u16 {
        self.a_int["RemainingQuestPoints"] as u16
    }

    pub fn set_quest_remaining(&mut self, v: u16) {
        self.a_int["RemainingQuestPoints"] = i32::from(v);
    }

    /// Defence-war display flag, kept in temp var `DefWarShow`.
    pub fn def_war_show(&self) -> bool {
        self.base.t_int["DefWarShow"] != 0
    }

    pub fn set_def_war_show(&mut self, v: bool) {
        self.base.t_int["DefWarShow"] = i32::from(v);
    }

    /// Current mission id, from temp var `MissionID`.
    pub fn mission_id(&self) -> u32 {
        self.base.t_int["MissionID"] as u32
    }

    /// Current mission step, from temp var `MissionStep`.
    pub fn mission_step(&self) -> i32 {
        self.base.t_int["MissionStep"]
    }

    /// Number of gardens owned (0..=2).
    pub fn garden_count(&self) -> u8 {
        u8::from(self.fgarden.is_some()) + u8::from(self.fgarden2.is_some())
    }

    /// Switches to garden `no` (1 or 2); `fgarden` always holds the active garden.
    pub fn switch_garden(&mut self, no: u8) {
        if no == self.active_garden_no || !(1..=2).contains(&no) {
            return;
        }
        std::mem::swap(&mut self.fgarden, &mut self.fgarden2);
        self.active_garden_no = no;
    }

    /// Clears the iris ability values and levels.
    pub fn clear_iris_abilities(&mut self) {
        self.iris_ability_values.clear();
        self.iris_ability_levels.clear();
    }
}
