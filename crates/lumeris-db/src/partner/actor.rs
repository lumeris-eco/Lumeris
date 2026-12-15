//! Partner builders that read the partner table.

use super::{PartnerData, PartnerDb, PartnerEquipSlot};
use crate::actor::pc::MAX_SIGHT_RANGE;
use crate::actor::{ActorPartner, ActorPartnerUnit};
use crate::item::{Item, ItemDb};
use crate::persist::{PartnerEquipRow, PartnerRecord, PartnerRow};

impl ActorPartner {
    /// A partner built from its pet item. intentional: the partner id is always the item's `pet_id` (and that is
    /// what gets saved back), so no separate id is taken. `None` when the partner row is missing.
    pub fn from_data(partners: &PartnerDb, items: &ItemDb, item: &Item) -> Option<Self> {
        let pet_id = item.base_data(items).pet_id;
        let d = partners.get_partner_data(pet_id)?;
        let mut p = Self::default();
        p.partner_id = pet_id;
        p.base_data = Some(d.clone());
        p.base.name = d.name.clone();
        p.base.set_speed(410);
        p.base.status.attack_type = d.attack_type;
        p.base.sight_range = MAX_SIGHT_RANGE;
        p.base.pict_id = item.pict_id;
        Some(p)
    }

    /// A partner built from its pet item and the loaded partner, equip, cube and AI rows.
    /// `pid` and `pictid` of the row are ignored ([`Self::from_data`] takes both from the item). An unknown equip
    /// item id is skipped with a warning (never replaced by the dummy item 10000000). A duplicate AI key: the last
    /// one wins, with a warning.
    pub fn from_record(partners: &PartnerDb, items: &ItemDb, item: &Item, rec: PartnerRecord) -> Option<Self> {
        let mut p = Self::from_data(partners, items, item)?;
        let r = rec.row;
        p.actor_partner_id = r.apid;
        p.base.name = r.name;
        p.set_level(r.lv);
        p.reliability = r.tlv;
        p.reliability_exp = r.texp;
        p.rebirth = r.rb;
        // rank 1 is the lowest rank
        p.rank = r.rank.max(1);
        p.perk_point = r.perkspoints;
        (p.base.hp, p.base.max_hp, p.base.mp, p.base.max_mp, p.base.sp, p.base.max_sp) =
            (r.hp, r.maxhp, r.mp, r.maxmp, r.sp, r.maxsp);
        (p.perk0, p.perk1, p.perk2, p.perk3, p.perk4, p.perk5) = (r.perk0, r.perk1, r.perk2, r.perk3, r.perk4, r.perk5);
        (p.ai_mode, p.basic_ai_mode, p.basic_ai_mode_2) = (r.aimode, r.basicai1, r.basicai2);
        p.exp = r.exp;
        p.rank_exp = r.rankexp;
        p.next_feed_time = r.nextfeedtime;
        p.reliability_up_rate = r.reliabilityuprate;
        p.mood = r.mood;
        p.is_injured = r.injured;
        p.injury_start_time = r.injury_start;
        p.ai_slot_count = r.ai_slot_count.max(5);
        p.ai_slot_count_2 = r.ai_slot_count_2.max(5);
        p.custom_ai2_unlocked = r.custom_ai2;
        for e in rec.equips {
            if items.get(e.item_id).is_none() {
                tracing::warn!("partner {}: unknown equip item {} skipped", r.apid, e.item_id);
                continue;
            }
            // a worn piece comes back as it was put on; a row without the record is rebuilt from its id
            let mut it = e
                .item
                .as_deref()
                .and_then(|b| Item::decode(b).ok())
                .map(|(it, _)| it)
                .filter(|it| it.id == e.item_id)
                .unwrap_or_else(|| items.new_item(e.item_id, true));
            it.stack = e.count;
            match e.kind {
                1 => drop(p.equipments.insert(PartnerEquipSlot::Costume as u8, it)),
                2 => drop(p.equipments.insert(PartnerEquipSlot::Weapon as u8, it)),
                3 => p.foods.push(it),
                _ => {}
            }
        }
        for (kind, id) in rec.cubes {
            match kind {
                1 => p.equipcubes_condition.push(id),
                2 => p.equipcubes_action.push(id),
                3 => p.equipcubes_activeskill.push(id),
                4 => p.equipcubes_passiveskill.push(id),
                _ => {}
            }
        }
        for (kind, index, value) in rec.ai {
            let dup = match kind {
                1 => p.ai_conditions.insert(index, value).is_some(),
                2 => p.ai_reactions.insert(index, value).is_some(),
                3 => p.ai_intervals.insert(index, value).is_some(),
                4 => p.ai_states.insert(index, value != 0).is_some(),
                5 => p.ai_conditions_2.insert(index, value).is_some(),
                6 => p.ai_reactions_2.insert(index, value).is_some(),
                7 => p.ai_intervals_2.insert(index, value).is_some(),
                8 => p.ai_states_2.insert(index, value != 0).is_some(),
                // the free-setting rows: HP % in the low byte, the target in the high byte
                9 | 10 => {
                    let [t, h] = value.to_be_bytes();
                    if kind == 9 { &mut p.ai_free } else { &mut p.ai_free_2 }.insert(index, (h, t)).is_some()
                }
                _ => false,
            };
            if dup {
                tracing::warn!("partner {}: duplicate AI key ({kind}, {index}), last wins", r.apid);
            }
        }
        Some(p)
    }
}

impl PartnerRecord {
    /// The rows to save: the partner row, then equips COSTUME (1),
    /// WEAPON (2), each food (3); cubes by kind 1-4 in list order; AI kinds 1-10 in key order.
    pub fn capture(p: &ActorPartner) -> Self {
        let row = PartnerRow {
            apid: p.actor_partner_id,
            pid: p.partner_id,
            name: p.base.name.clone(),
            lv: p.level(),
            tlv: p.reliability,
            rb: p.rebirth,
            rank: p.rank,
            perkspoints: p.perk_point,
            perk0: p.perk0,
            perk1: p.perk1,
            perk2: p.perk2,
            perk3: p.perk3,
            perk4: p.perk4,
            perk5: p.perk5,
            aimode: p.ai_mode,
            basicai1: p.basic_ai_mode,
            basicai2: p.basic_ai_mode_2,
            hp: p.base.hp,
            maxhp: p.base.max_hp,
            mp: p.base.mp,
            maxmp: p.base.max_mp,
            sp: p.base.sp,
            maxsp: p.base.max_sp,
            nextfeedtime: p.next_feed_time,
            exp: p.exp,
            pictid: p.base.pict_id,
            reliabilityuprate: p.reliability_up_rate,
            texp: p.reliability_exp,
            rankexp: p.rank_exp,
            mood: p.mood,
            injured: p.is_injured,
            injury_start: p.injury_start_time,
            ai_slot_count: p.ai_slot_count,
            custom_ai2: p.custom_ai2_unlocked,
            ai_slot_count_2: p.ai_slot_count_2,
        };
        let eq = |kind, it: &Item, keep: bool| PartnerEquipRow {
            kind,
            item_id: it.id,
            count: it.stack,
            item: keep.then(|| {
                let mut b = Vec::new();
                it.encode(&mut b);
                b
            }),
        };
        let equips = [(1, PartnerEquipSlot::Costume), (2, PartnerEquipSlot::Weapon)]
            .into_iter()
            .filter_map(|(k, s)| p.equipments.get(&(s as u8)).map(|it| eq(k, it, true)))
            .chain(p.foods.iter().map(|it| eq(3, it, false)))
            .collect();
        let cubes = [&p.equipcubes_condition, &p.equipcubes_action, &p.equipcubes_activeskill, &p.equipcubes_passiveskill]
            .into_iter()
            .zip(1u8..)
            .flat_map(|(l, k)| l.iter().map(move |id| (k, *id)))
            .collect();
        let vals = [&p.ai_conditions, &p.ai_reactions, &p.ai_intervals];
        let vals2 = [&p.ai_conditions_2, &p.ai_reactions_2, &p.ai_intervals_2];
        let flags = |m: &std::collections::BTreeMap<u8, bool>| m.iter().map(|(i, v)| (*i, u16::from(*v))).collect::<Vec<_>>();
        let list = |ms: [&std::collections::BTreeMap<u8, u16>; 3]| ms.map(|m| m.iter().map(|(i, v)| (*i, *v)).collect::<Vec<_>>());
        let [c, r, i] = list(vals);
        let [c2, r2, i2] = list(vals2);
        let free = |m: &std::collections::BTreeMap<u8, (u8, u8)>| m.iter().map(|(i, (h, t))| (*i, u16::from_be_bytes([*t, *h]))).collect::<Vec<_>>();
        let ai = [c, r, i, flags(&p.ai_states), c2, r2, i2, flags(&p.ai_states_2), free(&p.ai_free), free(&p.ai_free_2)]
            .into_iter()
            .zip(1u8..)
            .flat_map(|(l, k)| l.into_iter().map(move |(i, v)| (k, i, v)))
            .collect();
        Self { row, equips, cubes, ai }
    }
}

impl PartnerRow {
    /// The row inserted for a new partner item: `hp=maxhp=init.hp` etc., `aimode` 1, `rank` 1 (the lowest rank), `lv`/`tlv`/perks 0
    /// as the actor defaults; the columns set nowhere here take the column defaults.
    /// `d` is the partner of the item's `pet_id`, so `pid = d.id`; `pictid` is not inserted (column default 0).
    pub fn new_for_item(d: &PartnerData) -> Self {
        let i = &d.init;
        Self {
            pid: d.id,
            name: d.name.clone(),
            aimode: 1,
            rank: 1,
            hp: i.hp,
            maxhp: i.hp,
            mp: i.mp,
            maxmp: i.mp,
            sp: i.sp,
            maxsp: i.sp,
            nextfeedtime: chrono::NaiveDate::from_ymd_opt(2000, 1, 1).and_then(|d| d.and_hms_opt(0, 0, 0)).unwrap_or_default(),
            mood: 100,
            ai_slot_count: 5,
            ai_slot_count_2: 5,
            ..Self::default()
        }
    }
}

impl ActorPartnerUnit {
    /// A unit copy of the partner `o`. The equipment map, the two skill-cube lists and `skills` are cloned:
    /// nothing writes them through the unit.
    pub fn from_partner(o: &ActorPartner) -> Self {
        let mut p = ActorPartner::default();
        p.actor_partner_id = o.actor_partner_id;
        p.partner_id = o.partner_id;
        p.base_data = o.base_data.clone();
        p.reliability = o.reliability;
        p.rank = o.rank;
        p.rebirth = o.rebirth;
        p.perk_point = o.perk_point;
        p.perk0 = o.perk0;
        p.perk1 = o.perk1;
        p.perk2 = o.perk2;
        p.perk3 = o.perk3;
        p.perk4 = o.perk4;
        p.perk5 = o.perk5;
        p.equipments = o.equipments.clone();
        p.equipcubes_activeskill = o.equipcubes_activeskill.clone();
        p.equipcubes_passiveskill = o.equipcubes_passiveskill.clone();
        p.exp = o.exp;
        p.rank_exp = o.rank_exp;
        p.reliability_exp = o.reliability_exp;
        p.skills = o.skills.clone();
        p.mood = o.mood;
        p.is_injured = o.is_injured;
        p.injury_start_time = o.injury_start_time;
        p.is_unit_mode = true;
        p.unit_level = unit_level(o);
        p.base.sight_range = o.sight_range;
        p.base.pict_id = o.pict_id;
        p.base.name = o.name.clone();
        p.base.set_speed(o.speed());
        // without base data the default attack type stays
        if let Some(d) = &o.base_data {
            p.base.status.attack_type = d.attack_type;
        }
        p.set_level(o.level());
        Self { base: p, capture_start_time: chrono::Local::now().naive_local() }
    }
}

/// Unit level: tier × 10 + reliability × 0.5 + rank, at most 30 (tier 3 from rank 8, 2 when reborn, else 1).
fn unit_level(p: &ActorPartner) -> u8 {
    let tier = if p.rank >= 8 { 3 } else if p.rebirth { 2 } else { 1 };
    (tier as f32 * 10.0 + f32::from(p.reliability) * 0.5 + f32::from(p.rank)).min(30.0) as u8
}
