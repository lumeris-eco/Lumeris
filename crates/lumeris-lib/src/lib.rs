//! Shared protocol library: wire packet primitive, key exchange + AES, framing, client text encoding;
//! plus the pieces the login and map servers share (intern link codec, login request body, outbound queue,
//! `StartupSetting`).

pub mod crypto;
pub mod env;
pub mod frame;
pub mod handshake;
pub mod intern;
pub mod limiter;
pub mod login;
pub mod net;
pub mod outbound;
pub mod packet;
pub mod startup;
pub mod text;

pub use packet::{Packet, PacketError};
