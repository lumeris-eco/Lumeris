//! Item-use events: the DEM skill chip boxes, the monster stamps of both stamp books and the Anytime Warehouse.

use futures::future::BoxFuture;
use lumeris_db::actor::StampGenre;
use lumeris_db::actor::stamp::stamp_slot::{
    EIGHT, FIVE, FOUR, NINE, ONE, SEVEN, SIX, TEN, THREE, TWO,
};
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::{base_event, bases};

// ---- DEM skill chip boxes: each box opens into one random chip of its pool ----

const SKILL_1A_PHYS: [u32; 8] = [
    85601100, 85300400, 85300500, 85400000, 85401800, 85401900, 85403000, 85301100,
];
const SKILL_1A_MAGIC: [u32; 8] = [
    85500300, 85503100, 85503800, 85500200, 85501500, 85501600, 85501700, 85501800,
];
const SKILL_1A: [u32; 16] = bases::combine(&SKILL_1A_PHYS, &SKILL_1A_MAGIC);
const SKILL_1B_PHYS: [u32; 8] = [
    85301300, 85402000, 85402100, 85404100, 85400100, 85400200, 85403200, 85301200,
];
const SKILL_1B_MAGIC: [u32; 8] = [
    85501900, 85502000, 85502100, 85502200, 85502300, 85503900, 85500400, 85600000,
];
const SKILL_1B: [u32; 16] = bases::combine(&SKILL_1B_PHYS, &SKILL_1B_MAGIC);
// Spellbind has no DEM chip, so the expert α pool leaves it out.
const EXPERT_A_PHYS: [u32; 8] = [
    85301600, 85301700, 85301800, 85400300, 85402400, 85403400, 85401000, 85401300,
];
const EXPERT_A_MAGIC: [u32; 5] = [85503500, 85500700, 85504100, 85500500, 85503300];
const EXPERT_A: [u32; 13] = bases::combine(&EXPERT_A_PHYS, &EXPERT_A_MAGIC);
const EXPERT_A_MAGIC_BOX: [u32; 6] = [85503500, 85500700, 85500500, 85503300, 85301600, 85301700];
const EXPERT_B_PHYS: [u32; 8] = [
    85302100, 85401200, 85401100, 85403500, 85403600, 85400400, 85402500, 85601000,
];
const EXPERT_B_MAGIC: [u32; 8] = [
    85504500, 85502700, 85500600, 85502400, 85502500, 85502600, 85500800, 85500900,
];
const EXPERT_B: [u32; 16] = bases::combine(&EXPERT_B_PHYS, &EXPERT_B_MAGIC);
const TECH_A: [u32; 8] = [
    85400600, 85402600, 85504700, 85403800, 85501000, 85504600, 85402800, 85502900,
];
const TECH_B_PHYS: [u32; 7] = [
    85403900, 85404000, 85401600, 85400900, 85404200, 85401500, 85601900,
];
const TECH_B_MAGIC: [u32; 8] = [
    85501100, 85501200, 85501300, 85502800, 85505000, 85503000, 85504800, 85504900,
];
const TECH_B: [u32; 15] = bases::combine(&TECH_B_PHYS, &TECH_B_MAGIC);
const SELECTION_A: [u32; 13] = [
    85505300, 85404400, 85505400, 85505700, 85505600, 85505500, 85303100, 85602100, 85503400,
    85505200, 85602000, 85505100, 85303000,
];

/// 1st Skill Box α (90002000), item 16010000: a DEM opens it into one random chip.
pub const SKILL_BOX_1A: EventDef = base_event!(
    90002000,
    "Script.ItemSpecific.S90002000_Skill1A",
    Npc,
    bases::open_chip_box(16010000, &SKILL_1A)
);

/// 1st Skill Box α (Physical) (90002001), item 16010010: a DEM opens it into one random chip.
pub const SKILL_BOX_1A_PHYS: EventDef = base_event!(
    90002001,
    "Script.ItemSpecific.S90002001_Skill1APhys",
    Npc,
    bases::open_chip_box(16010010, &SKILL_1A_PHYS)
);

/// 1st Skill Box α (Magic) (90002002), item 16010020: a DEM opens it into one random chip.
pub const SKILL_BOX_1A_MAGIC: EventDef = base_event!(
    90002002,
    "Script.ItemSpecific.S90002002_Skill1AMagic",
    Npc,
    bases::open_chip_box(16010020, &SKILL_1A_MAGIC)
);

/// 1st Skill Box β (90002003), item 16010100: a DEM opens it into one random chip.
pub const SKILL_BOX_1B: EventDef = base_event!(
    90002003,
    "Script.ItemSpecific.S90002003_Skill1B",
    Npc,
    bases::open_chip_box(16010100, &SKILL_1B)
);

/// 1st Skill Box β (Physical) (90002004), item 16010110: a DEM opens it into one random chip.
pub const SKILL_BOX_1B_PHYS: EventDef = base_event!(
    90002004,
    "Script.ItemSpecific.S90002004_Skill1BPhys",
    Npc,
    bases::open_chip_box(16010110, &SKILL_1B_PHYS)
);

/// 1st Skill Box β (Magic) (90002005), item 16010120: a DEM opens it into one random chip.
pub const SKILL_BOX_1B_MAGIC: EventDef = base_event!(
    90002005,
    "Script.ItemSpecific.S90002005_Skill1BMagic",
    Npc,
    bases::open_chip_box(16010120, &SKILL_1B_MAGIC)
);

/// 2nd Expert Skill Box α (90002006), item 16010200: a DEM opens it into one random chip.
pub const EXPERT_BOX_A: EventDef = base_event!(
    90002006,
    "Script.ItemSpecific.S90002006_ExpertA",
    Npc,
    bases::open_chip_box(16010200, &EXPERT_A)
);

/// 2nd Expert Skill Box α (Physical) (90002007), item 16010210: a DEM opens it into one random chip.
pub const EXPERT_BOX_A_PHYS: EventDef = base_event!(
    90002007,
    "Script.ItemSpecific.S90002007_ExpertAPhys",
    Npc,
    bases::open_chip_box(16010210, &EXPERT_A_PHYS)
);

/// 2nd Expert Skill Box α (Magic) (90002008), item 16010220: a DEM opens it into one random chip.
pub const EXPERT_BOX_A_MAGIC: EventDef = base_event!(
    90002008,
    "Script.ItemSpecific.S90002008_ExpertAMagic",
    Npc,
    bases::open_chip_box(16010220, &EXPERT_A_MAGIC_BOX)
);

/// 2nd Expert Skill Box β (90002009), item 16010300: a DEM opens it into one random chip.
pub const EXPERT_BOX_B: EventDef = base_event!(
    90002009,
    "Script.ItemSpecific.S90002009_ExpertB",
    Npc,
    bases::open_chip_box(16010300, &EXPERT_B)
);

/// 2nd Expert Skill Box β (Physical) (90002010), item 16010310: a DEM opens it into one random chip.
pub const EXPERT_BOX_B_PHYS: EventDef = base_event!(
    90002010,
    "Script.ItemSpecific.S90002010_ExpertBPhys",
    Npc,
    bases::open_chip_box(16010310, &EXPERT_B_PHYS)
);

/// 2nd Expert Skill Box β (Magic) (90002011), item 16010320: a DEM opens it into one random chip.
pub const EXPERT_BOX_B_MAGIC: EventDef = base_event!(
    90002011,
    "Script.ItemSpecific.S90002011_ExpertBMagic",
    Npc,
    bases::open_chip_box(16010320, &EXPERT_B_MAGIC)
);

/// 2nd Technical Skill Box α (90002012), item 16010400: a DEM opens it into one random chip.
pub const TECH_BOX_A: EventDef = base_event!(
    90002012,
    "Script.ItemSpecific.S90002012_TechA",
    Npc,
    bases::open_chip_box(16010400, &TECH_A)
);

/// 2nd Technical Skill Box β (90002013), item 16010500: a DEM opens it into one random chip.
pub const TECH_BOX_B: EventDef = base_event!(
    90002013,
    "Script.ItemSpecific.S90002013_TechB",
    Npc,
    bases::open_chip_box(16010500, &TECH_B)
);

/// 2nd Technical Skill Box β (Physical) (90002014), item 16010510: a DEM opens it into one random chip.
pub const TECH_BOX_B_PHYS: EventDef = base_event!(
    90002014,
    "Script.ItemSpecific.S90002014_TechBPhys",
    Npc,
    bases::open_chip_box(16010510, &TECH_B_PHYS)
);

/// 2nd Technical Skill Box β (Magic) (90002015), item 16010520: a DEM opens it into one random chip.
pub const TECH_BOX_B_MAGIC: EventDef = base_event!(
    90002015,
    "Script.ItemSpecific.S90002015_TechBMagic",
    Npc,
    bases::open_chip_box(16010520, &TECH_B_MAGIC)
);

/// Selection Skill Box α (90002016), item 16010600: a DEM opens it into one random chip.
pub const SELECTION_BOX_A: EventDef = base_event!(
    90002016,
    "Script.ItemSpecific.S90002016_SelectionA",
    Npc,
    bases::open_chip_box(16010600, &SELECTION_A)
);

// ---- Monster stamps: using a stamp marks its slot in the stamp book ----

const ALREADY_STAMPED: &str = "That stamp is already stamped$R;";

/// Stamps `slot` of `genre` and uses up `item`.
async fn stamp(ctx: &mut ScriptCtx, item: u32, genre: StampGenre, slot: i32) -> ScriptResult {
    // security: the slot is stamped only while the stamp is in the bag, so an event started without it stamps nothing
    if ctx.count_item(item)? <= 0 {
        return Ok(());
    }
    if ctx.use_stamp(genre, slot)? {
        ctx.take_item(item, 1)?;
        Ok(())
    } else {
        ctx.say_npc(0, 131, ALREADY_STAMPED)
    }
}

/// Pururu Stamp (10050900), item: stamps slot 1 of the Pururu genre.
pub const PURURU_STAMP: EventDef = base_event!(
    10050900,
    "Script.印章",
    Item,
    stamp(10050900, StampGenre::Pururu, ONE)
);

/// Milky Pichu Stamp (10050901), item: stamps slot 2 of the Pururu genre.
pub const MILKY_PICHU_STAMP: EventDef = base_event!(
    10050901,
    "Script.印章",
    Item,
    stamp(10050901, StampGenre::Pururu, TWO)
);

/// Amber Jelly Stamp (10050902), item: stamps slot 3 of the Pururu genre.
pub const AMBER_JELLY_STAMP: EventDef = base_event!(
    10050902,
    "Script.印章",
    Item,
    stamp(10050902, StampGenre::Pururu, THREE)
);

/// Guru Stamp (10050903), item: stamps slot 4 of the Pururu genre.
pub const GURU_STAMP: EventDef = base_event!(
    10050903,
    "Script.印章",
    Item,
    stamp(10050903, StampGenre::Pururu, FOUR)
);

/// Yellow Pururu Stamp (10050904), item: stamps slot 5 of the Pururu genre.
pub const YELLOW_PURURU_STAMP: EventDef = base_event!(
    10050904,
    "Script.印章",
    Item,
    stamp(10050904, StampGenre::Pururu, FIVE)
);

/// Tar Jelly Stamp (10050905), item: stamps slot 6 of the Pururu genre.
pub const TAR_JELLY_STAMP: EventDef = base_event!(
    10050905,
    "Script.印章",
    Item,
    stamp(10050905, StampGenre::Pururu, SIX)
);

/// Green Pururu Stamp (10050906), item: stamps slot 7 of the Pururu genre.
pub const GREEN_PURURU_STAMP: EventDef = base_event!(
    10050906,
    "Script.印章",
    Item,
    stamp(10050906, StampGenre::Pururu, SEVEN)
);

/// Magic Pururu Stamp (10050907), item: stamps slot 8 of the Pururu genre.
pub const MAGIC_PURURU_STAMP: EventDef = base_event!(
    10050907,
    "Script.印章",
    Item,
    stamp(10050907, StampGenre::Pururu, EIGHT)
);

/// Red Jelly Stamp (10050908), item: stamps slot 9 of the Pururu genre.
pub const RED_JELLY_STAMP: EventDef = base_event!(
    10050908,
    "Script.印章",
    Item,
    stamp(10050908, StampGenre::Pururu, NINE)
);

/// Lost Metal Ball Stamp (10050909), item: stamps slot 10 of the Pururu genre.
pub const LOST_METAL_BALL_STAMP: EventDef = base_event!(
    10050909,
    "Script.印章",
    Item,
    stamp(10050909, StampGenre::Pururu, TEN)
);

/// Sea Urchin Stamp (10050910), item: stamps slot 1 of the Field genre.
pub const SEA_URCHIN_STAMP: EventDef = base_event!(
    10050910,
    "Script.印章",
    Item,
    stamp(10050910, StampGenre::Field, ONE)
);

/// Crawler Stamp (10050911), item: stamps slot 2 of the Field genre.
pub const CRAWLER_STAMP: EventDef = base_event!(
    10050911,
    "Script.印章",
    Item,
    stamp(10050911, StampGenre::Field, TWO)
);

/// Killer Bee Stamp (10050912), item: stamps slot 3 of the Field genre.
pub const KILLER_BEE_STAMP: EventDef = base_event!(
    10050912,
    "Script.印章",
    Item,
    stamp(10050912, StampGenre::Field, THREE)
);

/// Cuckoo Stamp (10050913), item: stamps slot 4 of the Field genre.
pub const CUCKOO_STAMP: EventDef = base_event!(
    10050913,
    "Script.印章",
    Item,
    stamp(10050913, StampGenre::Field, FOUR)
);

/// Bauu Stamp (10050914), item: stamps slot 5 of the Field genre.
pub const BAUU_STAMP: EventDef = base_event!(
    10050914,
    "Script.印章",
    Item,
    stamp(10050914, StampGenre::Field, FIVE)
);

/// Salad Sea Urchin Stamp (10050915), item: stamps slot 6 of the Field genre.
pub const SALAD_SEA_URCHIN_STAMP: EventDef = base_event!(
    10050915,
    "Script.印章",
    Item,
    stamp(10050915, StampGenre::Field, SIX)
);

/// Caterpillar Stamp (10050916), item: stamps slot 7 of the Field genre.
pub const CATERPILLAR_STAMP: EventDef = base_event!(
    10050916,
    "Script.印章",
    Item,
    stamp(10050916, StampGenre::Field, SEVEN)
);

/// Earth Spider Stamp (10050917), item: stamps slot 8 of the Field genre.
pub const EARTH_SPIDER_STAMP: EventDef = base_event!(
    10050917,
    "Script.印章",
    Item,
    stamp(10050917, StampGenre::Field, EIGHT)
);

/// Large Crawler Stamp (10050918), item: stamps slot 9 of the Field genre.
pub const LARGE_CRAWLER_STAMP: EventDef = base_event!(
    10050918,
    "Script.印章",
    Item,
    stamp(10050918, StampGenre::Field, NINE)
);

/// Bear Stamp (10050919), item: stamps slot 10 of the Field genre.
pub const BEAR_STAMP: EventDef = base_event!(
    10050919,
    "Script.印章",
    Item,
    stamp(10050919, StampGenre::Field, TEN)
);

/// Crimson Bauu Stamp (10050920), item: stamps slot 1 of the Coast genre.
pub const CRIMSON_BAUU_STAMP: EventDef = base_event!(
    10050920,
    "Script.印章",
    Item,
    stamp(10050920, StampGenre::Coast, ONE)
);

/// Ancient Cuckoo Chicken Stamp (10050921), item: stamps slot 2 of the Coast genre.
pub const ANCIENT_CUCKOO_CHICKEN_STAMP: EventDef = base_event!(
    10050921,
    "Script.印章",
    Item,
    stamp(10050921, StampGenre::Coast, TWO)
);

/// Yelder Worm Stamp (10050922), item: stamps slot 3 of the Coast genre.
pub const YELDER_WORM_STAMP: EventDef = base_event!(
    10050922,
    "Script.印章",
    Item,
    stamp(10050922, StampGenre::Coast, THREE)
);

/// Flying Fish Stamp (10050923), item: stamps slot 4 of the Coast genre.
pub const FLYING_FISH_STAMP: EventDef = base_event!(
    10050923,
    "Script.印章",
    Item,
    stamp(10050923, StampGenre::Coast, FOUR)
);

/// Ice Crack Acid Stamp (10050924), item: stamps slot 5 of the Coast genre.
pub const ICE_CRACK_ACID_STAMP: EventDef = base_event!(
    10050924,
    "Script.印章",
    Item,
    stamp(10050924, StampGenre::Coast, FIVE)
);

/// White Pang Beast Stamp (10050925), item: stamps slot 6 of the Coast genre.
pub const WHITE_PANG_BEAST_STAMP: EventDef = base_event!(
    10050925,
    "Script.印章",
    Item,
    stamp(10050925, StampGenre::Coast, SIX)
);

/// Polar Bear Stamp (10050926), item: stamps slot 7 of the Coast genre.
pub const POLAR_BEAR_STAMP: EventDef = base_event!(
    10050926,
    "Script.印章",
    Item,
    stamp(10050926, StampGenre::Coast, SEVEN)
);

/// Unicorn Stamp (10050927), item: stamps slot 8 of the Coast genre.
pub const UNICORN_STAMP: EventDef = base_event!(
    10050927,
    "Script.印章",
    Item,
    stamp(10050927, StampGenre::Coast, EIGHT)
);

/// Mojie Stamp (10050928), item: stamps slot 9 of the Coast genre.
pub const MOJIE_STAMP: EventDef = base_event!(
    10050928,
    "Script.印章",
    Item,
    stamp(10050928, StampGenre::Coast, NINE)
);

/// Crystal Stamp (10050929), item: stamps slot 10 of the Coast genre.
pub const CRYSTAL_STAMP: EventDef = base_event!(
    10050929,
    "Script.印章",
    Item,
    stamp(10050929, StampGenre::Coast, TEN)
);

/// Sand Crawler Stamp (10050930), item: stamps slot 1 of the Wild genre.
pub const SAND_CRAWLER_STAMP: EventDef = base_event!(
    10050930,
    "Script.印章",
    Item,
    stamp(10050930, StampGenre::Wild, ONE)
);

/// Tanker Stamp (10050931), item: stamps slot 2 of the Wild genre.
pub const TANKER_STAMP: EventDef = base_event!(
    10050931,
    "Script.印章",
    Item,
    stamp(10050931, StampGenre::Wild, TWO)
);

/// Hornet Stamp (10050932), item: stamps slot 3 of the Wild genre.
pub const HORNET_STAMP: EventDef = base_event!(
    10050932,
    "Script.印章",
    Item,
    stamp(10050932, StampGenre::Wild, THREE)
);

/// Lupus Stamp (10050933), item: stamps slot 4 of the Wild genre.
pub const LUPUS_STAMP: EventDef = base_event!(
    10050933,
    "Script.印章",
    Item,
    stamp(10050933, StampGenre::Wild, FOUR)
);

/// Mummy Stamp (10050934), item: stamps slot 5 of the Wild genre.
pub const MUMMY_STAMP: EventDef = base_event!(
    10050934,
    "Script.印章",
    Item,
    stamp(10050934, StampGenre::Wild, FIVE)
);

/// Skeleton Stamp (10050935), item: stamps slot 6 of the Wild genre.
pub const SKELETON_STAMP: EventDef = base_event!(
    10050935,
    "Script.印章",
    Item,
    stamp(10050935, StampGenre::Wild, SIX)
);

/// Queen Bee Stamp (10050936), item: stamps slot 7 of the Wild genre.
pub const QUEEN_BEE_STAMP: EventDef = base_event!(
    10050936,
    "Script.印章",
    Item,
    stamp(10050936, StampGenre::Wild, SEVEN)
);

/// Poison Lizard Stamp (10050937), item: stamps slot 8 of the Wild genre.
pub const POISON_LIZARD_STAMP: EventDef = base_event!(
    10050937,
    "Script.印章",
    Item,
    stamp(10050937, StampGenre::Wild, EIGHT)
);

/// Dakar Stamp (10050938), item: stamps slot 9 of the Wild genre.
pub const DAKAR_STAMP: EventDef = base_event!(
    10050938,
    "Script.印章",
    Item,
    stamp(10050938, StampGenre::Wild, NINE)
);

/// Destroyer RX1 Stamp (10050939), item: stamps slot 10 of the Wild genre.
pub const DESTROYER_RX1_STAMP: EventDef = base_event!(
    10050939,
    "Script.印章",
    Item,
    stamp(10050939, StampGenre::Wild, TEN)
);

/// Zircon I Stamp (10050940), item: stamps slot 1 of the Cave genre.
pub const ZIRCON_I_STAMP: EventDef = base_event!(
    10050940,
    "Script.印章",
    Item,
    stamp(10050940, StampGenre::Cave, ONE)
);

/// Drachy Stamp (10050941), item: stamps slot 2 of the Cave genre.
pub const DRACHY_STAMP: EventDef = base_event!(
    10050941,
    "Script.印章",
    Item,
    stamp(10050941, StampGenre::Cave, TWO)
);

/// Little UFO Stamp (10050942), item: stamps slot 3 of the Cave genre.
pub const LITTLE_UFO_STAMP: EventDef = base_event!(
    10050942,
    "Script.印章",
    Item,
    stamp(10050942, StampGenre::Cave, THREE)
);

/// Cave Loki Stamp (10050943), item: stamps slot 4 of the Cave genre.
pub const CAVE_LOKI_STAMP: EventDef = base_event!(
    10050943,
    "Script.印章",
    Item,
    stamp(10050943, StampGenre::Cave, FOUR)
);

/// Mojill Stamp (10050944), item: stamps slot 5 of the Cave genre.
pub const MOJILL_STAMP: EventDef = base_event!(
    10050944,
    "Script.印章",
    Item,
    stamp(10050944, StampGenre::Cave, FIVE)
);

/// Dry Corpse Stamp (10050945), item: stamps slot 6 of the Cave genre.
pub const DRY_CORPSE_STAMP: EventDef = base_event!(
    10050945,
    "Script.印章",
    Item,
    stamp(10050945, StampGenre::Cave, SIX)
);

/// Cave Flying Fish Stamp (10050946), item: stamps slot 7 of the Cave genre.
pub const CAVE_FLYING_FISH_STAMP: EventDef = base_event!(
    10050946,
    "Script.印章",
    Item,
    stamp(10050946, StampGenre::Cave, SEVEN)
);

/// Zombie Stamp (10050947), item: stamps slot 8 of the Cave genre.
pub const ZOMBIE_STAMP: EventDef = base_event!(
    10050947,
    "Script.印章",
    Item,
    stamp(10050947, StampGenre::Cave, EIGHT)
);

/// Lightning UFO Stamp (10050948), item: stamps slot 9 of the Cave genre.
pub const LIGHTNING_UFO_STAMP: EventDef = base_event!(
    10050948,
    "Script.印章",
    Item,
    stamp(10050948, StampGenre::Cave, NINE)
);

/// Thunder Fish Stamp (10050949), item: stamps slot 10 of the Cave genre.
pub const THUNDER_FISH_STAMP: EventDef = base_event!(
    10050949,
    "Script.印章",
    Item,
    stamp(10050949, StampGenre::Cave, TEN)
);

/// Eki Stamp (10050950), item: stamps slot 1 of the Snow genre.
pub const EKI_STAMP: EventDef = base_event!(
    10050950,
    "Script.印章",
    Item,
    stamp(10050950, StampGenre::Snow, ONE)
);

/// Round Lido Stamp (10050951), item: stamps slot 2 of the Snow genre.
pub const ROUND_LIDO_STAMP: EventDef = base_event!(
    10050951,
    "Script.印章",
    Item,
    stamp(10050951, StampGenre::Snow, TWO)
);

/// Penguin Stamp (10050952), item: stamps slot 3 of the Snow genre.
pub const PENGUIN_STAMP: EventDef = base_event!(
    10050952,
    "Script.印章",
    Item,
    stamp(10050952, StampGenre::Snow, THREE)
);

/// Snowflake Crystal Stamp (10050953), item: stamps slot 4 of the Snow genre.
pub const SNOWFLAKE_CRYSTAL_STAMP: EventDef = base_event!(
    10050953,
    "Script.印章",
    Item,
    stamp(10050953, StampGenre::Snow, FOUR)
);

/// Familiar Stamp (10050954), item: stamps slot 5 of the Snow genre.
pub const FAMILIAR_STAMP: EventDef = base_event!(
    10050954,
    "Script.印章",
    Item,
    stamp(10050954, StampGenre::Snow, FIVE)
);

/// Cyclops Stamp (10050955), item: stamps slot 6 of the Snow genre.
pub const CYCLOPS_STAMP: EventDef = base_event!(
    10050955,
    "Script.印章",
    Item,
    stamp(10050955, StampGenre::Snow, SIX)
);

/// Dark Feather Stamp (10050956), item: stamps slot 7 of the Snow genre.
pub const DARK_FEATHER_STAMP: EventDef = base_event!(
    10050956,
    "Script.印章",
    Item,
    stamp(10050956, StampGenre::Snow, SEVEN)
);

/// Thunderbird Stamp (10050957), item: stamps slot 8 of the Snow genre.
pub const THUNDERBIRD_STAMP: EventDef = base_event!(
    10050957,
    "Script.印章",
    Item,
    stamp(10050957, StampGenre::Snow, EIGHT)
);

/// Reaper Stamp (10050958), item: stamps slot 9 of the Snow genre.
pub const REAPER_STAMP: EventDef = base_event!(
    10050958,
    "Script.印章",
    Item,
    stamp(10050958, StampGenre::Snow, NINE)
);

/// De Bodhi Stamp (10050959), item: stamps slot 10 of the Snow genre.
pub const DE_BODHI_STAMP: EventDef = base_event!(
    10050959,
    "Script.印章",
    Item,
    stamp(10050959, StampGenre::Snow, TEN)
);

/// Tarantula Stamp (10050960), item: stamps slot 1 of the Colliery genre.
pub const TARANTULA_STAMP: EventDef = base_event!(
    10050960,
    "Script.印章",
    Item,
    stamp(10050960, StampGenre::Colliery, ONE)
);

/// Kobalt Stamp (10050961), item: stamps slot 2 of the Colliery genre.
pub const KOBALT_STAMP: EventDef = base_event!(
    10050961,
    "Script.印章",
    Item,
    stamp(10050961, StampGenre::Colliery, TWO)
);

/// Crimson Jiba Stamp (10050962), item: stamps slot 3 of the Colliery genre.
pub const CRIMSON_JIBA_STAMP: EventDef = base_event!(
    10050962,
    "Script.印章",
    Item,
    stamp(10050962, StampGenre::Colliery, THREE)
);

/// Dream Stardust Stamp (10050963), item: stamps slot 4 of the Colliery genre.
pub const DREAM_STARDUST_STAMP: EventDef = base_event!(
    10050963,
    "Script.印章",
    Item,
    stamp(10050963, StampGenre::Colliery, FOUR)
);

/// Metal Sea Urchin Stamp (10050964), item: stamps slot 5 of the Colliery genre.
pub const METAL_SEA_URCHIN_STAMP: EventDef = base_event!(
    10050964,
    "Script.印章",
    Item,
    stamp(10050964, StampGenre::Colliery, FIVE)
);

/// Zircon II Stamp (10050965), item: stamps slot 6 of the Colliery genre.
pub const ZIRCON_II_STAMP: EventDef = base_event!(
    10050965,
    "Script.印章",
    Item,
    stamp(10050965, StampGenre::Colliery, SIX)
);

/// Kabul Stamp (10050966), item: stamps slot 7 of the Colliery genre.
pub const KABUL_STAMP: EventDef = base_event!(
    10050966,
    "Script.印章",
    Item,
    stamp(10050966, StampGenre::Colliery, SEVEN)
);

/// Killer Beast Stamp (10050967), item: stamps slot 8 of the Colliery genre.
pub const KILLER_BEAST_STAMP: EventDef = base_event!(
    10050967,
    "Script.印章",
    Item,
    stamp(10050967, StampGenre::Colliery, EIGHT)
);

/// Metal Ball Stamp (10050968), item: stamps slot 9 of the Colliery genre.
pub const METAL_BALL_STAMP: EventDef = base_event!(
    10050968,
    "Script.印章",
    Item,
    stamp(10050968, StampGenre::Colliery, NINE)
);

/// Black Bear Stamp (10050969), item: stamps slot 10 of the Colliery genre.
pub const BLACK_BEAR_STAMP: EventDef = base_event!(
    10050969,
    "Script.印章",
    Item,
    stamp(10050969, StampGenre::Colliery, TEN)
);

/// Mini Lido Stamp (10050970), item: stamps slot 1 of the Northan genre.
pub const MINI_LIDO_STAMP: EventDef = base_event!(
    10050970,
    "Script.印章",
    Item,
    stamp(10050970, StampGenre::Northan, ONE)
);

/// Club Arcana Stamp (10050971), item: stamps slot 2 of the Northan genre.
pub const CLUB_ARCANA_STAMP: EventDef = base_event!(
    10050971,
    "Script.印章",
    Item,
    stamp(10050971, StampGenre::Northan, TWO)
);

/// Skeleton Archer Stamp (10050972), item: stamps slot 3 of the Northan genre.
pub const SKELETON_ARCHER_STAMP: EventDef = base_event!(
    10050972,
    "Script.印章",
    Item,
    stamp(10050972, StampGenre::Northan, THREE)
);

/// Diamond Arcana Stamp (10050973), item: stamps slot 4 of the Northan genre.
pub const DIAMOND_ARCANA_STAMP: EventDef = base_event!(
    10050973,
    "Script.印章",
    Item,
    stamp(10050973, StampGenre::Northan, FOUR)
);

/// Heart Arcana Stamp (10050974), item: stamps slot 5 of the Northan genre.
pub const HEART_ARCANA_STAMP: EventDef = base_event!(
    10050974,
    "Script.印章",
    Item,
    stamp(10050974, StampGenre::Northan, FIVE)
);

/// Spade Arcana Stamp (10050975), item: stamps slot 6 of the Northan genre.
pub const SPADE_ARCANA_STAMP: EventDef = base_event!(
    10050975,
    "Script.印章",
    Item,
    stamp(10050975, StampGenre::Northan, SIX)
);

/// Arcana Jack Stamp (10050976), item: stamps slot 7 of the Northan genre.
pub const ARCANA_JACK_STAMP: EventDef = base_event!(
    10050976,
    "Script.印章",
    Item,
    stamp(10050976, StampGenre::Northan, SEVEN)
);

/// Aogo Stamp (10050977), item: stamps slot 8 of the Northan genre.
pub const AOGO_STAMP: EventDef = base_event!(
    10050977,
    "Script.印章",
    Item,
    stamp(10050977, StampGenre::Northan, EIGHT)
);

/// Arcana Queen Stamp (10050978), item: stamps slot 9 of the Northan genre.
pub const ARCANA_QUEEN_STAMP: EventDef = base_event!(
    10050978,
    "Script.印章",
    Item,
    stamp(10050978, StampGenre::Northan, NINE)
);

/// Heavy Soldier Stamp (10050979), item: stamps slot 10 of the Northan genre.
pub const HEAVY_SOLDIER_STAMP: EventDef = base_event!(
    10050979,
    "Script.印章",
    Item,
    stamp(10050979, StampGenre::Northan, TEN)
);

/// Lava Pururu Stamp (10050980), item: stamps slot 1 of the Iron South genre.
pub const LAVA_PURURU_STAMP: EventDef = base_event!(
    10050980,
    "Script.印章",
    Item,
    stamp(10050980, StampGenre::IronSouth, ONE)
);

/// Antarctic Penguin Stamp (10050981), item: stamps slot 2 of the Iron South genre.
pub const ANTARCTIC_PENGUIN_STAMP: EventDef = base_event!(
    10050981,
    "Script.印章",
    Item,
    stamp(10050981, StampGenre::IronSouth, TWO)
);

/// Kang Kang Stamp (10050982), item: stamps slot 3 of the Iron South genre.
pub const KANG_KANG_STAMP: EventDef = base_event!(
    10050982,
    "Script.印章",
    Item,
    stamp(10050982, StampGenre::IronSouth, THREE)
);

/// Tropical Flying Fish Stamp (10050983), item: stamps slot 4 of the Iron South genre.
pub const TROPICAL_FLYING_FISH_STAMP: EventDef = base_event!(
    10050983,
    "Script.印章",
    Item,
    stamp(10050983, StampGenre::IronSouth, FOUR)
);

/// Sinamo Stamp (10050984), item: stamps slot 5 of the Iron South genre.
pub const SINAMO_STAMP: EventDef = base_event!(
    10050984,
    "Script.印章",
    Item,
    stamp(10050984, StampGenre::IronSouth, FIVE)
);

/// Lloyte Stamp (10050985), item: stamps slot 6 of the Iron South genre.
pub const LLOYTE_STAMP: EventDef = base_event!(
    10050985,
    "Script.印章",
    Item,
    stamp(10050985, StampGenre::IronSouth, SIX)
);

/// Pripuri Stamp (10050986), item: stamps slot 7 of the Iron South genre.
pub const PRIPURI_STAMP: EventDef = base_event!(
    10050986,
    "Script.印章",
    Item,
    stamp(10050986, StampGenre::IronSouth, SEVEN)
);

/// Jiku Stamp (10050987), item: stamps slot 8 of the Iron South genre.
pub const JIKU_STAMP: EventDef = base_event!(
    10050987,
    "Script.印章",
    Item,
    stamp(10050987, StampGenre::IronSouth, EIGHT)
);

/// Rage UFO Stamp (10050988), item: stamps slot 9 of the Iron South genre.
pub const RAGE_UFO_STAMP: EventDef = base_event!(
    10050988,
    "Script.印章",
    Item,
    stamp(10050988, StampGenre::IronSouth, NINE)
);

/// Destroyer RX3 Stamp (10050989), item: stamps slot 10 of the Iron South genre.
pub const DESTROYER_RX3_STAMP: EventDef = base_event!(
    10050989,
    "Script.印章",
    Item,
    stamp(10050989, StampGenre::IronSouth, TEN)
);

/// White Familiar Stamp (10050990), item: stamps slot 1 of the South Dungeon genre.
pub const WHITE_FAMILIAR_STAMP: EventDef = base_event!(
    10050990,
    "Script.印章",
    Item,
    stamp(10050990, StampGenre::SouthDungeon, ONE)
);

/// Divest Stamp (10050991), item: stamps slot 2 of the South Dungeon genre.
pub const DIVEST_STAMP: EventDef = base_event!(
    10050991,
    "Script.印章",
    Item,
    stamp(10050991, StampGenre::SouthDungeon, TWO)
);

/// Curser Stamp (10050992), item: stamps slot 3 of the South Dungeon genre.
pub const CURSER_STAMP: EventDef = base_event!(
    10050992,
    "Script.印章",
    Item,
    stamp(10050992, StampGenre::SouthDungeon, THREE)
);

/// Chimera Stamp (10050993), item: stamps slot 4 of the South Dungeon genre.
pub const CHIMERA_STAMP: EventDef = base_event!(
    10050993,
    "Script.印章",
    Item,
    stamp(10050993, StampGenre::SouthDungeon, FOUR)
);

/// Lamia Stamp (10050994), item: stamps slot 5 of the South Dungeon genre.
pub const LAMIA_STAMP: EventDef = base_event!(
    10050994,
    "Script.印章",
    Item,
    stamp(10050994, StampGenre::SouthDungeon, FIVE)
);

/// Destroyer Tank Stamp (10050995), item: stamps slot 6 of the South Dungeon genre.
pub const DESTROYER_TANK_STAMP: EventDef = base_event!(
    10050995,
    "Script.印章",
    Item,
    stamp(10050995, StampGenre::SouthDungeon, SIX)
);

/// Pirosh Stamp (10050996), item: stamps slot 7 of the South Dungeon genre.
pub const PIROSH_STAMP: EventDef = base_event!(
    10050996,
    "Script.印章",
    Item,
    stamp(10050996, StampGenre::SouthDungeon, SEVEN)
);

/// Dominian Apostate Stamp (10050997), item: stamps slot 8 of the South Dungeon genre.
pub const DOMINIAN_APOSTATE_STAMP: EventDef = base_event!(
    10050997,
    "Script.印章",
    Item,
    stamp(10050997, StampGenre::SouthDungeon, EIGHT)
);

/// Dominian High Apostate Stamp (10050998), item: stamps slot 9 of the South Dungeon genre.
pub const DOMINIAN_HIGH_APOSTATE_STAMP: EventDef = base_event!(
    10050998,
    "Script.印章",
    Item,
    stamp(10050998, StampGenre::SouthDungeon, NINE)
);

/// Phoenix Stamp (10050999), item: stamps slot 10 of the South Dungeon genre.
pub const PHOENIX_STAMP: EventDef = base_event!(
    10050999,
    "Script.印章",
    Item,
    stamp(10050999, StampGenre::SouthDungeon, TEN)
);

/// Loincloth Stamp (10051000), item: stamps slot 1 of the Special genre.
pub const LOINCLOTH_STAMP: EventDef = base_event!(
    10051000,
    "Script.印章",
    Item,
    stamp(10051000, StampGenre::Special, ONE)
);

/// Damaged Stitched Doll Stamp (10051001), item: stamps slot 2 of the Special genre.
pub const DAMAGED_STITCHED_DOLL_STAMP: EventDef = base_event!(
    10051001,
    "Script.印章",
    Item,
    stamp(10051001, StampGenre::Special, TWO)
);

/// Strongest Magic Beast Stamp (10051002), item: stamps slot 3 of the Special genre.
pub const STRONGEST_MAGIC_BEAST_STAMP: EventDef = base_event!(
    10051002,
    "Script.印章",
    Item,
    stamp(10051002, StampGenre::Special, THREE)
);

/// White Bear Stamp (10051003), item: stamps slot 4 of the Special genre.
pub const WHITE_BEAR_STAMP: EventDef = base_event!(
    10051003,
    "Script.印章",
    Item,
    stamp(10051003, StampGenre::Special, FOUR)
);

/// Royal Lupus Stamp (10051004), item: stamps slot 5 of the Special genre.
pub const ROYAL_LUPUS_STAMP: EventDef = base_event!(
    10051004,
    "Script.印章",
    Item,
    stamp(10051004, StampGenre::Special, FIVE)
);

/// Giant Cuckoo Stamp (10051005), item: stamps slot 6 of the Special genre.
pub const GIANT_CUCKOO_STAMP: EventDef = base_event!(
    10051005,
    "Script.印章",
    Item,
    stamp(10051005, StampGenre::Special, SIX)
);

/// Thunder King Stamp (10051006), item: stamps slot 7 of the Special genre.
pub const THUNDER_KING_STAMP: EventDef = base_event!(
    10051006,
    "Script.印章",
    Item,
    stamp(10051006, StampGenre::Special, SEVEN)
);

/// Underworld King Stamp (10051007), item: stamps slot 8 of the Special genre.
pub const UNDERWORLD_KING_STAMP: EventDef = base_event!(
    10051007,
    "Script.印章",
    Item,
    stamp(10051007, StampGenre::Special, EIGHT)
);

/// Bau Stamp (10051008), item: stamps slot 5 of the Field genre.
pub const BAU_STAMP: EventDef = base_event!(
    10051008,
    "Script.印章",
    Item,
    stamp(10051008, StampGenre::Field, FIVE)
);

/// Tsuchigumo Stamp (10051009), item: stamps slot 8 of the Field genre.
pub const TSUCHIGUMO_STAMP: EventDef = base_event!(
    10051009,
    "Script.印章",
    Item,
    stamp(10051009, StampGenre::Field, EIGHT)
);

/// Big Crawler Stamp (10051010), item: stamps slot 9 of the Field genre.
pub const BIG_CRAWLER_STAMP: EventDef = base_event!(
    10051010,
    "Script.印章",
    Item,
    stamp(10051010, StampGenre::Field, NINE)
);

/// Bear Stamp (10051011), item: stamps slot 10 of the Field genre.
pub const BEAR_STAMP_10051011: EventDef = base_event!(
    10051011,
    "Script.印章",
    Item,
    stamp(10051011, StampGenre::Field, TEN)
);

// ---- Monster stamps of the second stamp book ----

/// Special2 stamp 1 (10159412), item: stamps slot 1 of the Special2 genre.
pub const SPECIAL2_STAMP_1: EventDef = base_event!(
    10159412,
    "Script.印章2",
    Item,
    stamp(10159412, StampGenre::Special2, ONE)
);

/// Special2 stamp 2 (10159413), item: stamps slot 2 of the Special2 genre.
pub const SPECIAL2_STAMP_2: EventDef = base_event!(
    10159413,
    "Script.印章2",
    Item,
    stamp(10159413, StampGenre::Special2, TWO)
);

/// Special2 stamp 3 (10159414), item: stamps slot 3 of the Special2 genre.
pub const SPECIAL2_STAMP_3: EventDef = base_event!(
    10159414,
    "Script.印章2",
    Item,
    stamp(10159414, StampGenre::Special2, THREE)
);

/// Special2 stamp 4 (10159415), item: stamps slot 4 of the Special2 genre.
pub const SPECIAL2_STAMP_4: EventDef = base_event!(
    10159415,
    "Script.印章2",
    Item,
    stamp(10159415, StampGenre::Special2, FOUR)
);

/// Special2 stamp 5 (10159416), item: stamps slot 5 of the Special2 genre.
pub const SPECIAL2_STAMP_5: EventDef = base_event!(
    10159416,
    "Script.印章2",
    Item,
    stamp(10159416, StampGenre::Special2, FIVE)
);

/// Special2 stamp 6 (10159417), item: stamps slot 6 of the Special2 genre.
pub const SPECIAL2_STAMP_6: EventDef = base_event!(
    10159417,
    "Script.印章2",
    Item,
    stamp(10159417, StampGenre::Special2, SIX)
);

/// Special2 stamp 7 (10159418), item: stamps slot 7 of the Special2 genre.
pub const SPECIAL2_STAMP_7: EventDef = base_event!(
    10159418,
    "Script.印章2",
    Item,
    stamp(10159418, StampGenre::Special2, SEVEN)
);

/// Special2 stamp 8 (10159419), item: stamps slot 8 of the Special2 genre.
pub const SPECIAL2_STAMP_8: EventDef = base_event!(
    10159419,
    "Script.印章2",
    Item,
    stamp(10159419, StampGenre::Special2, EIGHT)
);

/// Special2 stamp 9 (10159420), item: stamps slot 9 of the Special2 genre.
pub const SPECIAL2_STAMP_9: EventDef = base_event!(
    10159420,
    "Script.印章2",
    Item,
    stamp(10159420, StampGenre::Special2, NINE)
);

/// Special2 stamp 10 (10159421), item: stamps slot 10 of the Special2 genre.
pub const SPECIAL2_STAMP_10: EventDef = base_event!(
    10159421,
    "Script.印章2",
    Item,
    stamp(10159421, StampGenre::Special2, TEN)
);

/// Northan Underground stamp 1 (10051012), item: stamps slot 1 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_1: EventDef = base_event!(
    10051012,
    "Script.印章2",
    Item,
    stamp(10051012, StampGenre::NorthanUnderground, ONE)
);

/// Northan Underground stamp 2 (10051013), item: stamps slot 2 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_2: EventDef = base_event!(
    10051013,
    "Script.印章2",
    Item,
    stamp(10051013, StampGenre::NorthanUnderground, TWO)
);

/// Northan Underground stamp 3 (10051014), item: stamps slot 3 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_3: EventDef = base_event!(
    10051014,
    "Script.印章2",
    Item,
    stamp(10051014, StampGenre::NorthanUnderground, THREE)
);

/// Northan Underground stamp 4 (10051015), item: stamps slot 4 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_4: EventDef = base_event!(
    10051015,
    "Script.印章2",
    Item,
    stamp(10051015, StampGenre::NorthanUnderground, FOUR)
);

/// Northan Underground stamp 5 (10051016), item: stamps slot 5 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_5: EventDef = base_event!(
    10051016,
    "Script.印章2",
    Item,
    stamp(10051016, StampGenre::NorthanUnderground, FIVE)
);

/// Northan Underground stamp 6 (10051017), item: stamps slot 6 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_6: EventDef = base_event!(
    10051017,
    "Script.印章2",
    Item,
    stamp(10051017, StampGenre::NorthanUnderground, SIX)
);

/// Northan Underground stamp 7 (10051018), item: stamps slot 7 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_7: EventDef = base_event!(
    10051018,
    "Script.印章2",
    Item,
    stamp(10051018, StampGenre::NorthanUnderground, SEVEN)
);

/// Northan Underground stamp 8 (10051019), item: stamps slot 8 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_8: EventDef = base_event!(
    10051019,
    "Script.印章2",
    Item,
    stamp(10051019, StampGenre::NorthanUnderground, EIGHT)
);

/// Northan Underground stamp 9 (10051020), item: stamps slot 9 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_9: EventDef = base_event!(
    10051020,
    "Script.印章2",
    Item,
    stamp(10051020, StampGenre::NorthanUnderground, NINE)
);

/// Northan Underground stamp 10 (10051021), item: stamps slot 10 of the Northan Underground genre.
pub const NORTHAN_UNDERGROUND_STAMP_10: EventDef = base_event!(
    10051021,
    "Script.印章2",
    Item,
    stamp(10051021, StampGenre::NorthanUnderground, TEN)
);

/// East Dungeon stamp 1 (10051032), item: stamps slot 1 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_1: EventDef = base_event!(
    10051032,
    "Script.印章2",
    Item,
    stamp(10051032, StampGenre::EastDungeon, ONE)
);

/// East Dungeon stamp 2 (10051033), item: stamps slot 2 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_2: EventDef = base_event!(
    10051033,
    "Script.印章2",
    Item,
    stamp(10051033, StampGenre::EastDungeon, TWO)
);

/// East Dungeon stamp 3 (10051034), item: stamps slot 3 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_3: EventDef = base_event!(
    10051034,
    "Script.印章2",
    Item,
    stamp(10051034, StampGenre::EastDungeon, THREE)
);

/// East Dungeon stamp 4 (10051035), item: stamps slot 4 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_4: EventDef = base_event!(
    10051035,
    "Script.印章2",
    Item,
    stamp(10051035, StampGenre::EastDungeon, FOUR)
);

/// East Dungeon stamp 5 (10051036), item: stamps slot 5 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_5: EventDef = base_event!(
    10051036,
    "Script.印章2",
    Item,
    stamp(10051036, StampGenre::EastDungeon, FIVE)
);

/// East Dungeon stamp 6 (10051037), item: stamps slot 6 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_6: EventDef = base_event!(
    10051037,
    "Script.印章2",
    Item,
    stamp(10051037, StampGenre::EastDungeon, SIX)
);

/// East Dungeon stamp 7 (10051038), item: stamps slot 7 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_7: EventDef = base_event!(
    10051038,
    "Script.印章2",
    Item,
    stamp(10051038, StampGenre::EastDungeon, SEVEN)
);

/// East Dungeon stamp 8 (10051039), item: stamps slot 8 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_8: EventDef = base_event!(
    10051039,
    "Script.印章2",
    Item,
    stamp(10051039, StampGenre::EastDungeon, EIGHT)
);

/// East Dungeon stamp 9 (10051040), item: stamps slot 9 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_9: EventDef = base_event!(
    10051040,
    "Script.印章2",
    Item,
    stamp(10051040, StampGenre::EastDungeon, NINE)
);

/// East Dungeon stamp 10 (10051041), item: stamps slot 10 of the East Dungeon genre.
pub const EAST_DUNGEON_STAMP_10: EventDef = base_event!(
    10051041,
    "Script.印章2",
    Item,
    stamp(10051041, StampGenre::EastDungeon, TEN)
);

/// Bread Tree Forest stamp 1 (10051052), item: stamps slot 1 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_1: EventDef = base_event!(
    10051052,
    "Script.印章2",
    Item,
    stamp(10051052, StampGenre::BreadTreeForest, ONE)
);

/// Bread Tree Forest stamp 2 (10051053), item: stamps slot 2 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_2: EventDef = base_event!(
    10051053,
    "Script.印章2",
    Item,
    stamp(10051053, StampGenre::BreadTreeForest, TWO)
);

/// Bread Tree Forest stamp 3 (10051054), item: stamps slot 3 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_3: EventDef = base_event!(
    10051054,
    "Script.印章2",
    Item,
    stamp(10051054, StampGenre::BreadTreeForest, THREE)
);

/// Bread Tree Forest stamp 4 (10051055), item: stamps slot 4 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_4: EventDef = base_event!(
    10051055,
    "Script.印章2",
    Item,
    stamp(10051055, StampGenre::BreadTreeForest, FOUR)
);

/// Bread Tree Forest stamp 5 (10051056), item: stamps slot 5 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_5: EventDef = base_event!(
    10051056,
    "Script.印章2",
    Item,
    stamp(10051056, StampGenre::BreadTreeForest, FIVE)
);

/// Bread Tree Forest stamp 6 (10051057), item: stamps slot 6 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_6: EventDef = base_event!(
    10051057,
    "Script.印章2",
    Item,
    stamp(10051057, StampGenre::BreadTreeForest, SIX)
);

/// Bread Tree Forest stamp 7 (10051058), item: stamps slot 7 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_7: EventDef = base_event!(
    10051058,
    "Script.印章2",
    Item,
    stamp(10051058, StampGenre::BreadTreeForest, SEVEN)
);

/// Bread Tree Forest stamp 8 (10051059), item: stamps slot 8 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_8: EventDef = base_event!(
    10051059,
    "Script.印章2",
    Item,
    stamp(10051059, StampGenre::BreadTreeForest, EIGHT)
);

/// Bread Tree Forest stamp 9 (10051060), item: stamps slot 9 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_9: EventDef = base_event!(
    10051060,
    "Script.印章2",
    Item,
    stamp(10051060, StampGenre::BreadTreeForest, NINE)
);

/// Bread Tree Forest stamp 10 (10051061), item: stamps slot 10 of the Bread Tree Forest genre.
pub const BREAD_TREE_FOREST_STAMP_10: EventDef = base_event!(
    10051061,
    "Script.印章2",
    Item,
    stamp(10051061, StampGenre::BreadTreeForest, TEN)
);

/// God Wild Cave stamp 1 (10051072), item: stamps slot 1 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_1: EventDef = base_event!(
    10051072,
    "Script.印章2",
    Item,
    stamp(10051072, StampGenre::GodWildCave, ONE)
);

/// God Wild Cave stamp 2 (10051073), item: stamps slot 2 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_2: EventDef = base_event!(
    10051073,
    "Script.印章2",
    Item,
    stamp(10051073, StampGenre::GodWildCave, TWO)
);

/// God Wild Cave stamp 3 (10051074), item: stamps slot 3 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_3: EventDef = base_event!(
    10051074,
    "Script.印章2",
    Item,
    stamp(10051074, StampGenre::GodWildCave, THREE)
);

/// God Wild Cave stamp 4 (10051075), item: stamps slot 4 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_4: EventDef = base_event!(
    10051075,
    "Script.印章2",
    Item,
    stamp(10051075, StampGenre::GodWildCave, FOUR)
);

/// God Wild Cave stamp 5 (10051076), item: stamps slot 5 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_5: EventDef = base_event!(
    10051076,
    "Script.印章2",
    Item,
    stamp(10051076, StampGenre::GodWildCave, FIVE)
);

/// God Wild Cave stamp 6 (10051077), item: stamps slot 6 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_6: EventDef = base_event!(
    10051077,
    "Script.印章2",
    Item,
    stamp(10051077, StampGenre::GodWildCave, SIX)
);

/// God Wild Cave stamp 7 (10051078), item: stamps slot 7 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_7: EventDef = base_event!(
    10051078,
    "Script.印章2",
    Item,
    stamp(10051078, StampGenre::GodWildCave, SEVEN)
);

/// God Wild Cave stamp 8 (10051079), item: stamps slot 8 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_8: EventDef = base_event!(
    10051079,
    "Script.印章2",
    Item,
    stamp(10051079, StampGenre::GodWildCave, EIGHT)
);

/// God Wild Cave stamp 9 (10051080), item: stamps slot 9 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_9: EventDef = base_event!(
    10051080,
    "Script.印章2",
    Item,
    stamp(10051080, StampGenre::GodWildCave, NINE)
);

/// God Wild Cave stamp 10 (10051081), item: stamps slot 10 of the God Wild Cave genre.
pub const GOD_WILD_CAVE_STAMP_10: EventDef = base_event!(
    10051081,
    "Script.印章2",
    Item,
    stamp(10051081, StampGenre::GodWildCave, TEN)
);

/// Sea Cave stamp 1 (10051092), item: stamps slot 1 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_1: EventDef = base_event!(
    10051092,
    "Script.印章2",
    Item,
    stamp(10051092, StampGenre::SeaCave, ONE)
);

/// Sea Cave stamp 2 (10051093), item: stamps slot 2 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_2: EventDef = base_event!(
    10051093,
    "Script.印章2",
    Item,
    stamp(10051093, StampGenre::SeaCave, TWO)
);

/// Sea Cave stamp 3 (10051094), item: stamps slot 3 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_3: EventDef = base_event!(
    10051094,
    "Script.印章2",
    Item,
    stamp(10051094, StampGenre::SeaCave, THREE)
);

/// Sea Cave stamp 4 (10051095), item: stamps slot 4 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_4: EventDef = base_event!(
    10051095,
    "Script.印章2",
    Item,
    stamp(10051095, StampGenre::SeaCave, FOUR)
);

/// Sea Cave stamp 5 (10051096), item: stamps slot 5 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_5: EventDef = base_event!(
    10051096,
    "Script.印章2",
    Item,
    stamp(10051096, StampGenre::SeaCave, FIVE)
);

/// Sea Cave stamp 6 (10051097), item: stamps slot 6 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_6: EventDef = base_event!(
    10051097,
    "Script.印章2",
    Item,
    stamp(10051097, StampGenre::SeaCave, SIX)
);

/// Sea Cave stamp 7 (10051098), item: stamps slot 7 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_7: EventDef = base_event!(
    10051098,
    "Script.印章2",
    Item,
    stamp(10051098, StampGenre::SeaCave, SEVEN)
);

/// Sea Cave stamp 8 (10051099), item: stamps slot 8 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_8: EventDef = base_event!(
    10051099,
    "Script.印章2",
    Item,
    stamp(10051099, StampGenre::SeaCave, EIGHT)
);

/// Sea Cave stamp 9 (10159400), item: stamps slot 9 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_9: EventDef = base_event!(
    10159400,
    "Script.印章2",
    Item,
    stamp(10159400, StampGenre::SeaCave, NINE)
);

/// Sea Cave stamp 10 (10159401), item: stamps slot 10 of the Sea Cave genre.
pub const SEA_CAVE_STAMP_10: EventDef = base_event!(
    10159401,
    "Script.印章2",
    Item,
    stamp(10159401, StampGenre::SeaCave, TEN)
);

/// Light Tower stamp 1 (10051022), item: stamps slot 1 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_1: EventDef = base_event!(
    10051022,
    "Script.印章2",
    Item,
    stamp(10051022, StampGenre::LightTower, ONE)
);

/// Light Tower stamp 2 (10051023), item: stamps slot 2 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_2: EventDef = base_event!(
    10051023,
    "Script.印章2",
    Item,
    stamp(10051023, StampGenre::LightTower, TWO)
);

/// Light Tower stamp 3 (10051024), item: stamps slot 3 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_3: EventDef = base_event!(
    10051024,
    "Script.印章2",
    Item,
    stamp(10051024, StampGenre::LightTower, THREE)
);

/// Light Tower stamp 4 (10051025), item: stamps slot 4 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_4: EventDef = base_event!(
    10051025,
    "Script.印章2",
    Item,
    stamp(10051025, StampGenre::LightTower, FOUR)
);

/// Light Tower stamp 5 (10051026), item: stamps slot 5 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_5: EventDef = base_event!(
    10051026,
    "Script.印章2",
    Item,
    stamp(10051026, StampGenre::LightTower, FIVE)
);

/// Light Tower stamp 6 (10051027), item: stamps slot 6 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_6: EventDef = base_event!(
    10051027,
    "Script.印章2",
    Item,
    stamp(10051027, StampGenre::LightTower, SIX)
);

/// Light Tower stamp 7 (10051028), item: stamps slot 7 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_7: EventDef = base_event!(
    10051028,
    "Script.印章2",
    Item,
    stamp(10051028, StampGenre::LightTower, SEVEN)
);

/// Light Tower stamp 8 (10051029), item: stamps slot 8 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_8: EventDef = base_event!(
    10051029,
    "Script.印章2",
    Item,
    stamp(10051029, StampGenre::LightTower, EIGHT)
);

/// Light Tower stamp 9 (10051030), item: stamps slot 9 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_9: EventDef = base_event!(
    10051030,
    "Script.印章2",
    Item,
    stamp(10051030, StampGenre::LightTower, NINE)
);

/// Light Tower stamp 10 (10051031), item: stamps slot 10 of the Light Tower genre.
pub const LIGHT_TOWER_STAMP_10: EventDef = base_event!(
    10051031,
    "Script.印章2",
    Item,
    stamp(10051031, StampGenre::LightTower, TEN)
);

/// Undead City stamp 1 (10051042), item: stamps slot 1 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_1: EventDef = base_event!(
    10051042,
    "Script.印章2",
    Item,
    stamp(10051042, StampGenre::UndeadCity, ONE)
);

/// Undead City stamp 2 (10051043), item: stamps slot 2 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_2: EventDef = base_event!(
    10051043,
    "Script.印章2",
    Item,
    stamp(10051043, StampGenre::UndeadCity, TWO)
);

/// Undead City stamp 3 (10051044), item: stamps slot 3 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_3: EventDef = base_event!(
    10051044,
    "Script.印章2",
    Item,
    stamp(10051044, StampGenre::UndeadCity, THREE)
);

/// Undead City stamp 4 (10051045), item: stamps slot 4 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_4: EventDef = base_event!(
    10051045,
    "Script.印章2",
    Item,
    stamp(10051045, StampGenre::UndeadCity, FOUR)
);

/// Undead City stamp 5 (10051046), item: stamps slot 5 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_5: EventDef = base_event!(
    10051046,
    "Script.印章2",
    Item,
    stamp(10051046, StampGenre::UndeadCity, FIVE)
);

/// Undead City stamp 6 (10051047), item: stamps slot 6 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_6: EventDef = base_event!(
    10051047,
    "Script.印章2",
    Item,
    stamp(10051047, StampGenre::UndeadCity, SIX)
);

/// Undead City stamp 7 (10051048), item: stamps slot 7 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_7: EventDef = base_event!(
    10051048,
    "Script.印章2",
    Item,
    stamp(10051048, StampGenre::UndeadCity, SEVEN)
);

/// Undead City stamp 8 (10051049), item: stamps slot 8 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_8: EventDef = base_event!(
    10051049,
    "Script.印章2",
    Item,
    stamp(10051049, StampGenre::UndeadCity, EIGHT)
);

/// Undead City stamp 9 (10051050), item: stamps slot 9 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_9: EventDef = base_event!(
    10051050,
    "Script.印章2",
    Item,
    stamp(10051050, StampGenre::UndeadCity, NINE)
);

/// Undead City stamp 10 (10051051), item: stamps slot 10 of the Undead City genre.
pub const UNDEAD_CITY_STAMP_10: EventDef = base_event!(
    10051051,
    "Script.印章2",
    Item,
    stamp(10051051, StampGenre::UndeadCity, TEN)
);

/// Maimai Dungeon stamp 1 (10051062), item: stamps slot 1 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_1: EventDef = base_event!(
    10051062,
    "Script.印章2",
    Item,
    stamp(10051062, StampGenre::MaimaiDungeon, ONE)
);

/// Maimai Dungeon stamp 2 (10051063), item: stamps slot 2 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_2: EventDef = base_event!(
    10051063,
    "Script.印章2",
    Item,
    stamp(10051063, StampGenre::MaimaiDungeon, TWO)
);

/// Maimai Dungeon stamp 3 (10051064), item: stamps slot 3 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_3: EventDef = base_event!(
    10051064,
    "Script.印章2",
    Item,
    stamp(10051064, StampGenre::MaimaiDungeon, THREE)
);

/// Maimai Dungeon stamp 4 (10051065), item: stamps slot 4 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_4: EventDef = base_event!(
    10051065,
    "Script.印章2",
    Item,
    stamp(10051065, StampGenre::MaimaiDungeon, FOUR)
);

/// Maimai Dungeon stamp 5 (10051066), item: stamps slot 5 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_5: EventDef = base_event!(
    10051066,
    "Script.印章2",
    Item,
    stamp(10051066, StampGenre::MaimaiDungeon, FIVE)
);

/// Maimai Dungeon stamp 6 (10051067), item: stamps slot 6 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_6: EventDef = base_event!(
    10051067,
    "Script.印章2",
    Item,
    stamp(10051067, StampGenre::MaimaiDungeon, SIX)
);

/// Maimai Dungeon stamp 7 (10051068), item: stamps slot 7 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_7: EventDef = base_event!(
    10051068,
    "Script.印章2",
    Item,
    stamp(10051068, StampGenre::MaimaiDungeon, SEVEN)
);

/// Maimai Dungeon stamp 8 (10051069), item: stamps slot 8 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_8: EventDef = base_event!(
    10051069,
    "Script.印章2",
    Item,
    stamp(10051069, StampGenre::MaimaiDungeon, EIGHT)
);

/// Maimai Dungeon stamp 9 (10051070), item: stamps slot 9 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_9: EventDef = base_event!(
    10051070,
    "Script.印章2",
    Item,
    stamp(10051070, StampGenre::MaimaiDungeon, NINE)
);

/// Maimai Dungeon stamp 10 (10051071), item: stamps slot 10 of the Maimai Dungeon genre.
pub const MAIMAI_DUNGEON_STAMP_10: EventDef = base_event!(
    10051071,
    "Script.印章2",
    Item,
    stamp(10051071, StampGenre::MaimaiDungeon, TEN)
);

/// Titania Field stamp 1 (10051082), item: stamps slot 1 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_1: EventDef = base_event!(
    10051082,
    "Script.印章2",
    Item,
    stamp(10051082, StampGenre::TitaniaField, ONE)
);

/// Titania Field stamp 2 (10051083), item: stamps slot 2 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_2: EventDef = base_event!(
    10051083,
    "Script.印章2",
    Item,
    stamp(10051083, StampGenre::TitaniaField, TWO)
);

/// Titania Field stamp 3 (10051084), item: stamps slot 3 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_3: EventDef = base_event!(
    10051084,
    "Script.印章2",
    Item,
    stamp(10051084, StampGenre::TitaniaField, THREE)
);

/// Titania Field stamp 4 (10051085), item: stamps slot 4 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_4: EventDef = base_event!(
    10051085,
    "Script.印章2",
    Item,
    stamp(10051085, StampGenre::TitaniaField, FOUR)
);

/// Titania Field stamp 5 (10051086), item: stamps slot 5 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_5: EventDef = base_event!(
    10051086,
    "Script.印章2",
    Item,
    stamp(10051086, StampGenre::TitaniaField, FIVE)
);

/// Titania Field stamp 6 (10051087), item: stamps slot 6 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_6: EventDef = base_event!(
    10051087,
    "Script.印章2",
    Item,
    stamp(10051087, StampGenre::TitaniaField, SIX)
);

/// Titania Field stamp 7 (10051088), item: stamps slot 7 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_7: EventDef = base_event!(
    10051088,
    "Script.印章2",
    Item,
    stamp(10051088, StampGenre::TitaniaField, SEVEN)
);

/// Titania Field stamp 8 (10051089), item: stamps slot 8 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_8: EventDef = base_event!(
    10051089,
    "Script.印章2",
    Item,
    stamp(10051089, StampGenre::TitaniaField, EIGHT)
);

/// Titania Field stamp 9 (10051090), item: stamps slot 9 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_9: EventDef = base_event!(
    10051090,
    "Script.印章2",
    Item,
    stamp(10051090, StampGenre::TitaniaField, NINE)
);

/// Titania Field stamp 10 (10051091), item: stamps slot 10 of the Titania Field genre.
pub const TITANIA_FIELD_STAMP_10: EventDef = base_event!(
    10051091,
    "Script.印章2",
    Item,
    stamp(10051091, StampGenre::TitaniaField, TEN)
);

/// Dominian Field stamp 1 (10159402), item: stamps slot 1 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_1: EventDef = base_event!(
    10159402,
    "Script.印章2",
    Item,
    stamp(10159402, StampGenre::DominianField, ONE)
);

/// Dominian Field stamp 2 (10159403), item: stamps slot 2 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_2: EventDef = base_event!(
    10159403,
    "Script.印章2",
    Item,
    stamp(10159403, StampGenre::DominianField, TWO)
);

/// Dominian Field stamp 3 (10159404), item: stamps slot 3 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_3: EventDef = base_event!(
    10159404,
    "Script.印章2",
    Item,
    stamp(10159404, StampGenre::DominianField, THREE)
);

/// Dominian Field stamp 4 (10159405), item: stamps slot 4 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_4: EventDef = base_event!(
    10159405,
    "Script.印章2",
    Item,
    stamp(10159405, StampGenre::DominianField, FOUR)
);

/// Dominian Field stamp 5 (10159406), item: stamps slot 5 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_5: EventDef = base_event!(
    10159406,
    "Script.印章2",
    Item,
    stamp(10159406, StampGenre::DominianField, FIVE)
);

/// Dominian Field stamp 6 (10159407), item: stamps slot 6 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_6: EventDef = base_event!(
    10159407,
    "Script.印章2",
    Item,
    stamp(10159407, StampGenre::DominianField, SIX)
);

/// Dominian Field stamp 7 (10159408), item: stamps slot 7 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_7: EventDef = base_event!(
    10159408,
    "Script.印章2",
    Item,
    stamp(10159408, StampGenre::DominianField, SEVEN)
);

/// Dominian Field stamp 8 (10159409), item: stamps slot 8 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_8: EventDef = base_event!(
    10159409,
    "Script.印章2",
    Item,
    stamp(10159409, StampGenre::DominianField, EIGHT)
);

/// Dominian Field stamp 9 (10159410), item: stamps slot 9 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_9: EventDef = base_event!(
    10159410,
    "Script.印章2",
    Item,
    stamp(10159410, StampGenre::DominianField, NINE)
);

/// Dominian Field stamp 10 (10159411), item: stamps slot 10 of the Dominian Field genre.
pub const DOMINIAN_FIELD_STAMP_10: EventDef = base_event!(
    10159411,
    "Script.印章2",
    Item,
    stamp(10159411, StampGenre::DominianField, TEN)
);

// ---- Anytime Warehouse ----

const ANYTIME_WAREHOUSE_ITEM: u32 = 10065100;

/// Anytime Warehouse (90000157), item 10065100: uses up the item to open the Acropolis warehouse from anywhere.
pub const ANYTIME_WAREHOUSE: EventDef = event_def(
    90000157,
    "Script.S90000157",
    EventKind::Npc,
    anytime_warehouse,
);

fn anytime_warehouse(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx
            .select(
                "Select expansion location",
                "",
                &["Acropolis", "Do nothing"],
            )
            .await?
            == 1
        {
            // security: the take fails without the item, so dropping it during the menu opens no warehouse
            ctx.take_item(ANYTIME_WAREHOUSE_ITEM, 1)?;
            ctx.open_ware_house(WarehousePlace::Acropolis).await?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    SKILL_BOX_1A,
    SKILL_BOX_1A_PHYS,
    SKILL_BOX_1A_MAGIC,
    SKILL_BOX_1B,
    SKILL_BOX_1B_PHYS,
    SKILL_BOX_1B_MAGIC,
    EXPERT_BOX_A,
    EXPERT_BOX_A_PHYS,
    EXPERT_BOX_A_MAGIC,
    EXPERT_BOX_B,
    EXPERT_BOX_B_PHYS,
    EXPERT_BOX_B_MAGIC,
    TECH_BOX_A,
    TECH_BOX_B,
    TECH_BOX_B_PHYS,
    TECH_BOX_B_MAGIC,
    SELECTION_BOX_A,
    PURURU_STAMP,
    MILKY_PICHU_STAMP,
    AMBER_JELLY_STAMP,
    GURU_STAMP,
    YELLOW_PURURU_STAMP,
    TAR_JELLY_STAMP,
    GREEN_PURURU_STAMP,
    MAGIC_PURURU_STAMP,
    RED_JELLY_STAMP,
    LOST_METAL_BALL_STAMP,
    SEA_URCHIN_STAMP,
    CRAWLER_STAMP,
    KILLER_BEE_STAMP,
    CUCKOO_STAMP,
    BAUU_STAMP,
    SALAD_SEA_URCHIN_STAMP,
    CATERPILLAR_STAMP,
    EARTH_SPIDER_STAMP,
    LARGE_CRAWLER_STAMP,
    BEAR_STAMP,
    CRIMSON_BAUU_STAMP,
    ANCIENT_CUCKOO_CHICKEN_STAMP,
    YELDER_WORM_STAMP,
    FLYING_FISH_STAMP,
    ICE_CRACK_ACID_STAMP,
    WHITE_PANG_BEAST_STAMP,
    POLAR_BEAR_STAMP,
    UNICORN_STAMP,
    MOJIE_STAMP,
    CRYSTAL_STAMP,
    SAND_CRAWLER_STAMP,
    TANKER_STAMP,
    HORNET_STAMP,
    LUPUS_STAMP,
    MUMMY_STAMP,
    SKELETON_STAMP,
    QUEEN_BEE_STAMP,
    POISON_LIZARD_STAMP,
    DAKAR_STAMP,
    DESTROYER_RX1_STAMP,
    ZIRCON_I_STAMP,
    DRACHY_STAMP,
    LITTLE_UFO_STAMP,
    CAVE_LOKI_STAMP,
    MOJILL_STAMP,
    DRY_CORPSE_STAMP,
    CAVE_FLYING_FISH_STAMP,
    ZOMBIE_STAMP,
    LIGHTNING_UFO_STAMP,
    THUNDER_FISH_STAMP,
    EKI_STAMP,
    ROUND_LIDO_STAMP,
    PENGUIN_STAMP,
    SNOWFLAKE_CRYSTAL_STAMP,
    FAMILIAR_STAMP,
    CYCLOPS_STAMP,
    DARK_FEATHER_STAMP,
    THUNDERBIRD_STAMP,
    REAPER_STAMP,
    DE_BODHI_STAMP,
    TARANTULA_STAMP,
    KOBALT_STAMP,
    CRIMSON_JIBA_STAMP,
    DREAM_STARDUST_STAMP,
    METAL_SEA_URCHIN_STAMP,
    ZIRCON_II_STAMP,
    KABUL_STAMP,
    KILLER_BEAST_STAMP,
    METAL_BALL_STAMP,
    BLACK_BEAR_STAMP,
    MINI_LIDO_STAMP,
    CLUB_ARCANA_STAMP,
    SKELETON_ARCHER_STAMP,
    DIAMOND_ARCANA_STAMP,
    HEART_ARCANA_STAMP,
    SPADE_ARCANA_STAMP,
    ARCANA_JACK_STAMP,
    AOGO_STAMP,
    ARCANA_QUEEN_STAMP,
    HEAVY_SOLDIER_STAMP,
    LAVA_PURURU_STAMP,
    ANTARCTIC_PENGUIN_STAMP,
    KANG_KANG_STAMP,
    TROPICAL_FLYING_FISH_STAMP,
    SINAMO_STAMP,
    LLOYTE_STAMP,
    PRIPURI_STAMP,
    JIKU_STAMP,
    RAGE_UFO_STAMP,
    DESTROYER_RX3_STAMP,
    WHITE_FAMILIAR_STAMP,
    DIVEST_STAMP,
    CURSER_STAMP,
    CHIMERA_STAMP,
    LAMIA_STAMP,
    DESTROYER_TANK_STAMP,
    PIROSH_STAMP,
    DOMINIAN_APOSTATE_STAMP,
    DOMINIAN_HIGH_APOSTATE_STAMP,
    PHOENIX_STAMP,
    LOINCLOTH_STAMP,
    DAMAGED_STITCHED_DOLL_STAMP,
    STRONGEST_MAGIC_BEAST_STAMP,
    WHITE_BEAR_STAMP,
    ROYAL_LUPUS_STAMP,
    GIANT_CUCKOO_STAMP,
    THUNDER_KING_STAMP,
    UNDERWORLD_KING_STAMP,
    BAU_STAMP,
    TSUCHIGUMO_STAMP,
    BIG_CRAWLER_STAMP,
    BEAR_STAMP_10051011,
    SPECIAL2_STAMP_1,
    SPECIAL2_STAMP_2,
    SPECIAL2_STAMP_3,
    SPECIAL2_STAMP_4,
    SPECIAL2_STAMP_5,
    SPECIAL2_STAMP_6,
    SPECIAL2_STAMP_7,
    SPECIAL2_STAMP_8,
    SPECIAL2_STAMP_9,
    SPECIAL2_STAMP_10,
    NORTHAN_UNDERGROUND_STAMP_1,
    NORTHAN_UNDERGROUND_STAMP_2,
    NORTHAN_UNDERGROUND_STAMP_3,
    NORTHAN_UNDERGROUND_STAMP_4,
    NORTHAN_UNDERGROUND_STAMP_5,
    NORTHAN_UNDERGROUND_STAMP_6,
    NORTHAN_UNDERGROUND_STAMP_7,
    NORTHAN_UNDERGROUND_STAMP_8,
    NORTHAN_UNDERGROUND_STAMP_9,
    NORTHAN_UNDERGROUND_STAMP_10,
    EAST_DUNGEON_STAMP_1,
    EAST_DUNGEON_STAMP_2,
    EAST_DUNGEON_STAMP_3,
    EAST_DUNGEON_STAMP_4,
    EAST_DUNGEON_STAMP_5,
    EAST_DUNGEON_STAMP_6,
    EAST_DUNGEON_STAMP_7,
    EAST_DUNGEON_STAMP_8,
    EAST_DUNGEON_STAMP_9,
    EAST_DUNGEON_STAMP_10,
    BREAD_TREE_FOREST_STAMP_1,
    BREAD_TREE_FOREST_STAMP_2,
    BREAD_TREE_FOREST_STAMP_3,
    BREAD_TREE_FOREST_STAMP_4,
    BREAD_TREE_FOREST_STAMP_5,
    BREAD_TREE_FOREST_STAMP_6,
    BREAD_TREE_FOREST_STAMP_7,
    BREAD_TREE_FOREST_STAMP_8,
    BREAD_TREE_FOREST_STAMP_9,
    BREAD_TREE_FOREST_STAMP_10,
    GOD_WILD_CAVE_STAMP_1,
    GOD_WILD_CAVE_STAMP_2,
    GOD_WILD_CAVE_STAMP_3,
    GOD_WILD_CAVE_STAMP_4,
    GOD_WILD_CAVE_STAMP_5,
    GOD_WILD_CAVE_STAMP_6,
    GOD_WILD_CAVE_STAMP_7,
    GOD_WILD_CAVE_STAMP_8,
    GOD_WILD_CAVE_STAMP_9,
    GOD_WILD_CAVE_STAMP_10,
    SEA_CAVE_STAMP_1,
    SEA_CAVE_STAMP_2,
    SEA_CAVE_STAMP_3,
    SEA_CAVE_STAMP_4,
    SEA_CAVE_STAMP_5,
    SEA_CAVE_STAMP_6,
    SEA_CAVE_STAMP_7,
    SEA_CAVE_STAMP_8,
    SEA_CAVE_STAMP_9,
    SEA_CAVE_STAMP_10,
    LIGHT_TOWER_STAMP_1,
    LIGHT_TOWER_STAMP_2,
    LIGHT_TOWER_STAMP_3,
    LIGHT_TOWER_STAMP_4,
    LIGHT_TOWER_STAMP_5,
    LIGHT_TOWER_STAMP_6,
    LIGHT_TOWER_STAMP_7,
    LIGHT_TOWER_STAMP_8,
    LIGHT_TOWER_STAMP_9,
    LIGHT_TOWER_STAMP_10,
    UNDEAD_CITY_STAMP_1,
    UNDEAD_CITY_STAMP_2,
    UNDEAD_CITY_STAMP_3,
    UNDEAD_CITY_STAMP_4,
    UNDEAD_CITY_STAMP_5,
    UNDEAD_CITY_STAMP_6,
    UNDEAD_CITY_STAMP_7,
    UNDEAD_CITY_STAMP_8,
    UNDEAD_CITY_STAMP_9,
    UNDEAD_CITY_STAMP_10,
    MAIMAI_DUNGEON_STAMP_1,
    MAIMAI_DUNGEON_STAMP_2,
    MAIMAI_DUNGEON_STAMP_3,
    MAIMAI_DUNGEON_STAMP_4,
    MAIMAI_DUNGEON_STAMP_5,
    MAIMAI_DUNGEON_STAMP_6,
    MAIMAI_DUNGEON_STAMP_7,
    MAIMAI_DUNGEON_STAMP_8,
    MAIMAI_DUNGEON_STAMP_9,
    MAIMAI_DUNGEON_STAMP_10,
    TITANIA_FIELD_STAMP_1,
    TITANIA_FIELD_STAMP_2,
    TITANIA_FIELD_STAMP_3,
    TITANIA_FIELD_STAMP_4,
    TITANIA_FIELD_STAMP_5,
    TITANIA_FIELD_STAMP_6,
    TITANIA_FIELD_STAMP_7,
    TITANIA_FIELD_STAMP_8,
    TITANIA_FIELD_STAMP_9,
    TITANIA_FIELD_STAMP_10,
    DOMINIAN_FIELD_STAMP_1,
    DOMINIAN_FIELD_STAMP_2,
    DOMINIAN_FIELD_STAMP_3,
    DOMINIAN_FIELD_STAMP_4,
    DOMINIAN_FIELD_STAMP_5,
    DOMINIAN_FIELD_STAMP_6,
    DOMINIAN_FIELD_STAMP_7,
    DOMINIAN_FIELD_STAMP_8,
    DOMINIAN_FIELD_STAMP_9,
    DOMINIAN_FIELD_STAMP_10,
    ANYTIME_WAREHOUSE,
];
