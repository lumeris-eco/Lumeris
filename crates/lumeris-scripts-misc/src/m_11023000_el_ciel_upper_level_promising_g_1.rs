//! El Ciel (upper and lower levels): townsfolk, shops and boards whose click only ends the dialog.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- El Ciel (Upper Level) (map 11023000) ---------------------------------------------------------------------------

/// Promising Girl (11002426), El Ciel (Upper Level) (map 11023000): ends the dialog.
pub const PROMISING_GIRL: EventDef = event_def(
    11002426,
    "Script.M11023000.S11002426",
    EventKind::Npc,
    nothing,
);

/// Serious Girl (11002425), El Ciel (Upper Level) (map 11023000): ends the dialog.
pub const SERIOUS_GIRL: EventDef = event_def(
    11002425,
    "Script.M11023000.S11002425",
    EventKind::Npc,
    nothing,
);

/// Tower-Loving Man (11002303), El Ciel (Upper Level) (map 11023000): ends the dialog.
pub const TOWER_LOVING_MAN: EventDef = event_def(
    11002303,
    "Script.M11023000.S11002303",
    EventKind::Npc,
    nothing,
);

/// Unserious Girl (11002427), El Ciel (Upper Level) (map 11023000): ends the dialog.
pub const UNSERIOUS_GIRL: EventDef = event_def(
    11002427,
    "Script.M11023000.S11002427",
    EventKind::Npc,
    nothing,
);

// ---- El Ciel (Lower Level) (map 11024000) ---------------------------------------------------------------------------

/// Al-Shar Message Board (12001246), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const AL_SHAR_MESSAGE_BOARD_A: EventDef = event_def(
    12001246,
    "Script.M11024000.S12001246",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Message Board (12001247), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const AL_SHAR_MESSAGE_BOARD_B: EventDef = event_def(
    12001247,
    "Script.M11024000.S12001247",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Message Board (12001248), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const AL_SHAR_MESSAGE_BOARD_C: EventDef = event_def(
    12001248,
    "Script.M11024000.S12001248",
    EventKind::Npc,
    nothing,
);

/// Al-Shar Message Board (12001249), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const AL_SHAR_MESSAGE_BOARD_D: EventDef = event_def(
    12001249,
    "Script.M11024000.S12001249",
    EventKind::Npc,
    nothing,
);

/// Appraiser (11002284), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const APPRAISER: EventDef = event_def(
    11002284,
    "Script.M11024000.S11002284",
    EventKind::Npc,
    nothing,
);

/// Blacksmith Clerk (11002291), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const BLACKSMITH_CLERK: EventDef = event_def(
    11002291,
    "Script.M11024000.S11002291",
    EventKind::Npc,
    nothing,
);

/// Cathedral Envoy (11002413), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const CATHEDRAL_ENVOY_A: EventDef = event_def(
    11002413,
    "Script.M11024000.S11002413",
    EventKind::Npc,
    nothing,
);

/// Cathedral Envoy (11002414), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const CATHEDRAL_ENVOY_B: EventDef = event_def(
    11002414,
    "Script.M11024000.S11002414",
    EventKind::Npc,
    nothing,
);

/// Cathedral Envoy (11002415), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const CATHEDRAL_ENVOY_C: EventDef = event_def(
    11002415,
    "Script.M11024000.S11002415",
    EventKind::Npc,
    nothing,
);

/// Fortune Telling Shop (11002286), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const FORTUNE_TELLING_SHOP: EventDef = event_def(
    11002286,
    "Script.M11024000.S11002286",
    EventKind::Npc,
    nothing,
);

/// Fruit-Selling Taitania Merchant (11002293), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const FRUIT_SELLING_TAITANIA_MERCHANT: EventDef = event_def(
    11002293,
    "Script.M11024000.S11002293",
    EventKind::Npc,
    nothing,
);

/// Handyman Taitania Merchant (11002285), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const HANDYMAN_TAITANIA_MERCHANT: EventDef = event_def(
    11002285,
    "Script.M11024000.S11002285",
    EventKind::Npc,
    nothing,
);

/// Helhain Hair Salon (11002294), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const HELHAIN_HAIR_SALON: EventDef = event_def(
    11002294,
    "Script.M11024000.S11002294",
    EventKind::Npc,
    nothing,
);

/// Impatient Misha (11002298), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const IMPATIENT_MISHA: EventDef = event_def(
    11002298,
    "Script.M11024000.S11002298",
    EventKind::Npc,
    nothing,
);

/// Inattentive Brother (11002305), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const INATTENTIVE_BROTHER: EventDef = event_def(
    11002305,
    "Script.M11024000.S11002305",
    EventKind::Npc,
    nothing,
);

/// Introverted Klaus (11002297), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const INTROVERTED_KLAUS: EventDef = event_def(
    11002297,
    "Script.M11024000.S11002297",
    EventKind::Npc,
    nothing,
);

/// Item Box (12001250), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const ITEM_BOX_A: EventDef = event_def(
    12001250,
    "Script.M11024000.S12001250",
    EventKind::Npc,
    nothing,
);

/// Item Box (12001252), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const ITEM_BOX_B: EventDef = event_def(
    12001252,
    "Script.M11024000.S12001252",
    EventKind::Npc,
    nothing,
);

/// Item Refiner (11002295), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const ITEM_REFINER: EventDef = event_def(
    11002295,
    "Script.M11024000.S11002295",
    EventKind::Npc,
    nothing,
);

/// Item Ticket Exchanger (12001251), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const ITEM_TICKET_EXCHANGER_A: EventDef = event_def(
    12001251,
    "Script.M11024000.S12001251",
    EventKind::Npc,
    nothing,
);

/// Item Ticket Exchanger (12001253), El Ciel (Lower Level) (map 11024000): ends the dialog.
pub const ITEM_TICKET_EXCHANGER_B: EventDef = event_def(
    12001253,
    "Script.M11024000.S12001253",
    EventKind::Npc,
    nothing,
);

pub static EVENTS: &[EventDef] = &[
    PROMISING_GIRL,
    SERIOUS_GIRL,
    TOWER_LOVING_MAN,
    UNSERIOUS_GIRL,
    AL_SHAR_MESSAGE_BOARD_A,
    AL_SHAR_MESSAGE_BOARD_B,
    AL_SHAR_MESSAGE_BOARD_C,
    AL_SHAR_MESSAGE_BOARD_D,
    APPRAISER,
    BLACKSMITH_CLERK,
    CATHEDRAL_ENVOY_A,
    CATHEDRAL_ENVOY_B,
    CATHEDRAL_ENVOY_C,
    FORTUNE_TELLING_SHOP,
    FRUIT_SELLING_TAITANIA_MERCHANT,
    HANDYMAN_TAITANIA_MERCHANT,
    HELHAIN_HAIR_SALON,
    IMPATIENT_MISHA,
    INATTENTIVE_BROTHER,
    INTROVERTED_KLAUS,
    ITEM_BOX_A,
    ITEM_BOX_B,
    ITEM_REFINER,
    ITEM_TICKET_EXCHANGER_A,
    ITEM_TICKET_EXCHANGER_B,
];
