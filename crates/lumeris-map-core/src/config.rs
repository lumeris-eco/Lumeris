//! Map-server XML config values. `cfg()` returns the process-wide instance: set once at startup, no hot reload.
//! The XML parser lives in the map-server binary (it owns the XML dependency); this module holds the values, their
//! defaults and the rate functions.

use std::sync::OnceLock;

/// Per-level rate multipliers. Missing children keep these defaults (0 for
/// exp/quest/questgold/stamp, 1.0 for global/special).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RateOverrideItem {
    pub exp_rate: f32,
    pub quest_rate: f32,
    pub quest_gold_rate: f32,
    pub stamp_drop_rate: f32,
    pub global_drop_rate: f32,
    pub special_drop_rate: f32,
}

impl Default for RateOverrideItem {
    fn default() -> Self {
        Self {
            exp_rate: 0.0,
            quest_rate: 0.0,
            quest_gold_rate: 0.0,
            stamp_drop_rate: 0.0,
            global_drop_rate: 1.0,
            special_drop_rate: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateOverrideType {
    GmLv,
    CLevel,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub db_host: String,
    pub db_port: u16,
    pub db_user: String,
    pub db_pass: String,
    pub db_name: String,
    pub login_host: String,
    pub login_port: u16,
    pub login_pass: String,
    pub prefixes: String,
    pub api_key: String,
    pub api_port: i32,
    pub partner_ai_enabled: bool,
    pub partner_ai_base_url: String,
    pub partner_ai_api_key: String,
    pub partner_ai_model: String,
    pub partner_ai_cooldown_sec: i32,
    pub partner_ai_persona: String,
    pub partner_ai_memory_turns: i32,
    pub partner_ai_sense_radius: i32,
    pub partner_ai_proactive_enabled: bool,
    pub partner_ai_proactive_cooldown_sec: i32,
    pub partner_ai_idle_whisper_sec: i32,
    pub partner_ai_idle_whisper_chance: i32,
    pub partner_ai_hp_critical_pct: i32,
    pub partner_ai_rare_item_price: i32,
    pub vshop_closed: bool,
    pub log_level: i32,
    pub client_version: Option<String>,
    /// `None` until set; startup fails without it.
    pub language: Option<String>,
    pub db_encoding: String,
    pub client_encoding: String,
    pub atk_mastery: bool,
    pub per_map_mob_ai: bool,
    pub first_level_limit: i32,
    pub max_character_in_map_server: i32,
    pub monitor_accounts: Vec<String>,
    pub max_lv_diff_for_exp: i32,
    /// First item per `(type, value)` wins.
    pub rate_override: Vec<(RateOverrideType, i32, RateOverrideItem)>,
    pub hosted_maps: Vec<u32>,
    pub exp_rate: i32,
    pub enhance_matsuri: bool,
    pub stamp_drop_rate: i32,
    pub item_fusion_rate: i32,
    pub quest_rate: i32,
    pub quest_gold_rate: i32,
    pub warehouse_limit: i32,
    pub job_switch_reduce_item: u32,
    pub ring_fame_needed_for_emblem: i32,
    pub max_furniture_count: u32,
    pub death_penalty_base_emil: f32,
    pub death_penalty_job_emil: f32,
    pub death_penalty_base_dominion: f32,
    pub death_penalty_job_dominion: f32,
    pub sql_log: bool,
    pub quest_update_time: i32,
    pub quest_update_amount: i32,
    pub quest_points_max: i32,
    pub online_statistics: bool,
    pub statistic_page_path: String,
    pub sql_log_level: i32,
    pub multiple_drop: bool,
    pub boss_slash: bool,
    pub boss_slash_rate: i32,
    pub global_drop_rate: f32,
    pub special_drop_rate: f32,
    pub pvp_damage_rate_physic: f32,
    pub pvp_damage_rate_magic: f32,
    pub payload_rate: f32,
    pub volume_rate: f32,
    pub speed: u16,
    pub mob_amount: i32,
    pub base_magic_def: u16,
    /// intentional (client-visible): the `basePhysicDef` tag is never matched after the tag name is lower-cased,
    /// so this stays 50.
    pub base_physic_def: u16,
    pub max_physic_def: u16,
    pub max_magic_def: u16,
    pub active_special_loot: bool,
    pub boss_special_loot_rate: i32,
    pub boss_special_loot_id: u32,
    pub boss_special_loot_num: u8,
    pub nomal_mob_special_loot_rate: i32,
    pub nomal_mob_special_loot_id: u32,
    pub nomal_mob_special_loot_num: u8,
    pub active_quest_special_reward: bool,
    pub quest_special_reward_id: u32,
    pub quest_special_reward_rate: i32,
}

impl Default for Config {
    /// Default value of every setting.
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 0,
            db_host: String::new(),
            db_port: 5432,
            db_user: String::new(),
            db_pass: String::new(),
            db_name: String::new(),
            login_host: String::new(),
            login_port: 0,
            login_pass: "lumeris".into(),
            prefixes: "http://localhost".into(),
            api_key: String::new(),
            api_port: 8080,
            partner_ai_enabled: false,
            partner_ai_base_url: String::new(),
            partner_ai_api_key: String::new(),
            partner_ai_model: String::new(),
            partner_ai_cooldown_sec: 15,
            partner_ai_persona: "You are the player's loyal partner companion in a fantasy MMORPG. Stay in character, \
                                 be warm and brief."
                .into(),
            partner_ai_memory_turns: 8,
            partner_ai_sense_radius: 2000,
            partner_ai_proactive_enabled: true,
            partner_ai_proactive_cooldown_sec: 120,
            partner_ai_idle_whisper_sec: 300,
            partner_ai_idle_whisper_chance: 25,
            partner_ai_hp_critical_pct: 30,
            partner_ai_rare_item_price: 1_000_000,
            vshop_closed: false,
            log_level: 0,
            client_version: None,
            language: None,
            db_encoding: "utf-8".into(),
            client_encoding: "Shift_JIS".into(),
            atk_mastery: true,
            per_map_mob_ai: false,
            first_level_limit: 0,
            max_character_in_map_server: 2,
            monitor_accounts: Vec::new(),
            max_lv_diff_for_exp: 99,
            rate_override: Vec::new(),
            hosted_maps: Vec::new(),
            exp_rate: 0,
            enhance_matsuri: false,
            stamp_drop_rate: 100,
            item_fusion_rate: 80,
            quest_rate: 0,
            quest_gold_rate: 100,
            warehouse_limit: 100,
            job_switch_reduce_item: 10_024_500,
            ring_fame_needed_for_emblem: 300,
            max_furniture_count: 100,
            death_penalty_base_emil: 0.1,
            death_penalty_job_emil: 0.02,
            death_penalty_base_dominion: 0.1,
            death_penalty_job_dominion: 0.02,
            sql_log: true,
            quest_update_time: 24,
            quest_update_amount: 5,
            quest_points_max: 15,
            online_statistics: true,
            statistic_page_path: "index.htm".into(),
            sql_log_level: 0,
            multiple_drop: false,
            boss_slash: false,
            boss_slash_rate: 10,
            global_drop_rate: 1.0,
            special_drop_rate: 1.0,
            pvp_damage_rate_physic: 1.0,
            pvp_damage_rate_magic: 1.0,
            payload_rate: 1.0,
            volume_rate: 1.0,
            speed: 410,
            mob_amount: 1,
            base_magic_def: 50,
            base_physic_def: 50,
            max_physic_def: 90,
            max_magic_def: 90,
            active_special_loot: false,
            boss_special_loot_rate: 0,
            boss_special_loot_id: 0,
            boss_special_loot_num: 0,
            nomal_mob_special_loot_rate: 0,
            nomal_mob_special_loot_id: 0,
            nomal_mob_special_loot_num: 0,
            active_quest_special_reward: false,
            quest_special_reward_id: 0,
            quest_special_reward_rate: 0,
        }
    }
}

impl Config {
    /// The item of the given type with the largest
    /// `value` such that `0 < value <= level`.
    pub fn rate_override_for(&self, t: RateOverrideType, level: i32) -> Option<&RateOverrideItem> {
        self.rate_override
            .iter()
            .filter(|(ty, v, _)| *ty == t && *v > 0 && *v <= level)
            .max_by_key(|(_, v, _)| *v)
            .map(|(_, _, i)| i)
    }

    /// Users apply the GM-level override if present, else the character-level one.
    pub fn rate_override(&self, gm_level: i32, level: i32) -> Option<&RateOverrideItem> {
        self.rate_override_for(RateOverrideType::GmLv, gm_level)
            .or_else(|| self.rate_override_for(RateOverrideType::CLevel, level))
    }

    /// Base exp rate times the recycle and army factors; rate overrides do not apply to exp.
    pub fn calc_exp_rate(&self, recycle_factor: f32, army_exp_factor: f32) -> f32 {
        self.exp_rate as f32 / 100.0 * recycle_factor * army_exp_factor
    }

    /// Stamp drop rate, scaled by the matching override. `pc = None` = no PC.
    pub fn calc_stamp_drop_rate(&self, pc: Option<(i32, i32)>) -> f32 {
        let base = self.stamp_drop_rate as f32 / 100.0;
        match pc {
            Some((gm, lv)) => base * self.ovr(gm, lv).stamp_drop_rate,
            None => base,
        }
    }

    /// Quest exp rate, scaled by the matching override and the army factor.
    pub fn calc_quest_rate(&self, gm_level: i32, level: i32, army_quest_factor: f32) -> f32 {
        self.quest_rate as f32 / 100.0 * self.ovr(gm_level, level).quest_rate * army_quest_factor
    }

    /// Quest gold rate, scaled by the matching override.
    pub fn calc_quest_gold_rate(&self, gm_level: i32, level: i32) -> f32 {
        self.quest_gold_rate as f32 / 100.0 * self.ovr(gm_level, level).quest_gold_rate
    }

    /// Global drop rate. `pc = (gm, level, drop boost factor)`.
    pub fn calc_global_drop_rate(&self, pc: Option<(i32, i32, f32)>) -> f32 {
        match pc {
            Some((gm, lv, boost)) => self.global_drop_rate * self.ovr(gm, lv).global_drop_rate * boost,
            None => self.global_drop_rate,
        }
    }

    /// Special drop rate. `pc = (gm, level, drop boost factor)`.
    pub fn calc_special_drop_rate(&self, pc: Option<(i32, i32, f32)>) -> f32 {
        match pc {
            Some((gm, lv, boost)) => self.special_drop_rate * self.ovr(gm, lv).special_drop_rate * boost,
            None => self.special_drop_rate,
        }
    }

    /// The applied override; every factor is 1.0 when none matches.
    fn ovr(&self, gm_level: i32, level: i32) -> RateOverrideItem {
        self.rate_override(gm_level, level).copied().unwrap_or(RateOverrideItem {
            exp_rate: 1.0,
            quest_rate: 1.0,
            quest_gold_rate: 1.0,
            stamp_drop_rate: 1.0,
            global_drop_rate: 1.0,
            special_drop_rate: 1.0,
        })
    }
}

static CONFIG: OnceLock<Config> = OnceLock::new();

/// Installs the process config; false if one was already installed.
pub fn install(c: Config) -> bool {
    CONFIG.set(c).is_ok()
}

/// The installed config; defaults until `install` ran (tests).
pub fn cfg() -> &'static Config {
    CONFIG.get_or_init(Config::default)
}
