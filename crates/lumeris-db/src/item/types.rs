//! Item enums. `ItemType` lives in `data.rs` next to its parser.

pub use super::data::ItemType;

/// Where an item sits: bag, equipment slot, DEM parts slot or warehouse. Stored as i32 in the inventory blob.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ContainerType {
    OtherWarehouse = 0,
    Body = 2,
    RightBag,
    LeftBag,
    BackBag,
    Head,
    HeadAcce,
    FaceAcce,
    Face,
    ChestAcce,
    UpperBody,
    LowerBody,
    Back,
    RightHand,
    LeftHand,
    Shoes,
    Socks,
    Pet,
    Effect,
    ExGun,
    ExSword,
    Warehouse = 30,
    GolemWarehouse = 31,
    FgWarehouse = 51,
    Head2 = 206,
    HeadAcce2,
    FaceAcce2,
    Face2,
    ChestAcce2,
    UpperBody2,
    LowerBody2,
    Back2,
    RightHand2,
    LeftHand2,
    Shoes2,
    Socks2,
    Pet2,
    EtcWeapon,
    None = -1,
}

impl ContainerType {
    /// All 39 values sorted by their value read as unsigned, so `None` (-1) is last.
    /// This is the container order inside the inventory blob.
    pub const BLOB_ORDER: [ContainerType; 39] = {
        use ContainerType::*;
        [
            OtherWarehouse,
            Body,
            RightBag,
            LeftBag,
            BackBag,
            Head,
            HeadAcce,
            FaceAcce,
            Face,
            ChestAcce,
            UpperBody,
            LowerBody,
            Back,
            RightHand,
            LeftHand,
            Shoes,
            Socks,
            Pet,
            Effect,
            ExGun,
            ExSword,
            Warehouse,
            GolemWarehouse,
            FgWarehouse,
            Head2,
            HeadAcce2,
            FaceAcce2,
            Face2,
            ChestAcce2,
            UpperBody2,
            LowerBody2,
            Back2,
            RightHand2,
            LeftHand2,
            Shoes2,
            Socks2,
            Pet2,
            EtcWeapon,
            None,
        ]
    };

    pub fn from_i32(v: i32) -> Option<Self> {
        Self::BLOB_ORDER.iter().copied().find(|c| *c as i32 == v)
    }

    /// Parses the slot names of config `<StartItem>` (`UPPER_BODY`, `BODY`, ...).
    pub fn from_name(name: &str) -> Option<Self> {
        use ContainerType::*;
        Some(match name {
            "OTHER_WAREHOUSE" => OtherWarehouse,
            "BODY" => Body,
            "RIGHT_BAG" => RightBag,
            "LEFT_BAG" => LeftBag,
            "BACK_BAG" => BackBag,
            "HEAD" => Head,
            "HEAD_ACCE" => HeadAcce,
            "FACE_ACCE" => FaceAcce,
            "FACE" => Face,
            "CHEST_ACCE" => ChestAcce,
            "UPPER_BODY" => UpperBody,
            "LOWER_BODY" => LowerBody,
            "BACK" => Back,
            "RIGHT_HAND" => RightHand,
            "LEFT_HAND" => LeftHand,
            "SHOES" => Shoes,
            "SOCKS" => Socks,
            "PET" => Pet,
            "EFFECT" => Effect,
            "EXGUN" => ExGun,
            "EXSWORD" => ExSword,
            "WAREHOUSE" => Warehouse,
            "GOLEMWAREHOUSE" => GolemWarehouse,
            "FG_WAREHOUSE" => FgWarehouse,
            "HEAD2" => Head2,
            "HEAD_ACCE2" => HeadAcce2,
            "FACE_ACCE2" => FaceAcce2,
            "FACE2" => Face2,
            "CHEST_ACCE2" => ChestAcce2,
            "UPPER_BODY2" => UpperBody2,
            "LOWER_BODY2" => LowerBody2,
            "BACK2" => Back2,
            "RIGHT_HAND2" => RightHand2,
            "LEFT_HAND2" => LeftHand2,
            "SHOES2" => Shoes2,
            "SOCKS2" => Socks2,
            "PET2" => Pet2,
            "ETC_WEAPON" => EtcWeapon,
            "NONE" => None,
            _ => return Option::None,
        })
    }

    /// The `EquipSlot` of the 14 equipment containers, matched by name: FACE and FACE_ACCE are in opposite order in
    /// the two enums.
    pub fn equip_slot(self) -> Option<EquipSlot> {
        use ContainerType::*;
        Some(match self {
            Head => EquipSlot::Head,
            HeadAcce => EquipSlot::HeadAcce,
            Face => EquipSlot::Face,
            FaceAcce => EquipSlot::FaceAcce,
            ChestAcce => EquipSlot::ChestAcce,
            UpperBody => EquipSlot::UpperBody,
            LowerBody => EquipSlot::LowerBody,
            Back => EquipSlot::Back,
            RightHand => EquipSlot::RightHand,
            LeftHand => EquipSlot::LeftHand,
            Shoes => EquipSlot::Shoes,
            Socks => EquipSlot::Socks,
            Pet => EquipSlot::Pet,
            Effect => EquipSlot::Effect,
            _ => return Option::None,
        })
    }

    /// The 13 `*2` (DEM parts) containers: strip the `2` (= value - 200), then map like [`Self::equip_slot`].
    pub fn parts_slot(self) -> Option<EquipSlot> {
        if !self.is_parts() {
            return Option::None;
        }
        Self::from_i32(self as i32 - 200)?.equip_slot()
    }

    /// BODY, RIGHT_BAG, LEFT_BAG, BACK_BAG, GOLEMWAREHOUSE: the 5 bag lists of an `Inventory`.
    pub fn is_bag(self) -> bool {
        use ContainerType::*;
        matches!(self, Body | RightBag | LeftBag | BackBag | GolemWarehouse)
    }

    /// An equipment container: HEAD..EFFECT.
    pub fn is_equip(self) -> bool {
        (6..=19).contains(&(self as i32))
    }

    /// A DEM parts container: HEAD2..PET2.
    pub fn is_parts(self) -> bool {
        (206..=218).contains(&(self as i32))
    }
}

/// Index of the equipment and parts arrays. Slot value 14 (unknown) is never used, so it has no variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EquipSlot {
    Head,
    HeadAcce,
    Face,
    FaceAcce,
    ChestAcce,
    UpperBody,
    LowerBody,
    Back,
    RightHand,
    LeftHand,
    Shoes,
    Socks,
    Pet,
    Effect,
}

impl EquipSlot {
    pub const ALL: [EquipSlot; 14] = {
        use EquipSlot::*;
        [
            Head, HeadAcce, Face, FaceAcce, ChestAcce, UpperBody, LowerBody, Back, RightHand,
            LeftHand, Shoes, Socks, Pet, Effect,
        ]
    };

    /// The equipment container of the same name.
    pub fn container(self) -> ContainerType {
        use ContainerType as C;
        match self {
            Self::Head => C::Head,
            Self::HeadAcce => C::HeadAcce,
            Self::Face => C::Face,
            Self::FaceAcce => C::FaceAcce,
            Self::ChestAcce => C::ChestAcce,
            Self::UpperBody => C::UpperBody,
            Self::LowerBody => C::LowerBody,
            Self::Back => C::Back,
            Self::RightHand => C::RightHand,
            Self::LeftHand => C::LeftHand,
            Self::Shoes => C::Shoes,
            Self::Socks => C::Socks,
            Self::Pet => C::Pet,
            Self::Effect => C::Effect,
        }
    }

    /// The parts container (`container + 200`); EFFECT has none.
    pub fn parts_container(self) -> Option<ContainerType> {
        ContainerType::from_i32(self.container() as i32 + 200).filter(|c| c.is_parts())
    }
}

macro_rules! u8_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident = $n:expr),* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum $name { $($v = $n),* }
        impl $name {
            pub fn from_u8(b: u8) -> Option<Self> {
                match b { $($n => Some(Self::$v),)* _ => None }
            }
        }
    };
}

u8_enum!(
    /// A warehouse location, a byte in the warehouse blob.
    WarehousePlace {
        Acropolis = 0, FarEast = 100, IronSouth = 110, Northan = 111, MiningCamp = 112, Morg = 113,
        FederalOfIronSouth = 114, KingdomOfNorthan = 115, Tonka = 116, MermaidsHome = 117, MaimaiCamp = 118,
        RepublicOfFarEast = 12, TowerGoesToHeaven = 13, WestFord = 14, EcoTown = 15, Current = 30, FGarden = 31,
        FGarden2 = 32,
    }
);

impl WarehousePlace {
    /// The 17 places a fresh `Inventory` creates, in insertion (= blob) order. `Current` is not one of them.
    pub const FRESH_ORDER: [WarehousePlace; 17] = {
        use WarehousePlace::*;
        [
            Acropolis,
            FederalOfIronSouth,
            FarEast,
            IronSouth,
            KingdomOfNorthan,
            MiningCamp,
            Morg,
            Northan,
            RepublicOfFarEast,
            Tonka,
            EcoTown,
            MaimaiCamp,
            MermaidsHome,
            TowerGoesToHeaven,
            WestFord,
            FGarden,
            FGarden2,
        ]
    };
}

u8_enum!(
    /// The weapon sound class of an equipment item.
    EquipSound { ShortSword = 1, Sword = 2, Rapier = 3, Claw = 4, Hammer = 6, Axe = 7, Spear = 8, Staff = 9 }
);
u8_enum!(
    /// Result of an inventory add. `Error` comes only from the warehouse add; `GoWare` is never produced by lumeris-db
    /// (the map server handles it).
    InventoryAddResult { NewIndex = 0, Stacked = 1, Mixed = 2, Error = 3, GoWare = 4 }
);
u8_enum!(
    /// Result of an inventory delete.
    InventoryDeleteResult { AllDeleted = 0, StackUpdated = 1, Error = 2 }
);
u8_enum!(
    /// Physical or magic basic enhancement.
    BasicEnhanceType { Physics = 0, Magic = 1 }
);
u8_enum!(
    /// The base stat a status enhancement raises.
    StatusEnhanceType { Str = 0, Dex = 1, Int = 2, Vit = 3, Agi = 4, Mag = 5 }
);

/// What `Inventory::get_item_by` matches: item id or slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchType {
    ItemId,
    SlotId,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_classes() {
        assert_eq!(ContainerType::Face.equip_slot(), Some(EquipSlot::Face));
        assert_eq!(
            ContainerType::FaceAcce.equip_slot(),
            Some(EquipSlot::FaceAcce)
        );
        assert_eq!(ContainerType::Face2.parts_slot(), Some(EquipSlot::Face));
        assert_eq!(ContainerType::Pet2.parts_slot(), Some(EquipSlot::Pet));
        assert_eq!(ContainerType::EtcWeapon.parts_slot(), None);
        assert_eq!(EquipSlot::Effect.parts_container(), None);
        assert_eq!(
            EquipSlot::Socks.parts_container(),
            Some(ContainerType::Socks2)
        );
        for s in EquipSlot::ALL {
            assert_eq!(s.container().equip_slot(), Some(s));
        }
        assert!(ContainerType::GolemWarehouse.is_bag() && !ContainerType::Warehouse.is_bag());
        assert!(ContainerType::Effect.is_equip() && !ContainerType::ExGun.is_equip());
    }
}
