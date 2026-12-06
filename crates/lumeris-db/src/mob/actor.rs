//! Mob, pet and shadow builders that read the mob tables.

use std::sync::Arc;

use super::{MobData, MobDb};
use crate::actor::{ActorCommon, ActorMob, ActorPc, ActorPet, ActorShadow, MobInfo};
use crate::item::Item;

impl ActorMob {
    /// A mob built from its table row; `None` for an unknown id.
    pub fn from_data(mobs: &MobDb, mob_id: u32) -> Option<Self> {
        let d = mobs.mob(mob_id)?;
        let mut m = Self { base_data: Some(d.clone()), level: d.level, ..Self::default() };
        let c = &mut m.base;
        c.max_hp = d.hp;
        c.hp = d.hp;
        c.max_mp = d.mp;
        c.mp = d.mp;
        c.max_sp = d.sp;
        c.sp = d.sp;
        c.name = d.name.clone();
        c.set_speed(d.speed);
        let s = &mut c.status;
        s.attack_type = d.attack_type;
        s.aspd = d.aspd;
        s.cspd = d.cspd;
        s.def = d.def;
        s.def_add = d.def_add as i16;
        s.mdef = d.mdef;
        s.mdef_add = d.mdef_add as i16;
        (s.min_atk1, s.min_atk2, s.min_atk3) = (d.atk_min, d.atk_min, d.atk_min);
        (s.max_atk1, s.max_atk2, s.max_atk3) = (d.atk_max, d.atk_max, d.atk_max);
        s.min_matk = d.matk_min;
        s.max_matk = d.matk_max;
        s.hit_critical = d.cri;
        s.avoid_critical = d.criavd;
        s.hit_magic = d.hit_magic;
        s.avoid_magic = d.avoid_magic;
        s.hit_melee = d.hit_melee;
        s.hit_ranged = d.hit_ranged;
        s.avoid_melee = d.avoid_melee;
        s.avoid_ranged = d.avoid_ranged;
        s.undead = d.undead;
        c.race = d.race;
        c.elements = d.elements;
        c.abnormal = d.abnormal_status;
        Some(m)
    }

    /// A mob built from its table row with the stats of `info`; `None` for an unknown id.
    pub fn from_info(mobs: &MobDb, mob_id: u32, info: &MobInfo) -> Option<Self> {
        let d = mobs.mob(mob_id)?;
        let mut m = Self {
            base_data: Some(d.clone()),
            // intentional: the level comes from `info` alone, so `info.level == 0` gives level 0 (the client shows it).
            level: info.level,
            mob_range: info.range,
            base_exp: info.base_exp,
            job_exp: info.job_exp,
            drop_items: info.drop_items.clone(),
            drop_items_special: info.drop_items_special.clone(),
            ..Self::default()
        };
        let c = &mut m.base;
        c.max_hp = info.max_hp;
        c.hp = info.max_hp;
        c.max_mp = info.max_mp;
        c.mp = info.max_mp;
        c.max_sp = info.max_sp;
        c.sp = info.max_sp;
        c.name = info.name.clone();
        c.set_speed(info.speed);
        let s = &mut c.status;
        s.attack_type = info.attack_type;
        s.aspd = info.aspd;
        s.cspd = info.cspd;
        s.def = info.def;
        s.def_add = info.def_add as i16;
        s.mdef = info.mdef;
        s.mdef_add = info.mdef_add as i16;
        (s.min_atk1, s.min_atk2, s.min_atk3) = (info.atk_min, info.atk_min, info.atk_min);
        (s.max_atk1, s.max_atk2, s.max_atk3) = (info.atk_max, info.atk_max, info.atk_max);
        s.min_matk = info.matk_min;
        s.max_matk = info.matk_max;
        s.hit_critical = info.hit_critical;
        s.avoid_critical = info.avoid_critical;
        s.hit_magic = info.hit_magic;
        s.avoid_magic = info.avoid_magic;
        s.hit_melee = info.hit_melee;
        s.hit_ranged = info.hit_ranged;
        s.avoid_melee = info.avoid_melee;
        s.avoid_ranged = info.avoid_ranged;
        s.undead = info.undead;
        c.race = info.race;
        c.elements = info.elements;
        // only the 9 abnormal-status keys a mob row has; the skill-forbid entry stays 0
        c.abnormal.0[..9].copy_from_slice(&info.abnormal.0[..9]);
        Some(m)
    }

    /// The mob id; 0 without base data (skill actors, XML golems).
    pub fn mob_id(&self) -> u32 {
        self.base_data.as_ref().map_or(0, |d| d.id)
    }

    /// True for a boss row.
    pub fn boss(&self) -> bool {
        self.base_data.as_ref().is_some_and(|d| d.boss)
    }

    /// Base stats from the table row, 0 without one. They are read-only: there are no setters.
    pub fn str(&self) -> u16 {
        self.base_data.as_ref().map_or(0, |d| d.str)
    }
    pub fn dex(&self) -> u16 {
        self.base_data.as_ref().map_or(0, |d| d.dex)
    }
    pub fn int(&self) -> u16 {
        self.base_data.as_ref().map_or(0, |d| d.intel)
    }
    pub fn vit(&self) -> u16 {
        self.base_data.as_ref().map_or(0, |d| d.vit)
    }
    pub fn agi(&self) -> u16 {
        self.base_data.as_ref().map_or(0, |d| d.agi)
    }
    pub fn mag(&self) -> u16 {
        self.base_data.as_ref().map_or(0, |d| d.mag)
    }
}

/// `Item` stat indices (`Item::stats` order).
mod st {
    pub const ATK1: usize = 1;
    pub const ATK2: usize = 2;
    pub const ATK3: usize = 3;
    pub const AVOID_MELEE: usize = 6;
    pub const AVOID_RANGED: usize = 7;
    pub const DEF: usize = 9;
    pub const HIT_MELEE: usize = 13;
    pub const HIT_RANGED: usize = 14;
    pub const HP: usize = 15;
    pub const MATK: usize = 20;
    pub const MDEF: usize = 21;
    pub const MP: usize = 22;
    pub const SP: usize = 24;
    pub const ASPD: usize = 30;
    pub const CSPD: usize = 31;
}

impl ActorPet {
    /// A pet built from its table row and its pet item. Clamps the pet item's stats to the limit row in place (the
    /// item is saved with the clamped values). `None` when the pet or the fallback limit row is missing.
    pub fn new(mobs: &MobDb, mob_id: u32, pet: &mut Item) -> Option<Self> {
        let d = mobs.pet(mob_id)?;
        let l = mobs.pet_limit(mob_id)?;
        let p = &mut pet.stats;
        // compared in i64; the limit is cast back to i16
        let mut clamp = |i: usize, lim: i64| {
            if i64::from(p[i]) > lim {
                p[i] = lim as i16;
            }
            i32::from(p[i])
        };
        let hp = clamp(st::HP, l.hp.into());
        let aspd = clamp(st::ASPD, l.aspd.into());
        let cspd = clamp(st::CSPD, l.cspd.into());
        let def = clamp(st::DEF, l.def_add.into());
        let mdef = clamp(st::MDEF, l.mdef_add.into());
        let atk1 = clamp(st::ATK1, l.atk_max.into());
        let matk = clamp(st::MATK, l.matk_max.into());
        let hit_melee = clamp(st::HIT_MELEE, l.hit_melee.into());
        let hit_ranged = clamp(st::HIT_RANGED, l.hit_ranged.into());
        let avoid_melee = clamp(st::AVOID_MELEE, l.avoid_melee.into());
        let avoid_ranged = clamp(st::AVOID_RANGED, l.avoid_ranged.into());
        // MP, SP, Atk2 and Atk3 are not clamped.
        let [mp, sp, atk2, atk3] = [st::MP, st::SP, st::ATK2, st::ATK3].map(|i| i32::from(p[i]));

        let mut mob = ActorMob { base_data: Some(d.clone()), ..ActorMob::default() };
        let c = &mut mob.base;
        // i32 arithmetic, then the casts to u32 / i16 / u16 wrap
        let add_u16 = |b: u16, x: i32| (i32::from(b) + x) as u16;
        c.max_hp = (d.hp as i32).wrapping_add(hp) as u32;
        c.hp = c.max_hp;
        c.max_mp = (d.mp as i32).wrapping_add(mp) as u32;
        c.mp = c.max_mp;
        c.max_sp = (d.sp as i32).wrapping_add(sp) as u32;
        c.sp = c.max_sp;
        c.name = d.name.clone();
        c.set_speed(d.speed);
        let s = &mut c.status;
        s.attack_type = d.attack_type;
        s.aspd = (i32::from(d.aspd) + aspd) as i16;
        s.cspd = (i32::from(d.cspd) + cspd) as i16;
        s.def = d.def;
        s.def_add = (i32::from(d.def_add) + def) as i16;
        s.mdef = d.mdef;
        s.mdef_add = (i32::from(d.mdef_add) + mdef) as i16;
        s.min_atk1 = add_u16(d.atk_min, atk1);
        s.max_atk1 = add_u16(d.atk_max, atk1);
        s.min_atk2 = add_u16(d.atk_min, atk2);
        s.max_atk2 = add_u16(d.atk_max, atk2);
        s.min_atk3 = add_u16(d.atk_min, atk3);
        s.max_atk3 = add_u16(d.atk_max, atk3);
        s.min_matk = add_u16(d.matk_min, matk);
        s.max_matk = add_u16(d.matk_max, matk);
        s.hit_melee = add_u16(d.hit_melee, hit_melee);
        s.hit_ranged = add_u16(d.hit_ranged, hit_ranged);
        s.avoid_melee = add_u16(d.avoid_melee, avoid_melee);
        s.avoid_ranged = add_u16(d.avoid_ranged, avoid_ranged);
        c.sight_range = 1500;
        c.pict_id = pet.pict_id;
        Some(Self { base: mob, owner_pc: None, ride: false, limits: Some(l.clone()) })
    }
}

impl ActorShadow {
    /// A shadow of `creator`: a private all-zero `MobData` holding the creator's level. intentional: the mob's own
    /// `level` is never set, so the shadow reports level 0. The caller sets `owner_pc` to the creator.
    pub fn new(creator: &ActorPc) -> Self {
        let data = MobData { level: creator.level(), ..MobData::default() };
        let mut c = ActorCommon::default();
        let (s, cs) = (&mut c.status, &creator.status);
        s.attack_type = cs.attack_type;
        s.aspd = cs.aspd;
        s.def = cs.def;
        s.def_add = cs.def_add;
        s.mdef = cs.mdef;
        s.mdef_add = cs.mdef_add;
        (s.min_atk1, s.max_atk1) = (cs.min_atk1, cs.max_atk1);
        (s.min_atk2, s.max_atk2) = (cs.min_atk2, cs.max_atk2);
        (s.min_atk3, s.max_atk3) = (cs.min_atk3, cs.max_atk3);
        (s.min_matk, s.max_matk) = (cs.min_matk, cs.max_matk);
        s.hit_melee = cs.hit_melee;
        s.hit_ranged = cs.hit_ranged;
        s.avoid_melee = cs.avoid_melee;
        s.avoid_ranged = cs.avoid_ranged;
        c.max_hp = 1;
        c.hp = 1;
        c.sight_range = 1500;
        c.set_speed(100);
        let mob = ActorMob { base: c, base_data: Some(Arc::new(data)), ..ActorMob::default() };
        Self { base: ActorPet { base: mob, ..ActorPet::default() } }
    }

    /// The shadow's own `MobData` for the map server's writes (`range`, `id`): never the shared table row.
    pub fn data_mut(&mut self) -> &mut MobData {
        Arc::make_mut(self.base.base.base_data.get_or_insert_with(Default::default))
    }
}
