//! Id newtypes at entity boundaries. Ids inside data rows stay raw `u32`.

macro_rules! id {
    ($($(#[$m:meta])* $name:ident),* $(,)?) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
        #[repr(transparent)]
        pub struct $name(pub u32);

        impl From<u32> for $name {
            fn from(v: u32) -> Self {
                Self(v)
            }
        }
    )*};
}

id!(
    AccountId,
    CharId,
    /// Wire id the client sees; the map recycles freed ids.
    ActorId,
    ItemId,
    /// Inventory slot id (`Item::slot`).
    InvSlot,
    MobId,
    SkillId,
    MapId,
    PartyId,
    RingId,
);

/// Reference to a live actor: the wire id plus the registry generation, so a recycled id never aliases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ActorKey {
    pub id: ActorId,
    /// Not named `gen`: that is a reserved word in edition 2024.
    pub generation: u32,
}
