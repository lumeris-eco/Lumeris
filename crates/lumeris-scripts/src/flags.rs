//! `BitMask<T>` flag enums of the quest and world records used by these scripts (one `MaskFlags` impl each; the
//! stored mask key is the enum name).

use lumeris_db::actor::MaskFlags;

macro_rules! flags {
    ($(#[$m:meta])* $name:ident { $($v:ident = $bits:expr),* $(,)? }) => {
        $(#[$m])*
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($v = $bits),* }
        impl MaskFlags for $name {
            const KEY: &'static str = stringify!($name);
            fn bits(self) -> i32 {
                self as i32
            }
        }
    };
}

flags! {
    /// Sage Leader's Request quest record.
    Magic_Book { KnowledgeBookGiven = 0x1, MagicBookGiven = 0x2 }
}

flags! {
    /// Technical jobs job-change record (its first two flags).
    Technique { OutfitGiven = 0x1, HeardExplanation = 0x2 }
}

flags! {
    /// Katy quest series record, Anzu part.
    Neko_06 {
        GotAnzu = 0x1, AnzuQuestStarted = 0x2, TalkedToTito = 0x80, SearchAis = 0x100, TalkedToEmil = 0x200,
        TalkedToMarsha = 0x400,
    }
}

flags! {
    /// Dual job quest record.
    DJQuest { SwitchStarted = 0x80, SwitchBossDone = 0x100 }
}

flags! {
    /// ECO Town world record.
    ECOchen { AfterWaterDragon = 0x2 }
}
