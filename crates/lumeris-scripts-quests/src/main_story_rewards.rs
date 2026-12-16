//! What finishing each Main Story navi step pays and needs. One row per navi step id, from the step table and its
//! step mapping in `docs/trace/main-story/` (rewards are the 2017 values). A step without a row pays nothing.
//! [`crate::main_story::advance`] applies a row once, when the step moves; warps and item checks the chapter module
//! already runs are not repeated here.

/// One navi step's gate and payout.
pub struct Rule {
    pub step: u32,
    /// Lowest base level that may finish the step; 0 = none.
    pub min_lv: u8,
    pub exp: u32,
    pub jexp: u32,
    pub gold: u32,
    /// Gold the step costs.
    pub fee: u32,
    /// EP charged into the EP Battery of a DEM.
    pub ep: u32,
    pub take: &'static [(u32, u16)],
    pub give: &'static [(u32, u16)],
    /// Title unlocked; 0 = none.
    pub title: u32,
    /// Tile the PC is sent to afterwards.
    pub warp: Option<(u32, u8, u8)>,
}

const fn r(step: u32) -> Rule {
    Rule { step, min_lv: 0, exp: 0, jexp: 0, gold: 0, fee: 0, ep: 0, take: &[], give: &[], title: 0, warp: None }
}

impl Rule {
    const fn lv(mut self, lv: u8) -> Self {
        self.min_lv = lv;
        self
    }
    const fn pay(mut self, exp: u32, jexp: u32, gold: u32) -> Self {
        self.exp = exp;
        self.jexp = jexp;
        self.gold = gold;
        self
    }
    const fn ep(mut self, ep: u32) -> Self {
        self.ep = ep;
        self
    }
    const fn fee(mut self, fee: u32) -> Self {
        self.fee = fee;
        self
    }
    const fn take(mut self, items: &'static [(u32, u16)]) -> Self {
        self.take = items;
        self
    }
    const fn give(mut self, items: &'static [(u32, u16)]) -> Self {
        self.give = items;
        self
    }
    const fn title(mut self, id: u32) -> Self {
        self.title = id;
        self
    }
    const fn warp(mut self, map: u32, x: u8, y: u8) -> Self {
        self.warp = Some((map, x, y));
        self
    }
}

const TITANIA_EAST_PLAINS: u32 = 11025000;
const BAMBOO_ROD: u32 = 60088200;
const SHRIMP: u32 = 10104900;
const HORSE_MACKEREL: u32 = 10108700;
const TONKA_PERMIT: u32 = 10042300;
const UNMELTING_ICE: u32 = 10019350;
const ICE_QUEEN_RECORD: u32 = 10053007;

const G: u32 = 50_000;
/// A story field clear pays double gold.
const FIELD_G: u32 = 100_000;

const RECIPE_CATALOG: u32 = 10029515;
const WOODEN_SPEAR: u32 = 60060000;
const SPEAR: u32 = 60060200;
const FANCY_THREAD: u32 = 10019803;
const MORG_CHARCOAL: u32 = 10016700;
const PEARL: u32 = 10043400;
const FIRE_SCROLL: u32 = 10171200;
const WIND_SCROLL: u32 = 10171300;
const WATER_SCROLL: u32 = 10171400;
const EARTH_SCROLL: u32 = 10171500;
const LIGHT_SCROLL: u32 = 10171600;
const DARK_SCROLL: u32 = 10171700;
const ARMORY_PASS: u32 = 10021000;
const CIEL_SCARF_BLUE: u32 = 50091201;
const EMIL_DRAGON_FEATHER: u32 = 50092900;
const WORLD_ORB: u32 = 10039800;
const HASTUR: u32 = 10176600;
/// 称号「真実の心」 (title_info.csv id 29, Heart of Truth).
const HEART_OF_TRUTH: u32 = 29;

const FAREAST: u32 = 10057000;
const FORTRESS: u32 = 10054000;
const YOKO_HOUSE: u32 = 30090001;
const MORG: u32 = 10060000;
const LIGHT_TOWER: u32 = 20146000;
const TONKA: u32 = 10062000;
const MAIMAI: u32 = 10059000;
const SKY_TOWER_EMIL: u32 = 10058000;
const SKY_TOWER_TITANIA: u32 = 11058000;
const UPTOWN: u32 = 10023000;
const DOWNTOWN: u32 = 10024000;
const WEST_FORT: u32 = 12021000;
const BATTLESHIP_UNDERGROUND: u32 = 22197000;
const EL_CIEL_UPPER: u32 = 11023000;
const ANCIENT_ARK_LOBBY: u32 = 10065000;
const TINY_ISLAND: u32 = 10071000;
const ISLAND_OF_THE_OCEAN: u32 = 11075000;

pub static RULES: &[Rule] = &[
    // --- The Path We Walk (navi event 1): Lv50 and the tutorial done to start ---
    r(10011540).lv(50).pay(1_104_276, 21_286_967, G),
    // East Dungeon story field (synced to Lv55)
    r(10011541).pay(1_400_574, 2_178_564, FIELD_G),
    // two talks: the second sends the PC to the fortress
    r(10011542).lv(55).pay(296_282 + 378_126, 296_282 + 378_126, 2 * G).give(&[(RECIPE_CATALOG, 1)]).warp(FORTRESS, 158, 140),
    // Marsha in the headquarters: the synthesis lesson materials, then Yoko's House
    r(10011550).give(&[(WOODEN_SPEAR, 1), (SPEAR, 1), (FANCY_THREAD, 1)]).warp(YOKO_HOUSE, 4, 3),
    r(10011560).pay(2_762_732, 21_634_323, G).warp(FAREAST, 250, 112),
    // the light scroll is handed over before the Undead Castle story field
    r(10011570).lv(60).pay(472_184, 472_184, G).give(&[(LIGHT_SCROLL, 1)]),
    // Undead Castle story field (Lv65) and two talks in the breadbasket
    r(10011580).pay(2_583_354 + 768_524 + 6_591_713, 3_926_618 + 768_524 + 22_177_690, FIELD_G + 2 * G).warp(FAREAST, 250, 112),
    r(10011590).lv(70),
    r(10011600).warp(MORG, 153, 163),
    r(10011610).pay(558_346, 558_346, G).warp(LIGHT_TOWER, 195, 139),
    // every element scroll before the Light Tower story field (Lv75), then Belial's talk
    r(10011620)
        .pay(4_265_574 + 2_654_930, 6_447_762 + 21_818_770, FIELD_G + G)
        .give(&[(FIRE_SCROLL, 1), (WIND_SCROLL, 1), (WATER_SCROLL, 1), (EARTH_SCROLL, 1), (DARK_SCROLL, 1)])
        .warp(MORG, 153, 163),
    r(10011630).lv(75).warp(TONKA, 74, 70),
    // three talks with Marsha; the Lv80 one sends the PC to Mai Mai Island
    r(10011640)
        .pay(949_583 + 1_550_384 + 1_532_670, 949_583 + 1_550_384 + 1_532_670, 3 * G)
        .give(&[(MORG_CHARCOAL, 5)])
        .warp(MAIMAI, 86, 140),
    // Mai Mai Ruins story field (Lv85)
    r(10011650).lv(80).pay(7_323_444, 9_262_908, FIELD_G),
    // Tea Tree in the water prison, then the undersea cave story field (Lv90): its clear hands over the pearl
    r(10011660).lv(85).pay(2_180_965 + 11_192_829, 2_180_965 + 14_600_670, FIELD_G).give(&[(PEARL, 1)]),
    r(10011670).take(&[(PEARL, 1)]),
    r(10011680).pay(6_743_195, 6_743_195, G).warp(SKY_TOWER_EMIL, 130, 155),
    // --- World in Motion 1 (navi event 2) ---
    r(10010000).pay(567_650, 1_908_010, G).warp(UPTOWN, 78, 107),
    r(10010001).pay(662_259, 2_226_011, G).give(&[(ARMORY_PASS, 3)]),
    r(10010002).pay(662_260, 2_226_011, G),
    r(10010003).pay(851_475, 2_862_016, G),
    r(10010004).pay(851_476, 2_862_016, G),
    r(10010005).pay(946_084 + 946_085, 3_180_018 * 2, 2 * G).warp(WEST_FORT, 60, 132),
    r(10010007).pay(1_135_302, 3_816_020, G),
    // the page prints 11,324,518; the rows around it rise by ~190,000 a step, so it reads 1,324,518
    r(10010008).pay(1_324_518, 4_452_023, G),
    r(10010010).pay(1_513_734, 5_088_027, G),
    // --- World in Motion 2, Emil and R'lyeh route (navi event 3) ---
    r(10010050).pay(592_331, 1_990_967, G),
    r(10010051).pay(789_775, 2_654_623, G),
    r(10010054).pay(987_219, 3_318_278, G),
    r(10010055).pay(1_579_549, 5_309_247, G),
    r(10010056).pay(1_474_247, 4_955_296, G).ep(31),
    r(10010057).pay(1_566_387, 5_265_002, G).ep(33),
    r(10010058).pay(1_750_667, 5_884_415, G).ep(37),
    r(10010060).pay(1_934_947, 6_503_826, G).ep(38),
    r(10010061).pay(2_487_790, 8_362_062, G).ep(51),
    // --- World in Motion 2, Belial route (navi event 4) ---
    r(10010100).pay(197_443, 663_655, G),
    r(10010101).pay(197_444, 663_656, G),
    r(10010102).pay(197_444, 663_656, G),
    r(10010103).pay(236_932, 796_386, G),
    r(10010104).pay(276_421, 929_118, G),
    r(10010105).pay(276_421, 929_119, G),
    r(10010106).pay(315_909, 1_061_849, G),
    r(10010107).pay(315_910, 1_061_849, G),
    r(10010108).pay(355_398, 1_194_580, G),
    r(10010109).pay(355_399, 1_194_581, G),
    r(10010110).pay(394_888, 1_327_311, G),
    r(10010112).pay(394_888, 1_327_312, G),
    r(10010113).pay(434_377, 1_460_043, G),
    r(10010114).pay(1_474_247, 4_955_296, G).ep(31),
    r(10010115).pay(1_566_387, 5_265_002, G).ep(33),
    r(10010116).pay(1_750_667, 5_884_415, G).ep(37),
    r(10010118).pay(1_934_947, 6_503_826, G).ep(38),
    r(10010119).pay(2_487_790, 8_362_062, G).ep(51),
    // --- World in Motion 2, Marsha route (navi event 5) ---
    r(10010150).pay(394_888, 1_327_312, G).ep(8),
    r(10010151).pay(434_376, 1_460_042, G).ep(9),
    r(10010152).pay(434_377, 1_460_043, G).ep(9),
    r(10010153).pay(473_864, 1_592_773, G).ep(10).fee(1),
    r(10010154).pay(473_865, 1_592_774, G).ep(10),
    r(10010155).pay(513_353, 1_725_505, G).ep(10),
    r(10010156).pay(513_354, 1_725_505, G).ep(11),
    r(10010157).pay(710_797, 2_389_161, G).ep(15),
    r(10010158).pay(1_474_247, 4_955_296, G).ep(31),
    r(10010159).pay(1_566_387, 5_265_002, G).ep(33),
    r(10010160).pay(1_750_667, 5_884_415, G).ep(37),
    r(10010162).pay(1_934_947, 6_503_826, G).ep(38),
    r(10010163).pay(2_487_790, 8_362_062, G).ep(51),
    // --- World in Motion 3 (navi event 6) ---
    r(10010250).pay(370_206, 1_244_354, G),
    r(10010251).pay(370_207, 1_244_355, G),
    r(10010252).pay(555_311, 1_866_531, G),
    r(10010253).pay(555_311, 1_866_531, G),
    r(10010254).pay(555_310, 1_866_532, G),
    r(10010255).pay(740_413, 2_488_709, G),
    r(10010256).pay(740_414, 2_488_710, G),
    r(10010257).pay(740_413, 2_488_709, G),
    r(10010258).pay(925_517, 3_110_886, G),
    r(10010259).pay(925_518, 3_110_887, G),
    r(10010261).pay(925_518, 3_110_887, G).warp(BATTLESHIP_UNDERGROUND, 16, 23),
    r(10010262).pay(1_110_621, 3_733_064, G),
    r(10010263).pay(1_110_620, 3_733_063, G),
    // Demropolis story field (Lv95)
    r(10010264).pay(5_553_103, 18_665_317, G).warp(WEST_FORT, 60, 132),
    r(10010265).pay(3_331_862, 11_199_190, G),
    // --- Beyond the Truth (navi event 7): base Lv99 to start ---
    r(10010390).lv(99).pay(41_160_540, 7_494_566, G).warp(WEST_FORT, 60, 132),
    r(10010400).pay(50_307_328, 9_160_026, G),
    r(10010420).pay(59_454_115, 10_825_486, G).warp(EL_CIEL_UPPER, 44, 127),
    r(10010430).pay(77_747_689, 14_156_405, G).give(&[(CIEL_SCARF_BLUE, 1)]),
    r(10010440).pay(3_479_755, 633_598, G),
    r(10010450).pay(3_479_756, 633_598, G),
    r(10010460).pay(6_959_512, 1_267_198, G),
    r(10010470).pay(6_959_512, 1_267_198, G),
    r(10010480).pay(6_959_511, 1_267_197, G).warp(ANCIENT_ARK_LOBBY, 62, 8),
    r(10010490).pay(6_959_511, 1_267_197, G),
    r(10010500).pay(10_439_268, 1_900_797, G),
    r(10010510).pay(10_439_268, 1_900_797, G),
    r(10010520).pay(10_439_267, 1_900_796, G),
    r(10010530).pay(10_439_267, 1_900_796, G).warp(SKY_TOWER_EMIL, 131, 240),
    r(10010540).pay(13_919_024, 2_534_395, G),
    r(10010550).pay(13_919_024, 2_534_395, G),
    r(10010560).pay(13_919_023, 2_534_394, G).warp(SKY_TOWER_TITANIA, 137, 243),
    r(10010570).pay(13_919_023, 2_534_394, G),
    r(10010580).pay(13_919_024, 2_534_394, G).warp(TINY_ISLAND, 71, 141),
    r(10010590).pay(17_398_780, 3_167_993, G),
    r(10010600).pay(17_398_779, 3_167_993, G).warp(SKY_TOWER_EMIL, 131, 240),
    r(10010610).pay(17_398_779, 3_167_993, G),
    r(10010620).pay(17_398_780, 3_167_993, G),
    r(10010630).pay(20_878_536, 3_801_593, G),
    r(10010640).pay(20_878_535, 3_801_592, G),
    r(10010650).pay(20_878_536, 3_801_593, G),
    r(10010660).pay(20_878_535, 3_801_592, G),
    r(10010670).pay(20_878_536, 3_801_593, G),
    r(10010680).pay(20_878_535, 3_801_592, G).warp(ISLAND_OF_THE_OCEAN, 15, 7),
    r(10010690).pay(20_878_535, 3_801_592, G),
    r(10010700).pay(20_878_536, 3_801_592, G).warp(TINY_ISLAND, 71, 141),
    // Tita, then the rampaging mystery man in the other dimension (two gold rewards)
    r(10010710).pay(20_878_536, 3_801_593, 2 * G).warp(SKY_TOWER_EMIL, 131, 240),
    r(10010720).pay(27_838_047, 5_068_789, G),
    r(10010740).pay(25_054_242, 4_561_911, G),
    r(10010760).pay(25_054_243, 4_561_911, G),
    r(10010770).pay(25_054_242, 4_561_910, G),
    r(10010780).pay(29_229_949, 5_322_229, G),
    // the abyss story field (Lv105)
    r(10010790).pay(45_932_778, 8_363_503, G),
    r(10010800).pay(29_229_949, 5_322_228, G),
    r(10010810).pay(33_405_656, 6_082_547, G),
    // the rampaging Emil in the South Acronia Plains, then Marsha
    r(10010820).pay(33_405_656, 6_082_548, G).warp(DOWNTOWN, 197, 167),
    // the whale rock story field (Lv105)
    r(10010830).pay(83_514_141, 15_206_367, G).ep(76),
    r(10010840).pay(62_635_606, 11_404_775, G).ep(56).give(&[(EMIL_DRAGON_FEATHER, 1)]),
    // --- Twilight of Ruin (navi event 8) ---
    r(10011900).pay(1_439_259, 338_509, G).ep(5),
    r(10011910).pay(1_919_013, 451_345, G).ep(7),
    r(10011920).pay(2_398_766, 564_182, G).ep(10),
    r(10011930).pay(2_878_519, 677_019, G).ep(12),
    r(10011940).pay(3_358_272, 789_854, G).ep(13),
    r(10011950).pay(3_838_025, 902_690, G).ep(14),
    r(10011960).pay(4_797_532, 1_128_364, G).ep(19),
    r(10011970).pay(2_878_518, 677_018, G).ep(11),
    r(10011980).pay(3_358_273, 789_855, G).ep(13),
    r(10011990).pay(3_838_025, 902_690, G).ep(15),
    r(10012000).pay(4_797_531, 1_128_364, G).ep(18),
    r(10012010).pay(3_838_026, 902_691, G).ep(15),
    r(10012020).pay(4_797_531, 1_128_363, G).ep(19),
    // Hastur's memories and mind, run one after another once Sharon's fight resumes the story
    r(10012040).pay(479_753 + 959_507 + 959_507 + 1_439_259, 112_836 + 225_673 + 225_673 + 338_510, 4 * G).ep(1 + 3 + 4 + 5),
    // story field "Stop Hastur's ambition!" (reborn Lv65)
    r(10012050).pay(53_461_214, 8_198_584, G).ep(112),
    r(10012060).pay(22_721_015, 3_484_398, G).ep(47),
    r(10012070).pay(24_057_547, 3_689_364, G).ep(50),
    r(10012080).pay(33_413_259, 5_124_116, G).ep(71),
    // story field "Train with the Titania Dragon!" (reborn Lv85)
    r(10012090).pay(28_099_014, 15_911_505, G).ep(117),
    r(10012100)
        .pay(52_183_884, 29_549_939, G)
        .ep(219)
        .give(&[(WORLD_ORB, 1), (HASTUR, 1)])
        .title(HEART_OF_TRUTH),
    // --- Shared Feelings (navi event 9) ---
    r(10012110).pay(100_137_085, 12_701_605, G),
    r(10012120).pay(150_205_629, 19_052_408, G),
    r(10012130).pay(200_274_170, 25_403_212, G),
    r(10012140).pay(200_274_172, 25_403_212, G),
    r(10012150).pay(250_342_713, 31_754_014, G),
    r(10012160).pay(300_411_256, 38_104_817, G),
    // Dionis
    r(10012180).pay(600_822_514, 79_209_635, G),
    // the transformed Emil in Tonka City
    r(10012200).pay(700_959_598, 88_911_240, G),
    r(10012210).pay(350_479_800, 44_455_621, G),
    // story field "Purify Morg's miasma!" (reborn Lv110)
    r(10012220).pay(801_096_684, 101_612_846, G),
    r(10012230).pay(400_548_342, 50_806_424, G),
    r(10012240).pay(450_616_885, 57_157_227, G),
    // the final story field; Emil hands out the Chronicle BOX afterwards
    r(10012250).pay(500_685_427, 63_508_028, G),
    // --- The Deep Green Door 1 (navi event 14): no EXP rows in the reward table ---
    r(10011000).warp(TITANIA_EAST_PLAINS, 6, 128),
    r(10011060).give(&[(BAMBOO_ROD, 1), (SHRIMP, 10)]),
    r(10011070).take(&[(HORSE_MACKEREL, 1)]),
    // --- The Deep Green Door 2 (navi event 15) ---
    r(10011110).warp(TITANIA_EAST_PLAINS, 6, 128),
    r(10011140).take(&[(TONKA_PERMIT, 1)]).warp(10062000, 174, 122),
    r(10011170).fee(200).warp(10059000, 70, 148),
    r(10011190).warp(10023000, 127, 150),
    // --- Eternal Bond 1 (navi event 16) ---
    r(10011270).warp(10031000, 123, 131),
    // --- Memories of the Ice Queen (navi event 17) ---
    r(10011330).take(&[(UNMELTING_ICE, 1)]),
    r(10011350).warp(20211000, 97, 39),
    r(10011370).give(&[(ICE_QUEEN_RECORD, 1)]),
    // --- The Red Ancient City (navi event 18) ---
    r(10011420).warp(10090001, 89, 32),
    r(10011450).warp(10090000, 46, 100),
    r(10011510).warp(50217000, 30, 36),
    r(10011530).pay(0, 0, 60_000),
];

/// The row of navi step `step`, if it has one.
pub fn rule(step: u32) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.step == step)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::main_story::{E1, E2, E3, E4, E5, E6, E7, E8, E9, E14, E15, E16, E17, E18};

    #[test]
    fn every_row_is_a_main_story_step_once() {
        let steps: Vec<u32> =
            [&E1, &E2, &E3, &E4, &E5, &E6, &E7, &E8, &E9, &E14, &E15, &E16, &E17, &E18]
                .iter()
                .flat_map(|c| c.steps.iter().copied())
                .collect();
        for (i, r) in RULES.iter().enumerate() {
            assert!(steps.contains(&r.step), "row {i}: {} is no Main Story navi step", r.step);
            assert!(RULES[..i].iter().all(|o| o.step != r.step), "row {i}: {} listed twice", r.step);
        }
    }

    #[test]
    fn spot_values() {
        let r = rule(10011680).unwrap();
        assert_eq!((r.exp, r.jexp, r.gold), (6_743_195, 6_743_195, 50_000));
        let r = rule(10012100).unwrap();
        assert_eq!((r.ep, r.title), (219, HEART_OF_TRUTH));
        assert!(rule(10010006).is_none(), "a step without a reward row pays nothing");
    }
}
