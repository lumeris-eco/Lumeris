//! Packet builders (server packets as `fn(..) -> Vec<u8>`) and parsers (client packets as structs with `parse`). One
//! directory per game area.

pub mod capture;
pub mod combat;
pub mod content;
pub mod core;
pub mod housing;
pub mod item;
pub mod item_window;
pub mod partner;
pub mod pc;
pub mod quest;
pub mod script;
pub mod social;
pub mod timed;
pub mod world;
