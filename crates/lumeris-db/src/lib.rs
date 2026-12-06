//! Domain model, game-data loaders, blob codecs and PostgreSQL persistence.

pub mod actor;
pub mod announce;
pub mod bitmask;
pub mod buff;
pub mod data;
pub mod econ;
pub mod event;
pub mod exp;
pub mod global;
pub mod ids;
pub mod iris;
pub mod item;
pub mod map;
pub mod marionette;
pub mod mob;
pub mod model;
pub mod navi;
pub mod npc;
pub mod partner;
pub mod persist;
pub mod pg;
pub mod quest;
pub mod skill;
pub mod social;
pub mod status;
pub mod theater;
pub mod title;
pub mod treasure;

pub use data::{GameData, gd, install};

// Everything can cross tasks; the installed data can be shared.
const _: () = {
    const fn send<T: Send + 'static>() {}
    const fn sync<T: Sync>() {}
    send::<actor::Actor>();
    send::<actor::ActorPc>();
    send::<persist::CharSave>();
    send::<GameData>();
    sync::<GameData>();
};
