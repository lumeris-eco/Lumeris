//! `Config/LumerisMap.xml` parser. Element names are matched lower-cased and non-elements are skipped; any parse error
//! is fatal instead of silently dropping the rest of the file.

use std::path::Path;
use std::str::FromStr;

use anyhow::{Context, Result, anyhow, bail};
use roxmltree::Node;
use lumeris_map_core::config::{Config, RateOverrideItem, RateOverrideType};

/// Reads and parses the map server config file at `path`.
pub fn load(path: &Path) -> Result<Config> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text).with_context(|| format!("parsing {}", path.display()))
}

/// Container overrides (XML stays the base): `LUMERIS_DB_*`, the login link (`LUMERIS_LOGIN_HOST`/`_PORT`,
/// `LUMERIS_LINK_PASSWORD`) and `LUMERIS_PUBLIC_HOST`, the `<Host>` handed to clients.
pub fn apply_env(c: &mut Config, get: impl Fn(&str) -> Option<String>) -> Result<()> {
    use lumeris_lib::env::set;
    set(&get, "LUMERIS_DB_HOST", &mut c.db_host)?;
    set(&get, "LUMERIS_DB_PORT", &mut c.db_port)?;
    set(&get, "LUMERIS_DB_NAME", &mut c.db_name)?;
    set(&get, "LUMERIS_DB_USER", &mut c.db_user)?;
    set(&get, "LUMERIS_DB_PASSWORD", &mut c.db_pass)?;
    set(&get, "LUMERIS_LOGIN_HOST", &mut c.login_host)?;
    set(&get, "LUMERIS_LOGIN_PORT", &mut c.login_port)?;
    set(&get, "LUMERIS_LINK_PASSWORD", &mut c.login_pass)?;
    set(&get, "LUMERIS_PUBLIC_HOST", &mut c.host)?;
    Ok(())
}

pub fn parse(text: &str) -> Result<Config> {
    let doc = roxmltree::Document::parse(text.trim_start_matches('\u{feff}'))?;
    let root = doc.root_element();
    // The root element name is case-sensitive.
    if root.tag_name().name() != "LumerisMap" {
        bail!("root element is <{}>, expected <LumerisMap>", root.tag_name().name());
    }
    let mut c = Config::default();
    for e in root.children().filter(Node::is_element) {
        let tag = e.tag_name().name().to_lowercase();
        let ctx = || format!("<{}>", e.tag_name().name());
        let t = || inner_text(e);
        match tag.as_str() {
            "host" => c.host = t(),
            "port" => c.port = num(e).with_context(ctx)?,
            "dbtype" => {
                num::<i32>(e).with_context(ctx)?;
            }
            "dbhost" => c.db_host = t(),
            "dbport" => c.db_port = num(e).with_context(ctx)?,
            "dbuser" => c.db_user = t(),
            "dbpass" => c.db_pass = t(),
            "dbname" => c.db_name = t(),
            "loginhost" => c.login_host = t(),
            "loginport" => c.login_port = num(e).with_context(ctx)?,
            "loginpass" => c.login_pass = t(),
            "prefixes" => c.prefixes = t(),
            "apikey" => c.api_key = t(),
            "apiport" => c.api_port = num(e).with_context(ctx)?,
            "partneraienabled" => c.partner_ai_enabled = bool_parse(e).with_context(ctx)?,
            "partneraibaseurl" => c.partner_ai_base_url = t(),
            "partneraiapikey" => c.partner_ai_api_key = t(),
            "partneraimodel" => c.partner_ai_model = t(),
            "partneraicooldownsec" => c.partner_ai_cooldown_sec = num(e).with_context(ctx)?,
            "partneraipersona" => c.partner_ai_persona = t(),
            "partneraimemoryturns" => c.partner_ai_memory_turns = num(e).with_context(ctx)?,
            "partneraisenseradius" => c.partner_ai_sense_radius = num(e).with_context(ctx)?,
            "partneraiproactiveenabled" => c.partner_ai_proactive_enabled = bool_parse(e).with_context(ctx)?,
            "partneraiproactivecooldownsec" => c.partner_ai_proactive_cooldown_sec = num(e).with_context(ctx)?,
            "partneraiidlewhispersec" => c.partner_ai_idle_whisper_sec = num(e).with_context(ctx)?,
            "partneraiidlewhisperchance" => c.partner_ai_idle_whisper_chance = num(e).with_context(ctx)?,
            "partneraihpcriticalpct" => c.partner_ai_hp_critical_pct = num(e).with_context(ctx)?,
            "partnerairareitemprice" => c.partner_ai_rare_item_price = num(e).with_context(ctx)?,
            "vshopclosed" => c.vshop_closed = bool_parse(e).with_context(ctx)?,
            "loglevel" => c.log_level = num(e).with_context(ctx)?,
            "clientversion" => c.client_version = Some(t()),
            "language" => c.language = Some(t()),
            "dbencoding" => c.db_encoding = t(),
            "clientencoding" => c.client_encoding = t(),
            "atkmastery" => c.atk_mastery = is_one(e),
            "permapmobai" => c.per_map_mob_ai = is_one(e),
            "levellimit" => c.first_level_limit = num(e).with_context(ctx)?,
            "maxsameplayerinmapserver" => c.max_character_in_map_server = num(e).with_context(ctx)?,
            // one account per line: split on '\n', remove '\r', '\t' and ' ', drop empty lines.
            "monitoraccounts" => c.monitor_accounts.extend(
                t().split('\n').map(|l| l.replace(['\r', '\t', ' '], "")).filter(|l| !l.is_empty()),
            ),
            "maxlvdiffforexp" => c.max_lv_diff_for_exp = num(e).with_context(ctx)?,
            "rateoverride" => rate_override(&mut c, e).with_context(ctx)?,
            "hostedmaps" => {
                for m in e.children().filter(Node::is_element) {
                    if m.tag_name().name().eq_ignore_ascii_case("mapid") {
                        c.hosted_maps.push(num(m).context("<mapID>")?);
                    }
                }
            }
            "exprate" => c.exp_rate = num(e).with_context(ctx)?,
            "enhancematsuri" => c.enhance_matsuri = bool_parse(e).with_context(ctx)?,
            "stampdroprate" => c.stamp_drop_rate = num(e).with_context(ctx)?,
            "itemfusionrate" => c.item_fusion_rate = num(e).with_context(ctx)?,
            "questrate" => c.quest_rate = num(e).with_context(ctx)?,
            "questgoldrate" => c.quest_gold_rate = num(e).with_context(ctx)?,
            "warehouselimit" => c.warehouse_limit = num(e).with_context(ctx)?,
            // The protocol version is always ECO18; any other value is ignored with a warning.
            "version" if t().trim() != "ECO18" => tracing::warn!("<Version>{}</Version> ignored: ECO18 only", t()),
            "jobswitchreduceitem" => c.job_switch_reduce_item = num(e).with_context(ctx)?,
            "ringfameneededforemblem" => c.ring_fame_needed_for_emblem = num(e).with_context(ctx)?,
            "maxfurniturecount" => c.max_furniture_count = num(e).with_context(ctx)?,
            "deathpenaltybaseemil" => c.death_penalty_base_emil = pct(e).with_context(ctx)?,
            "deathpenaltyjobemil" => c.death_penalty_job_emil = pct(e).with_context(ctx)?,
            "deathpenaltybasedominion" => c.death_penalty_base_dominion = pct(e).with_context(ctx)?,
            "deathpenaltyjobdominion" => c.death_penalty_job_dominion = pct(e).with_context(ctx)?,
            "sqllog" => c.sql_log = is_one(e),
            "questupdatetime" => c.quest_update_time = num(e).with_context(ctx)?,
            "questupdateamount" => c.quest_update_amount = num(e).with_context(ctx)?,
            "questpointsmax" => c.quest_points_max = num(e).with_context(ctx)?,
            "onlinestatistic" => c.online_statistics = num::<i32>(e).with_context(ctx)? == 1,
            "statisticpagepath" => c.statistic_page_path = t(),
            "sqlloglevel" => c.sql_log_level = num(e).with_context(ctx)?,
            "multipledrop" => c.multiple_drop = is_one(e),
            "bossslash" => c.boss_slash = is_one(e),
            "bossslashrate" => c.boss_slash_rate = num(e).with_context(ctx)?,
            "globaldroprate" => c.global_drop_rate = pct(e).with_context(ctx)?,
            "specialdroprate" => c.special_drop_rate = pct(e).with_context(ctx)?,
            "pvpdamageratephysic" => c.pvp_damage_rate_physic = pct(e).with_context(ctx)?,
            "pvpdamageratemagic" => c.pvp_damage_rate_magic = pct(e).with_context(ctx)?,
            "payloadrate" => c.payload_rate = pct(e).with_context(ctx)?,
            "volumerate" => c.volume_rate = pct(e).with_context(ctx)?,
            "speed" => c.speed = num(e).with_context(ctx)?,
            "mobamount" => c.mob_amount = num(e).with_context(ctx)?,
            "basemagicdef" => c.base_magic_def = num(e).with_context(ctx)?,
            // intentional, and visible to players: `basephysicdef` is not read, so it falls through to the ignored
            // default and the base physical defence keeps its default value.
            "maxphysicdef" => c.max_physic_def = num(e).with_context(ctx)?,
            "maxmagicdef" => c.max_magic_def = num(e).with_context(ctx)?,
            "activespecialloot" => c.active_special_loot = bool_parse(e).with_context(ctx)?,
            "bossspeciallootrate" => c.boss_special_loot_rate = num(e).with_context(ctx)?,
            "bossspeciallootid" => c.boss_special_loot_id = num(e).with_context(ctx)?,
            "bossspeciallootnum" => c.boss_special_loot_num = num(e).with_context(ctx)?,
            "nomalmobspeciallootrate" => c.nomal_mob_special_loot_rate = num(e).with_context(ctx)?,
            "nomalmobspeciallootid" => c.nomal_mob_special_loot_id = num(e).with_context(ctx)?,
            "nomalmobspeciallootnum" => c.nomal_mob_special_loot_num = num(e).with_context(ctx)?,
            "activequestspecialreward" => c.active_quest_special_reward = bool_parse(e).with_context(ctx)?,
            "questspecialrewardid" => c.quest_special_reward_id = num(e).with_context(ctx)?,
            "questspecialrewardrate" => c.quest_special_reward_rate = num(e).with_context(ctx)?,
            _ => {}
        }
    }
    Ok(c)
}

/// One `<RateOverride>` element: `type` gmlv/clv (anything else = gmlv); the first element of a
/// `(type, value)` pair wins.
fn rate_override(c: &mut Config, e: Node) -> Result<()> {
    let t = match e.attribute("type").ok_or_else(|| anyhow!("missing type"))?.to_lowercase().as_str() {
        "clv" => RateOverrideType::CLevel,
        _ => RateOverrideType::GmLv,
    };
    let v: i32 = e.attribute("value").ok_or_else(|| anyhow!("missing value"))?.trim().parse()?;
    if c.rate_override.iter().any(|(ty, val, _)| *ty == t && *val == v) {
        return Ok(());
    }
    let mut item = RateOverrideItem::default();
    for k in e.children().filter(Node::is_element) {
        let slot = match k.tag_name().name().to_lowercase().as_str() {
            "exprate" => &mut item.exp_rate,
            "questrate" => &mut item.quest_rate,
            "questgoldrate" => &mut item.quest_gold_rate,
            "stampdroprate" => &mut item.stamp_drop_rate,
            "globaldroprate" => &mut item.global_drop_rate,
            "specialdroprate" => &mut item.special_drop_rate,
            _ => continue,
        };
        *slot = pct(k)?;
    }
    c.rate_override.push((t, v, item));
    Ok(())
}

/// The text of every descendant, concatenated.
fn inner_text(e: Node) -> String {
    e.descendants().filter(Node::is_text).filter_map(|n| n.text()).collect()
}

/// The element text parsed as `T`: surrounding whitespace allowed, out of range is an error.
fn num<T: FromStr>(e: Node) -> Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let t = inner_text(e);
    t.trim().parse().with_context(|| format!("bad number {t:?}"))
}

/// A percentage: the text parsed as i32, then divided by 100 as f32.
fn pct(e: Node) -> Result<f32> {
    Ok(num::<i32>(e)? as f32 / 100.0)
}

/// Trimmed, case-insensitive `True`/`False`.
fn bool_parse(e: Node) -> Result<bool> {
    let t = inner_text(e);
    match t.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => bail!("bad bool {t:?}"),
    }
}

/// The element text is exactly `1` (no trimming).
fn is_one(e: Node) -> bool {
    inner_text(e) == "1"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(body: &str) -> Result<Config> {
        parse(&format!("<LumerisMap>{body}</LumerisMap>"))
    }

    #[test]
    fn no_exp_rate() {
        assert_eq!(cfg("").unwrap().exp_rate, 0);
    }

    #[test]
    fn base_physic_def_ignored() {
        assert_eq!(cfg("<basePhysicDef>70</basePhysicDef>").unwrap().base_physic_def, 50);
    }

    #[test]
    fn config_atk_mastery() {
        assert!(!cfg("<AtkMastery>0</AtkMastery>").unwrap().atk_mastery);
        assert!(cfg("").unwrap().atk_mastery);
    }

    #[test]
    fn rate_override_defaults() {
        let c = cfg(r#"<RateOverride type="gmlv" value="60"><EXPRate>200</EXPRate></RateOverride>"#).unwrap();
        let o = c.rate_override(100, 1).unwrap();
        assert_eq!(o.exp_rate, 2.0);
        assert_eq!(o.quest_rate, 0.0);
        assert_eq!(o.global_drop_rate, 1.0);
    }

    #[test]
    fn gm_level_override_wins() {
        let c = cfg(concat!(
            r#"<RateOverride type="gmlv" value="20"><QuestRate>50</QuestRate></RateOverride>"#,
            r#"<RateOverride type="gmlv" value="60"><QuestRate>70</QuestRate></RateOverride>"#,
            r#"<RateOverride type="clv" value="60"><QuestRate>90</QuestRate></RateOverride>"#,
            r#"<RateOverride type="gmlv" value="20"><QuestRate>10</QuestRate></RateOverride>"#,
        ))
        .unwrap();
        assert_eq!(c.rate_override(40, 70).unwrap().quest_rate, 0.5);
        assert_eq!(c.rate_override(0, 70).unwrap().quest_rate, 0.9);
    }

    #[test]
    fn config_monitor_accounts() {
        let c = cfg("<MonitorAccounts>\n  a b\n\tc\n</MonitorAccounts>").unwrap();
        assert_eq!(c.monitor_accounts, ["ab", "c"]);
    }

    #[test]
    fn bad_port_fatal() {
        assert!(cfg("<Port>abc</Port>").is_err());
    }

    #[test]
    fn language_case_sensitive() {
        let c = cfg("<language>english</language>").unwrap();
        assert!(lumeris_map_core::l10n::by_name(c.language.as_deref().unwrap_or("")).is_none());
    }

    #[test]
    fn env_overrides() {
        let base = || cfg("<Host>127.0.0.1</Host><dbport>5433</dbport><loginHost>127.0.0.1</loginHost><LoginPass>xmlsecret</LoginPass>").unwrap();
        let mut c = base();
        let env = |k: &str| {
            Some(match k {
                "LUMERIS_DB_HOST" => "postgres",
                "LUMERIS_DB_PORT" => "5432",
                "LUMERIS_DB_NAME" => "game",
                "LUMERIS_DB_USER" => "lumeris",
                "LUMERIS_DB_PASSWORD" => "dbsecret",
                "LUMERIS_LOGIN_HOST" => "login",
                "LUMERIS_LOGIN_PORT" => "12011",
                "LUMERIS_LINK_PASSWORD" => "linksecret",
                "LUMERIS_PUBLIC_HOST" => "10.211.55.2",
                _ => return None,
            }
            .to_owned())
        };
        apply_env(&mut c, env).unwrap();
        assert_eq!((c.db_host.as_str(), c.db_port, c.db_name.as_str()), ("postgres", 5432, "game"));
        assert_eq!((c.db_user.as_str(), c.db_pass.as_str()), ("lumeris", "dbsecret"));
        assert_eq!((c.login_host.as_str(), c.login_port, c.login_pass.as_str()), ("login", 12011, "linksecret"));
        assert_eq!(c.host, "10.211.55.2");
        // unset variables keep the XML value
        let mut c = base();
        apply_env(&mut c, |_| None).unwrap();
        assert_eq!((c.host.as_str(), c.db_port, c.login_pass.as_str()), ("127.0.0.1", 5433, "xmlsecret"));
        assert!(apply_env(&mut base(), |k| (k == "LUMERIS_LOGIN_PORT").then(|| "x".into())).is_err());
    }

    /// The compose deployment's config file parses.
    #[test]
    fn docker_config() {
        let c = load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docker/config/LumerisMap.xml")).unwrap();
        assert_eq!((c.port, c.db_port, c.login_host.as_str()), (12002, 5432, "login"));
        assert!(!c.online_statistics);
        assert!(c.hosted_maps.len() > 1000);
    }

    #[test]
    fn shipped_config_parses() {
        let Some(p) = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .map(|a| a.join("run/Config/LumerisMap.xml"))
            .find(|p| p.is_file())
        else {
            eprintln!("run/ missing: skipped");
            return;
        };
        let c = parse(&std::fs::read_to_string(&p).unwrap()).unwrap();
        assert_eq!(c.port, 12002);
        assert_eq!(c.language.as_deref(), Some("English"));
        assert_eq!(c.client_encoding, "Shift_JIS");
        assert!(c.sql_log);
        assert!(c.hosted_maps.len() > 1000);
    }
}
