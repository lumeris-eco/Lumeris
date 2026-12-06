//! Fictitious actors: static PCs, furniture and golems placed on maps by `DB/Actors/**`.
//! Golem shop sell/buy lists are not loaded from these files.
use roxmltree::Node;

use super::{Actor, ActorFurniture, ActorGolem, ActorPc, GolemType};
use crate::data::num::{enum_parse, parse_int};
use crate::data::xml::{elements, inner_text, name_lc, parse_document, parse_xml_bytes};
use crate::data::{LoadCx, LoadError, LoadStat};
use crate::global::{MotionType, PcGender, PcRace};

/// Fictitious actors per map, in file order within a map.
#[derive(Debug, Default, Clone)]
pub struct FictitiousActors {
    pub by_map: std::collections::BTreeMap<u32, Vec<Actor>>,
}

const RACE_NAMES: &[&str] = &["EMIL", "TITANIA", "DOMINION", "DEM", "NONE"];
const GENDER_NAMES: &[&str] = &["MALE", "FEMALE", "NONE"];
/// `equips` index of each tag; the map server maps them onto equip slots.
const EQUIP_TAGS: [&str; 12] = [
    "head_acce", "face_acce", "chest_acce", "upper_body", "lower_body", "back", "right_hand", "left_hand", "shoes",
    "socks", "pet", "effect",
];

fn num<T: TryFrom<i128>>(tag: &str, s: &str) -> Result<T, String> {
    parse_int(s).ok_or_else(|| format!("<{tag}>: bad number {s:?}"))
}

/// One `<Actor>` element. An unknown or missing `Type`, or any bad value, rejects only this actor: the caller skips
/// it and keeps loading the rest of the file.
fn parse_actor(node: Node) -> Result<Actor, String> {
    let ty = node.attribute("Type").ok_or("no Type attribute")?;
    let mut actor = match ty {
        "PC" => {
            let mut pc = ActorPc::new();
            pc.equips = Some([0; 12]);
            (pc.base.max_hp, pc.base.hp) = (100, 100);
            Actor::Pc(Box::new(pc))
        }
        "FI" => Actor::Furniture(Box::default()),
        "GOLEM" => Actor::Golem(Box::default()),
        _ => return Err(format!("unknown Type {ty:?}")),
    };
    for c in elements(node) {
        let tag = name_lc(c);
        let text = inner_text(c);
        let furniture = matches!(actor, Actor::Furniture(_));
        let a = &mut *actor;
        match tag.as_str() {
            "mapid" => a.map_id = num(&tag, &text)?,
            // furniture positions are world units, everything else a cell resolved by the map server
            "x" if furniture => a.x = num(&tag, &text)?,
            "y" if furniture => a.y = num(&tag, &text)?,
            "x" => (a.x, a.x2) = (-1, num(&tag, &text)?),
            "y" => (a.y, a.y2) = (-1, num(&tag, &text)?),
            // intentional: `dir * 45` wraps at 16 bits (1457 -> 29)
            "dir" => a.dir = (u32::from(num::<u16>(&tag, &text)?) * 45) as u16,
            _ => {}
        }
        match &mut actor {
            Actor::Pc(pc) => pc_child(pc, &tag, &text)?,
            Actor::Furniture(fi) => furniture_child(fi, &tag, &text)?,
            Actor::Golem(g) => golem_child(g, &tag, &text)?,
            _ => {}
        }
    }
    Ok(actor)
}

fn pc_child(pc: &mut ActorPc, tag: &str, text: &str) -> Result<(), String> {
    let n = |t: &str| -> Result<u32, String> { num(tag, t) };
    match tag {
        "name" => pc.base.name = text.to_owned(),
        // enum names or any integer; values the enum cannot hold are rejected
        "race" => {
            let v = enum_parse(text, RACE_NAMES).ok_or_else(|| format!("<race>: {text:?}"))?;
            pc.race = match v {
                4 => PcRace::None,
                _ => u8::try_from(v).ok().and_then(PcRace::from_u8).ok_or_else(|| format!("<race>: {v}"))?,
            };
        }
        "gender" => {
            let v = enum_parse(text, GENDER_NAMES).ok_or_else(|| format!("<gender>: {text:?}"))?;
            pc.gender = match v {
                2 => PcGender::None,
                _ => u8::try_from(v).ok().and_then(PcGender::from_u8).ok_or_else(|| format!("<gender>: {v}"))?,
            };
        }
        "hairstyle" => pc.set_hair_style(num(tag, text)?),
        "haircolor" => pc.set_hair_color(num(tag, text)?),
        "wig" => pc.set_wig(num(tag, text)?),
        "face" => pc.set_face(num(tag, text)?),
        "tailstyle" => pc.set_tail_style(num(tag, text)?),
        "wingstyle" => pc.set_wing_style(num(tag, text)?),
        "wingcolor" => pc.set_wing_color(num(tag, text)?),
        "trancel" => pc.trance_id = n(text)?,
        // the motion type is 16 bits wide, so larger values truncate
        "motion" => {
            pc.motion = MotionType(n(text)? as u16);
            pc.motion_loop = true;
        }
        "shoptitle" if !text.is_empty() => {
            pc.base.t_int["VirtualPlayer"] = 1;
            pc.base.t_str["VirtualPlayerShopName"] = text.to_owned();
        }
        "titlesid" => pc.a_int["Title_Subject"] = num(tag, text)?,
        "titlecid" => pc.a_int["Title_Conjunction"] = num(tag, text)?,
        "titlepid" => pc.a_int["Title_Predicate"] = num(tag, text)?,
        "eventid" => pc.base.t_int["VirtualPlayerEventID"] = num(tag, text)?,
        "emotionid" => pc.base.t_int["VirtualPlayerEmotionID"] = num(tag, text)?,
        _ => {
            if let (Some(i), Some(e)) = (EQUIP_TAGS.iter().position(|t| *t == tag), pc.equips.as_mut()) {
                e[i] = n(text)?;
            }
        }
    }
    Ok(())
}

fn furniture_child(fi: &mut ActorFurniture, tag: &str, text: &str) -> Result<(), String> {
    match tag {
        // x/y are set by the shared match above with the same parse
        "z" => fi.z = num(tag, text)?,
        "xaxis" => fi.x_axis = num(tag, text)?,
        "yaxis" => fi.y_axis = num(tag, text)?,
        "zaxis" => fi.z_axis = num(tag, text)?,
        "name" => fi.base.name = text.to_owned(),
        "motion" => fi.motion = num(tag, text)?,
        "pictid" => fi.base.pict_id = num(tag, text)?,
        "itemid" => fi.item_id = num(tag, text)?,
        _ => {}
    }
    Ok(())
}

/// No GOLEM file ships. A golem carries no mob data: `mob_id` stays 0, so the map server must not start AI for one.
fn golem_child(g: &mut ActorGolem, tag: &str, text: &str) -> Result<(), String> {
    match tag {
        "name" => g.name = text.to_owned(),
        "motion" => {
            g.motion = num(tag, text)?;
            g.motion_loop = true;
        }
        "pictid" => g.pict_id = num(tag, text)?,
        "title" => g.title = text.to_owned(),
        "shoptype" => match text.to_lowercase().as_str() {
            "sell" => g.golem_type = GolemType::Sell,
            "buy" => g.golem_type = GolemType::Buy,
            _ => {}
        },
        "aitype" => g.ai_mode = num(tag, text)?,
        _ => {}
    }
    Ok(())
}

/// One file: root `<Actors>` (case-sensitive), one actor per `<Actor>` element child.
pub fn parse_actors(text: &str, out: &mut FictitiousActors, st: &mut LoadStat) -> Result<(), String> {
    let doc = parse_document(text).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if root.tag_name().name() != "Actors" {
        return Err("root is not <Actors>".into());
    }
    for node in elements(root) {
        st.rows += 1;
        match parse_actor(node) {
            Ok(a) => {
                out.by_map.entry(a.map_id).or_default().push(a);
                st.keys += 1;
            }
            Err(e) => {
                tracing::warn!("actor skipped: {e}");
                st.errors += 1;
            }
        }
    }
    Ok(())
}

/// Loads `DB/Actors/**` (a missing directory is fatal); a file that fails to load is logged and skipped.
pub fn load(cx: &mut LoadCx) -> Result<FictitiousActors, LoadError> {
    let mut out = FictitiousActors::default();
    let mut st = LoadStat { file: "DB/Actors".into(), ..LoadStat::default() };
    for f in cx.search("DB/Actors", "*.xml", true)? {
        let r = cx.read_bytes(&f).and_then(|b| parse_xml_bytes(&b).map_err(|e| LoadError::data(&f, e.to_string())));
        if let Err(e) = r.and_then(|t| parse_actors(&t, &mut out, &mut st).map_err(|e| LoadError::data(&f, e))) {
            tracing::warn!("{e}");
            st.errors += 1;
        }
    }
    cx.report.push(st);
    Ok(out)
}
