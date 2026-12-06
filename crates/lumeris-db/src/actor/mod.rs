//! Actors: one struct per actor kind, composed through `base` + `Deref`, and `enum Actor` for heterogeneous
//! storage.

/// `Deref`/`DerefMut` to the embedded `base` struct.
macro_rules! deref_base {
    ($($ty:ty => $target:ty),* $(,)?) => {$(
        impl std::ops::Deref for $ty {
            type Target = $target;
            fn deref(&self) -> &$target {
                &self.base
            }
        }
        impl std::ops::DerefMut for $ty {
            fn deref_mut(&mut self) -> &mut $target {
                &mut self.base
            }
        }
    )*};
}

pub mod common;
pub mod dict;
pub mod element;
pub mod event;
pub mod fictitious;
pub mod job;
pub mod misc;
pub mod mob;
pub mod partner;
pub mod pc;
pub mod stamp;
pub mod vars;

use std::ops::{Deref, DerefMut};

pub use common::ActorCommon;
pub use dict::SlotDict;
pub use event::{ActorUpdate, EventSink, UpdateEvent};
pub use misc::{ActorEvent, ActorEventType, ActorFurniture, ActorItem};
pub use mob::{ActorGolem, ActorMob, ActorPet, ActorShadow, ActorSkill, GolemShopItem, GolemType, MobInfo};
pub use partner::{ActorPartner, ActorPartnerUnit};
pub use pc::{ActorPc, AnotherDetail, Appearance, KillInfo, PlayerDualJobInfo, PlayerMode, PlayerShopItem, PlayerUsingShopType};
pub use stamp::{Stamp, StampGenre};
pub use vars::{MaskFlags, MaskVars, VarHolder, VarHolderA};

use crate::global::ActorType;

/// Every variant boxed, so `Actor` is two words.
#[derive(Debug, Clone)]
pub enum Actor {
    Pc(Box<ActorPc>),
    Mob(Box<ActorMob>),
    Pet(Box<ActorPet>),
    Shadow(Box<ActorShadow>),
    Skill(Box<ActorSkill>),
    Golem(Box<ActorGolem>),
    Partner(Box<ActorPartner>),
    PartnerUnit(Box<ActorPartnerUnit>),
    Item(Box<ActorItem>),
    Event(Box<ActorEvent>),
    Furniture(Box<ActorFurniture>),
}

const _: () = assert!(size_of::<Actor>() == 2 * size_of::<usize>());

impl Actor {
    /// Actor type, derived from the variant plus the ANOTHERMOB and FURNITUREUNIT flags.
    pub fn actor_type(&self) -> ActorType {
        match self {
            Actor::Pc(_) => ActorType::Pc,
            Actor::Mob(m) if m.another => ActorType::AnotherMob,
            Actor::Mob(_) => ActorType::Mob,
            Actor::Pet(_) => ActorType::Pet,
            Actor::Shadow(s) if s.another => ActorType::AnotherMob,
            Actor::Shadow(_) => ActorType::Shadow,
            Actor::Skill(_) => ActorType::Skill,
            Actor::Golem(_) => ActorType::Golem,
            Actor::Partner(_) | Actor::PartnerUnit(_) => ActorType::Partner,
            Actor::Item(_) => ActorType::Item,
            Actor::Event(_) => ActorType::Event,
            Actor::Furniture(f) if f.unit => ActorType::FurnitureUnit,
            Actor::Furniture(_) => ActorType::Furniture,
        }
    }

    /// The mob part of any mob-family actor (mob, pet, shadow, skill object, golem).
    pub fn as_mob(&self) -> Option<&ActorMob> {
        match self {
            Actor::Mob(m) => Some(m),
            Actor::Pet(p) => Some(&p.base),
            Actor::Shadow(s) => Some(&s.base.base),
            Actor::Skill(s) => Some(&s.base),
            Actor::Golem(g) => Some(&g.base),
            _ => None,
        }
    }

    pub fn as_mob_mut(&mut self) -> Option<&mut ActorMob> {
        match self {
            Actor::Mob(m) => Some(m),
            Actor::Pet(p) => Some(&mut p.base),
            Actor::Shadow(s) => Some(&mut s.base.base),
            Actor::Skill(s) => Some(&mut s.base),
            Actor::Golem(g) => Some(&mut g.base),
            _ => None,
        }
    }

    /// The partner part of a partner or partner unit.
    pub fn as_partner(&self) -> Option<&ActorPartner> {
        match self {
            Actor::Partner(p) => Some(p),
            Actor::PartnerUnit(u) => Some(&u.base),
            _ => None,
        }
    }

    pub fn as_partner_mut(&mut self) -> Option<&mut ActorPartner> {
        match self {
            Actor::Partner(p) => Some(p),
            Actor::PartnerUnit(u) => Some(&mut u.base),
            _ => None,
        }
    }

    pub fn as_pc(&self) -> Option<&ActorPc> {
        match self {
            Actor::Pc(p) => Some(p),
            _ => None,
        }
    }

    pub fn as_pc_mut(&mut self) -> Option<&mut ActorPc> {
        match self {
            Actor::Pc(p) => Some(p),
            _ => None,
        }
    }

    /// Level: PCs, the mob family and partners report their own, everything else reports 0.
    pub fn level(&self) -> u8 {
        match self {
            Actor::Pc(p) => p.level(),
            Actor::Partner(_) | Actor::PartnerUnit(_) => self.as_partner().map_or(0, ActorPartner::level),
            _ => self.as_mob().map_or(0, |m| m.level),
        }
    }
}

impl Deref for Actor {
    type Target = ActorCommon;
    fn deref(&self) -> &ActorCommon {
        match self {
            Actor::Pc(a) => a,
            Actor::Mob(a) => a,
            Actor::Pet(a) => a,
            Actor::Shadow(a) => a,
            Actor::Skill(a) => a,
            Actor::Golem(a) => a,
            Actor::Partner(a) => a,
            Actor::PartnerUnit(a) => a,
            Actor::Item(a) => a,
            Actor::Event(a) => a,
            Actor::Furniture(a) => a,
        }
    }
}

impl DerefMut for Actor {
    fn deref_mut(&mut self) -> &mut ActorCommon {
        match self {
            Actor::Pc(a) => a,
            Actor::Mob(a) => a,
            Actor::Pet(a) => a,
            Actor::Shadow(a) => a,
            Actor::Skill(a) => a,
            Actor::Golem(a) => a,
            Actor::Partner(a) => a,
            Actor::PartnerUnit(a) => a,
            Actor::Item(a) => a,
            Actor::Event(a) => a,
            Actor::Furniture(a) => a,
        }
    }
}
