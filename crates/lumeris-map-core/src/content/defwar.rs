//! Defence wars per map: the war list, its packets and the enter-map info.
//! The list lives in the server var `defwarlist` (persisted by the server-var autosave).

use std::collections::BTreeMap;

use lumeris_db::event::DefWar;

use crate::ids::SessionId;
use crate::packets::content as pk;
use crate::world::World;
use crate::world::broadcast::map_pcs;

const VAR: &str = "defwarlist";

#[derive(Debug, Default)]
pub struct DefWarWorld {
    loaded: bool,
    /// map id -> wars, insertion order.
    pub list: BTreeMap<u32, Vec<DefWar>>,
}

/// Text form of the war list stored in the server var: `map:id,number,r1,r2,u1,u2,u3,u4;...|map:...`.
pub fn encode(list: &BTreeMap<u32, Vec<DefWar>>) -> String {
    list.iter()
        .map(|(m, v)| {
            let wars: Vec<String> = v
                .iter()
                .map(|d| {
                    format!(
                        "{},{},{},{},{},{},{},{}",
                        d.id, d.number, d.result1, d.result2, d.unknown1, d.unknown2, d.unknown3, d.unknown4
                    )
                })
                .collect();
            format!("{m}:{}", wars.join(";"))
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// Inverse of [`encode`]; malformed entries are skipped.
pub fn decode(s: &str) -> BTreeMap<u32, Vec<DefWar>> {
    let mut out = BTreeMap::new();
    for e in s.split('|').filter(|e| !e.is_empty()) {
        let Some((m, rest)) = e.split_once(':') else { continue };
        let Ok(m) = m.parse::<u32>() else { continue };
        let wars = rest.split(';').filter_map(|d| {
            let f: Vec<&str> = d.split(',').collect();
            let [id, n, r1, r2, u1, u2, u3, u4] = f.as_slice() else { return None };
            Some(DefWar {
                id: id.parse().ok()?,
                number: n.parse().ok()?,
                result1: r1.parse().ok()?,
                result2: r2.parse().ok()?,
                unknown1: u1.parse().ok()?,
                unknown2: u2.parse().ok()?,
                unknown3: u3.parse().ok()?,
                unknown4: u4.parse().ok()?,
            })
        });
        out.insert(m, wars.collect());
    }
    out
}

/// The war list, loaded from the server var on first use.
fn list(w: &mut World) -> &mut BTreeMap<u32, Vec<DefWar>> {
    if !w.content.defwar.loaded {
        w.content.defwar.loaded = true;
        w.content.defwar.list = w.server_vars.strs.get(VAR).map(|s| decode(s)).unwrap_or_default();
    }
    &mut w.content.defwar.list
}

fn save(w: &mut World) {
    let s = encode(&w.content.defwar.list);
    w.server_vars.strs.insert(VAR.into(), s);
}

/// True when the map has at least one war.
pub fn is_defwar(w: &mut World, map: u32) -> bool {
    list(w).get(&map).is_some_and(|v| !v.is_empty())
}

/// Adds a war to a map (script command); a war id already on the map is ignored.
pub fn add(w: &mut World, map: u32, d: DefWar) {
    let v = list(w).entry(map).or_default();
    if !v.iter().any(|x| x.id == d.id) {
        v.push(d);
    }
    save(w);
}

/// Updates a war's number and results and sends SET to the map's PCs that show defence wars. A missing war
/// or map is a no-op.
pub fn set(w: &mut World, map: u32, id: u32, number: u8, r1: u8, r2: u8) {
    let Some(d) = list(w).get_mut(&map).and_then(|v| v.iter_mut().find(|x| x.id == id)) else { return };
    d.number = number;
    d.result1 = r1;
    d.result2 = r2;
    let b = pk::defwar_set(map, d);
    if !w.maps.contains_key(&map) {
        return;
    }
    for k in map_pcs(w, map) {
        if w.pc(k).is_ok_and(|p| p.def_war_show()) {
            send_online(w, k, b.clone());
        }
    }
    save(w);
}

fn send_online(w: &mut World, k: lumeris_db::ids::ActorKey, b: Vec<u8>) {
    if w.pc(k).is_ok_and(|p| p.online)
        && let Some(sid) = w.session_of(k)
    {
        w.send(sid, b);
    }
}

fn to_map(w: &mut World, map: u32, b: Vec<u8>) {
    for k in map_pcs(w, map) {
        send_online(w, k, b.clone());
    }
}

/// Sends the war result to every PC of the map.
#[allow(clippy::too_many_arguments)]
pub fn result(w: &mut World, map: u32, r1: u8, r2: u8, exp: i32, jexp: i32, cp: i32, u: u8) {
    to_map(w, map, pk::defwar_result(r1, r2, exp, jexp, cp, u));
}

/// Sends one map's war state to its PCs.
pub fn state(w: &mut World, map: u32, rate: u8) {
    to_map(w, map, pk::defwar_state(map, rate));
}

/// Sends the states of several maps: each listed map gets the whole list.
pub fn states(w: &mut World, rates: &[(u32, u8)]) {
    let b = pk::defwar_states(rates);
    for (map, _) in rates {
        to_map(w, *map, b.clone());
    }
}

/// Removes every war of one map.
pub fn map_clear(w: &mut World, map: u32) {
    if let Some(v) = list(w).get_mut(&map) {
        v.clear();
    }
    save(w);
}

/// Removes every war of every map.
pub fn all_clear(w: &mut World) {
    list(w).values_mut().for_each(Vec::clear);
    save(w);
}

/// Enter-map step: sends INFO when the map has wars and the PC shows defence wars (called from
/// `pc::map_loaded`).
pub fn send_info_on_enter(w: &mut World, sid: SessionId) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Ok((map, show)) = w.pc(k).map(|p| (p.map_id, p.def_war_show())) else { return };
    if show && is_defwar(w, map) {
        let b = pk::defwar_info(list(w).get(&map).map_or(&[][..], Vec::as_slice));
        w.send(sid, b);
    }
}
