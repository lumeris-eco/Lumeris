//! Item events, group 26: the ECO lottery choose-one boxes (Alma, Lore, ride partner, letter and costume boxes)
//! and the Snow Country Animal BOX set.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

// Lineups from the ECO shop news of 2022 and 2024 (see the item source notes); the Nekomata Heart Deluxe BOX lineup from the 2014 "Alma-tachi to no Kizuna" net
// store page.

/// Alma's Bond BOX (20050563).
const ALMAS_BOND: &[(u32, &str)] = &[
    (10127900, "Dark Feather Alma"),
    (10128300, "Bawoo Alma"),
    (10128500, "Shabotan Alma"),
    (10130000, "Loki Alma"),
    (10131400, "Balulu Alma"),
    (10131700, "Seahorse Alma"),
    (10132400, "Pefang Alma"),
    (10132900, "Salamander Alma"),
    (10133500, "Minidoo Alma"),
    (10135900, "White Lesser Demon Alma"),
    (10136200, "Auto Medic Alma"),
    (10136500, "Death Alma"),
];
/// Ride Partner BOX (20050564).
const RIDE_PARTNER: &[(u32, &str)] = &[
    (10130100, "Miyabina Oxcart"),
    (10131500, "Balulu Mother"),
    (10133000, "Western White Tiger"),
    (10133600, "Juglerdoo"),
    (10136000, "Gothic Style Carriage"),
    (10136600, "Black Magic Broom"),
];
/// Alma's Introduction Letter BOX (20050565).
const ALMA_LETTER: &[(u32, &str)] = &[
    (10075266, "Black Wing Introduction Letter"),
    (10075268, "Royal Dog Introduction Letter"),
    (10075270, "Sprout Introduction Letter"),
    (10075272, "Ayakashi Introduction Letter"),
    (10075274, "Naughty Daughter Introduction Letter"),
    (10075276, "Sea Breeze Introduction Letter"),
    (10075278, "Antarctica Introduction Letter"),
    (10075280, "Arabian Nights Introduction Letter"),
    (10075282, "Funny Introduction Letter"),
    (10075285, "Familiar Introduction Letter"),
    (10075287, "Steampunk Introduction Letter"),
    (10075290, "Dark Night Introduction Letter"),
];
/// Nekomata Heart Deluxe BOX (20050566).
const NEKOMATA_HEART_DELUXE: &[(u32, &str)] = &[
    (20050196, "Catty Check Ribbon Heart BOX"),
    (20050234, "Catty Fur Coat Heart BOX"),
    (20050260, "Catty Kinder Heart Box"),
    (20050287, "Catty Miyabi Heart Box"),
    (20050313, "Catty Mischievous Heart Box"),
    (20050339, "Catty Exotic Heart Box"),
    (20050366, "Catty Icicle Heart Box"),
    (20050392, "Catty Arabian Heart Box"),
    (20050418, "Catty Wonder Heart Box"),
    (20050444, "Catty Pretty Frill Heart Box"),
    (20050470, "Catty Steampunk Heart Box"),
    (20050496, "Catty Witch Heart Box"),
];
/// Bawoo BOX (20050568).
const BAWOO: &[(u32, &str)] = &[
    (50011270, "Patterned High Socks (Black)"),
    (60140000, "Fur Jacket (White)"),
    (60140100, "Fur Cape (Blue)"),
    (50224000, "Fur Trousers (Denim)"),
    (50224100, "Fur Boots (Brown)"),
    (50224200, "Knitted Culotte (Black)"),
];
/// Shabotan Alma BOX (20050569).
const SHABOTAN: &[(u32, &str)] = &[
    (60140300, "Nursery Onepiece (Pink)"),
    (50011273, "Kinder Socks (Pink)"),
    (60140400, "Kinder Mock (Light Blue)"),
    (50224400, "Kinder Bottom (Navy Blue)"),
    (50224500, "Kinder Shoes (Brown)"),
    (50119500, "Kinder Hat (Yellow)"),
];
/// Loki Alma BOX (20050570).
const LOKI: &[(u32, &str)] = &[
    (60140700, "Miyabina Twelve Onepiece (F)(Red)"),
    (50224900, "Miyabina Hunting Bottom (White)"),
    (60140800, "Miyabina Hunting Clothes (Blue)"),
    (50225000, "Miyabina Pokkuri (Black)"),
    (60084950, "Japanese Umbrella (Red Cherry)"),
];
/// Balulu Alma BOX (20050571).
const BALULU: &[(u32, &str)] = &[
    (60141300, "Zip Up Hoodie (Navy Blue)"),
    (50225400, "Layered Skirt(Red)"),
    (50080600, "School Bag"),
    (60141400, "Teen Blouse (Beige)"),
    (50225500, "Teen Short Pants (Blue)"),
    (50225600, "Teen Boots (Brown)"),
];
/// Seahorse Alma BOX (20050572).
const SEAHORSE: &[(u32, &str)] = &[
    (60141800, "Exotic Robe Rose (F)(Red)"),
    (60142000, "Romance Toga(Red)"),
    (60027100, "Innocent Foil (Gold)"),
    (60033200, "Innocent Shield (Gold)"),
    (50225800, "Thick Bottom Boots (Tea)"),
    (50120100, "Laurel Tiara (Green with Veil)"),
];
/// Pefang Alma BOX (20050573).
const PEFANG: &[(u32, &str)] = &[
    (60142200, "Penguin Dress (F)(Black)"),
    (50011277, "Antartica Socks (Brown)"),
    (60142300, "Antartica Coat (Black Purple)"),
    (50226200, "Antartica Drawers (Black Purple)"),
    (50226300, "Icicle Shoes (Black)"),
];
/// Salamander Alma BOX (20050574).
const SALAMANDER: &[(u32, &str)] = &[
    (60142800, "Arabian Top (Purple)"),
    (50226800, "Arabian Skirt (Purple)"),
    (60142900, "Caravan Top (Purple)"),
    (50226900, "Caravan Bottom (Purple)"),
    (50120700, "Arabian Earrings (Red Stone)"),
    (50227000, "Ethnic Sandals (Gold)"),
];
/// Minidoo Alma BOX (20050575).
const MINIDOO: &[(u32, &str)] = &[
    (50011562, "Wonder Tights (White)"),
    (60143200, "Wonder Apron Onepiece (Pink)"),
    (60143300, "Wonder Best Suit (Brown)"),
    (50227300, "Wonder Pants (Brown)"),
    (50080800, "Big Pocket Watch (Gold)"),
    (50227400, "Wonder Boots (Brown)"),
];
/// White Lesser Alma BOX (20050576).
const WHITE_LESSER: &[(u32, &str)] = &[
    (60144500, "Lolita Dress (F)(White)"),
    (50011564, "White Bandage (White)"),
    (60144600, "Pretty Frill Vest(Red)"),
    (50228100, "Pretty Frill Pants (Black)"),
    (60095500, "Pretty Frill Parasol (Black)"),
    (50228200, "Pretty Frill Shoes (White)"),
];
/// Auto Medic Alma BOX (20050577).
const AUTO_MEDIC: &[(u32, &str)] = &[
    (60144900, "Engineer Coat (Brown)"),
    (60145000, "Steampunk Dress (Brown)"),
    (50228500, "Engineer Long Boots (Brown)"),
    (50122200, "Steampunk Hat (Brown)"),
    (50122300, "Engineer Monocle (Brown)"),
];
/// Death Alma BOX (20050578).
const DEATH: &[(u32, &str)] = &[
    (50095100, "Witch Brooch"),
    (60145900, "Witch Robe (Black)"),
    (60146000, "Dark Night Coat (Black)"),
    (50229500, "Dark Night Shorts (Black)"),
    (50122800, "Witch Hood (Black)"),
    (50229600, "Witch Shoes (Black)"),
];
/// Alma's Bond BOX 2 (20050582).
const ALMAS_BOND_2: &[(u32, &str)] = &[
    (10137500, "Angel Feather Alma"),
    (10137900, "Momo Alma"),
    (10138300, "Necro Armor Alma"),
    (10139900, "Umbrella Alma"),
    (10140500, "Chockko Alma"),
    (10141000, "Tarantula Alma"),
    (10141400, "Bear Alma"),
    (10142100, "Flyfish Alma"),
    (10147000, "Tentacle Alma"),
    (10148300, "Mummy Alma"),
    (10148900, "Draki Alma"),
    (10152200, "Buch Alma"),
];
/// Ride Partner BOX 2 (20050583).
const RIDE_PARTNER_2: &[(u32, &str)] = &[
    (10138000, "Makiba Pony"),
    (10138400, "Chariot of Attack"),
    (10140000, "Classic Car"),
    (10140600, "Piyo Army Ride"),
    (10141100, "Punky Rock Stage"),
    (10141500, "Merry-Go-Round"),
    (10147100, "Everyone's Pot"),
    (10148500, "Rose Stick"),
    (10149000, "Big Bat"),
    (10152300, "Fantasia Vibrio"),
];
/// Alma's Introduction Letter BOX 2 (20050584).
const ALMA_LETTER_2: &[(u32, &str)] = &[
    (10075293, "Angel Feather Introduction Letter"),
    (10075299, "Momo Introduction Letter"),
    (10074802, "Necro Armor Introduction Letter"),
    (10074804, "Umbrella Introduction Letter"),
    (10074806, "Chocko Introduction Letter"),
    (10074811, "Tarantula Introduction Letter"),
    (10074813, "Bear Introduction Letter"),
    (10074815, "Flyfish Introduction Letter"),
    (10074817, "Tentacle Introduction Letter"),
    (10074819, "Mummy Introduction Letter"),
    (10074821, "Draki Introduction Letter"),
    (10074825, "Buch Introduction Letter"),
];
/// Angel Feather BOX (20050585).
const ANGEL_FEATHER: &[(u32, &str)] = &[
    (60149100, "Guardian Angel One Piece (White)"),
    (50011570, "Guardian Angel Socks (White)"),
    (60149200, "Arcangel Dress (White Top)"),
    (50232900, "Arcangel Dress (White Bottom)"),
    (50233000, "Guardian Angel Shoes (Black)"),
    (50126200, "Guardian Angel Circle (Blue Ribbon)"),
];
/// Momo BOX (20050586).
const MOMO: &[(u32, &str)] = &[
    (50011572, "Leather Leg Cover (Brown)"),
    (50096200, "Country Neck Warmer (Brown)"),
    (60150600, "Cowgirl Dress(Red)"),
    (60150700, "Cowboy Vest (Brown)"),
    (50127000, "Country Cap (Brown)"),
    (50233700, "Cowboy Bottom (Brown)"),
    (50233600, "Country Boots (Brown)"),
];
/// Necro Armor BOX (20050587).
const NECRO_ARMOR: &[(u32, &str)] = &[
    (50096500, "War of Goddess Necklace (Black Iron)"),
    (60151000, "Princess Armor Dress (Black Iron)"),
    (60151100, "Steel Soldier Top (Purple)"),
    (50234000, "Steel Soldier Pants (Purple)"),
    (50127300, "Princess Armor Head (Black Iron)"),
    (50234100, "Princess Armor Boots (Black Iron)"),
];
/// Umbrella BOX (20050588).
const UMBRELLA: &[(u32, &str)] = &[
    (60151400, "Francaise dress (F) (Brown)"),
    (60151500, "Classic Dress (White)"),
    (50234400, "Rococo Boots (Black)"),
    (61070300, "Umbrella Umbrella (Red)"),
    (50127800, "Classic Earrings"),
];
/// Cocokko BOX (20050589).
const COCOKKO: &[(u32, &str)] = &[
    (60151800, "Piyo One Piece (Pink)"),
    (50011578, "Piyo Socks (Ankle)"),
    (60151900, "Piyo Parker (Yellow)"),
    (50234700, "Piyo Pants (Yellow)"),
    (50234800, "Piyo Shoes (Brown)"),
    (50127900, "Piyo Headband (Yellow)"),
];
/// Tarantula BOX (20050590).
const TARANTULA: &[(u32, &str)] = &[
    (60152400, "Spider Punk Dress (Purple)"),
    (50235200, "Asymmetry Trigger Socks (Purple)"),
    (60152500, "Spider Punk Shirt (White)"),
    (50235300, "Spider Punk Bottom (Black)"),
    (50235400, "Punky Boots (Black)"),
    (50128700, "Punkish Hair Accessory (Orange)"),
    (60033800, "Studs Bracelet (Black)"),
];
/// Bear BOX (20050591).
const BEAR: &[(u32, &str)] = &[
    (60152800, "Summer Dress (Milky Berry)"),
    (50011584, "Summer Socks (White)"),
    (50129500, "Kumami Headband (with Ribbon)"),
    (60152900, "Casual Long Shirt (Navy)"),
    (50236500, "Summer Boots (Brown)"),
    (50129800, "Pacifier Lollipop (Rainbow)"),
];
/// Flyfish BOX (20050592).
const FLYFISH: &[(u32, &str)] = &[
    (50130400, "Fish Feather (White)"),
    (60153200, "Frill Sailor (Summer Blue)"),
    (60153300, "Memorable School Clothes (Summer Blue)"),
    (50236800, "Memorable School Pants (Black)"),
    (50236900, "Memorable School Loafers Set (Black)"),
    (50082800, "Flyfish Bag (Right - Brown)"),
    (50130500, "Flyfish Hat (White)"),
];
/// Tentacle BOX (20050593).
const TENTACLE: &[(u32, &str)] = &[
    (60153600, "Landlady's Dress (Red Cloak)"),
    (60153800, "Autum Polo Shirt (White)"),
    (61071400, "Frying Pan (Fried Egg)"),
    (61071500, "Hot Pot (Cream Stew)"),
    (50237100, "Landlady's Boots (Red with Socks)"),
    (50082900, "Large Plate (Western)"),
    (50131800, "Landlady's Hairdress(Red)"),
];
/// Mummy BOX (20050594).
const MUMMY: &[(u32, &str)] = &[
    (60154100, "Rose Witch Dress(Red)"),
    (60154200, "Doctor's Lab Coat (White)"),
    (50237400, "Bandage / Rose Boot Set(Red)"),
    (61071700, "Doctor's Syringe(Red)"),
    (50132100, "Halloween Paint (Cross Wound, Left)"),
    (50132400, "Witch Rose Hat(Red)"),
    (50132200, "Eyepatch Style Bandage (White)"),
];
/// Draki BOX (20050595).
const DRAKI: &[(u32, &str)] = &[
    (61082000, "Bat Dance"),
    (50237600, "Hikara Tabi (Black)"),
    (60154500, "Modern Kimono (Purple)"),
    (50237700, "Modern Skirt (Purple)"),
    (60154600, "High School Uniform (Green Top)"),
    (50237800, "High School Uniform (Green Bottom)"),
    (31169900, "Modern Painting"),
    (50238000, "High Color Braided Shoess (Brown)"),
];
/// Buch BOX (20050596).
const BUCH: &[(u32, &str)] = &[
    (60154900, "Librarian's One Piece"),
    (50011595, "Librarian's Socks"),
    (60155100, "Librarian's Formal Top (Blue)"),
    (50239000, "Librarian's Formal Pants (Blue)"),
    (50133300, "Vibrio Ribbon"),
    (31104600, "Forbidden Spellbook"),
    (50239100, "Librarian's Pumps"),
];
/// Memory of Bookshelf BOX (20050600).
const BOOKSHELF: &[(u32, &str)] = &[
    (10137300, "Alucard Lore"),
    (10137800, "Kiyohime Lore"),
    (10138200, "Le Fay Lore"),
    (10139700, "Bastet Lore"),
    (10140300, "Captain Kid Lore"),
    (10140800, "Tamamo Lore"),
    (10141200, "Lorelei Lore"),
    (10142000, "Paracelsus Lore"),
    (10146900, "Werewolf Lore"),
    (10148200, "Mephistopheles Lore"),
    (10148700, "Lucifer Lore"),
    (10152100, "Stella Lore"),
];
/// Riding Partner BOX 3 (20050601).
const RIDE_PARTNER_3: &[(u32, &str)] = &[
    (10137400, "Bat Swing (Alucard)"),
    (10139800, "Puppet Sphinx"),
    (10140400, "Pirate Ship"),
    (10140900, "White Face Gold Hair Nine-tailed Fox"),
    (10141300, "Princess Jellyfish"),
    (10148400, "Demon Armor Faust"),
    (10148800, "Dark Theatre"),
];
/// Lore's Introduction Letter BOX (20050602).
const LORE_LETTER: &[(u32, &str)] = &[
    (10075292, "Alucard Introduction Letter"),
    (10075298, "Kiyohime Introduction Letter"),
    (10074801, "Le Fay Introduction Letter"),
    (10074803, "Bastet Introduction Letter"),
    (10074805, "Captain Kid Introduction Letter"),
    (10074810, "Tamamo Introduction Letter"),
    (10074812, "Lorelei Introduction Letter"),
    (10074814, "Paracelsus Introduction Letter"),
    (10074816, "Werewolf Introduction Letter"),
    (10074818, "Mephistopheles Introduction Letter"),
    (10074820, "Lucifer Introduction Letter"),
    (10074824, "Stella Introduction Letter"),
];
/// Vampire Romance BOX (20050603).
const VAMPIRE_ROMANCE: &[(u32, &str)] = &[
    (60148900, "Vampire One Piece (Red Mantle)"),
    (50096000, "Vampire Mantle (Hood)"),
    (50232700, "Vampire Boots(F)(Red)"),
    (60149000, "Scarlet Jacket (Blue)"),
    (50232800, "Scarlet Pants (White)"),
    (31167900, "Alucard Potrait"),
    (60027500, "Vlad Tepes Red Sword"),
    (50126100, "Alucard Ribbon (Black)"),
];
/// Serpent Princess BOX (20050604).
const SERPENT_PRINCESS: &[(u32, &str)] = &[
    (60095800, "Falconer Hawk"),
    (60150400, "Princess Warrior Armor (Flower Top)"),
    (50233400, "Princess Warrior Armor (Flower Bottom)"),
    (60063100, "Samurai Sword"),
    (50126900, "Kabukimono Hair Ornament (White)"),
    (60033600, "Kiyohime Armlet"),
];
/// Reincarnation Witch BOX (20050605).
const REINCARNATION_WITCH: &[(u32, &str)] = &[
    (50082500, "Elemental's Hagoromo (Blue)"),
    (60150800, "Elemental's Tunic (Blue)"),
    (60150900, "Morijin's Stall (Green)"),
    (50233800, "Morito's Quilt (Brown)"),
    (60045700, "Fertility Wand (Gold - Hammer)"),
    (50127200, "Elemental's War Makeup (Brave)"),
    (50233900, "Elemental Boots (Grey)"),
];
/// Kitten God BOX (20050606).
const KITTEN_GOD: &[(u32, &str)] = &[
    (60151200, "Cat Habit (Black)"),
    (50011575, "Cat Pattern Socks (Brown)"),
    (60151300, "Bastet Robe (Black)"),
    (50234200, "Bastet Pants (Brown)"),
    (50127600, "Head Sphinx"),
    (50234300, "Cat Monastic Shoes (Brown)"),
    (31168700, "Plush Cat (Black)"),
];
/// Pirate's Treasure BOX (20050607).
const PIRATES_TREASURE: &[(u32, &str)] = &[
    (60151600, "Pirate Dress (Black)"),
    (50096600, "Captain Cloak(Red)"),
    (60151700, "Pirate Top(Red)"),
    (50234500, "Pirate Pants (Brown)"),
    (50234600, "Pirate Boots (Black)"),
    (60045900, "Pirate Flag (Blue)"),
    (60027800, "Pirate Saber (Claw)"),
];
/// Leaning Country BOX (20050608).
const LEANING_COUNTRY: &[(u32, &str)] = &[
    (60152200, "Nine Tails Clothes (Caress)"),
    (61080700, "Ghost Fire"),
    (60152300, "Fox Apron Dress(Red)"),
    (50235100, "Fox Apron Skirt(Red)"),
    (61022500, "Tail of Nine Tails (White)"),
    (60028100, "Inu Spirit Sword (One-hand, Blue)"),
];
/// King's Mermaid BOX (20050609).
const KINGS_MERMAID: &[(u32, &str)] = &[
    (50082700, "Mermaid Wings (Blue)"),
    (61080900, "Mermaid Bubbles"),
    (60152600, "Mermaid Dress (Pink)"),
    (61070600, "Oceanus Water Mirror"),
    (31169000, "Watching Lorelei"),
    (60152700, "Oceanos Clothing (Blue)"),
    (50236300, "Oceanus Bottom (Blue)"),
    (50236400, "Mermaid Shoes (Blue)"),
];
/// Golden Sage BOX (20050610).
const GOLDEN_SAGE: &[(u32, &str)] = &[
    (50096900, "Homonculus (Pink)"),
    (60153000, "Glittering Dress(Red)"),
    (50011587, "Alchemy Stocking (Black)"),
    (60153100, "Researcher Suit (Navy)"),
    (50236700, "Researcher Pants (Navy)"),
    (50236600, "Researcher Boots (Navy)"),
    (50130300, "Doctor's Glasses (Gold)"),
    (61071100, "Doctor Walking Stick (Gold)"),
];
/// Moonlight Wolf BOX (20050611).
const MOONLIGHT_WOLF: &[(u32, &str)] = &[
    (60153500, "Elegant Service Clothes (Grey)"),
    (50237200, "Waitress Socks (White)"),
    (60153700, "Bartender Tops (Grey)"),
    (50237000, "Bartender Pants (Grey)"),
    (60029000, "Silver Wolf Dagger"),
];
/// Contract of Devil BOX (20050612).
const CONTRACT_OF_DEVIL: &[(u32, &str)] = &[
    (60153900, "Detective Dress (Brown)"),
    (50011590, "Detective Tights (Gray)"),
    (61081700, "Devil Summon"),
    (50097000, "Devil Phantom Cloak (Purple)"),
    (60154000, "Devil Phantom Tops (Purple)"),
    (50237300, "Devil Phantom Pants (Purple)"),
    (50132300, "Devil Winged Hat (Brown)"),
];
/// Final Demon King BOX (20050613).
const FINAL_DEMON_KING: &[(u32, &str)] = &[
    (50084000, "False Wing of Keel (White)"),
    (60154300, "Tragedy Opera Dress (Blue)"),
    (60154400, "Comedy Jacket Coat (Black)"),
    (50237500, "Comedy Slacks (Black)"),
    (60029300, "Tragedy Sword"),
    (50237900, "Tragedy Boots Set (Black)"),
    (61071800, "Theatre Opera Glass (Gold)"),
    (50132500, "Tragedy Mask (Both Eyes)"),
];
/// Shooting Star BOX (20050614).
const SHOOTING_STAR: &[(u32, &str)] = &[
    (50085300, "Comet Wings (Pink Gold)"),
    (61082600, "Gospel of Meteors"),
    (60155000, "Astrologer's Holy Cloth(Red)"),
    (50238700, "Astrologer's Anklet(Red)"),
    (50238800, "Lace-Up Leggings (Beige)"),
    (50238900, "Tiered Skirt(Red)"),
];
const BOXES: &[(u32, &[(u32, &str)])] = &[
    (20050563, ALMAS_BOND),
    (20050564, RIDE_PARTNER),
    (20050565, ALMA_LETTER),
    (20050566, NEKOMATA_HEART_DELUXE),
    (20050568, BAWOO),
    (20050569, SHABOTAN),
    (20050570, LOKI),
    (20050571, BALULU),
    (20050572, SEAHORSE),
    (20050573, PEFANG),
    (20050574, SALAMANDER),
    (20050575, MINIDOO),
    (20050576, WHITE_LESSER),
    (20050577, AUTO_MEDIC),
    (20050578, DEATH),
    (20050582, ALMAS_BOND_2),
    (20050583, RIDE_PARTNER_2),
    (20050584, ALMA_LETTER_2),
    (20050585, ANGEL_FEATHER),
    (20050586, MOMO),
    (20050587, NECRO_ARMOR),
    (20050588, UMBRELLA),
    (20050589, COCOKKO),
    (20050590, TARANTULA),
    (20050591, BEAR),
    (20050592, FLYFISH),
    (20050593, TENTACLE),
    (20050594, MUMMY),
    (20050595, DRAKI),
    (20050596, BUCH),
    (20050600, BOOKSHELF),
    (20050601, RIDE_PARTNER_3),
    (20050602, LORE_LETTER),
    (20050603, VAMPIRE_ROMANCE),
    (20050604, SERPENT_PRINCESS),
    (20050605, REINCARNATION_WITCH),
    (20050606, KITTEN_GOD),
    (20050607, PIRATES_TREASURE),
    (20050608, LEANING_COUNTRY),
    (20050609, KINGS_MERMAID),
    (20050610, GOLDEN_SAGE),
    (20050611, MOONLIGHT_WOLF),
    (20050612, CONTRACT_OF_DEVIL),
    (20050613, FINAL_DEMON_KING),
    (20050614, SHOOTING_STAR),
];

/// Boxes that give every listed item at once.
const SETS: &[(u32, &[u32])] = &[
    // Snow Country Animal BOX: Seal, Emil's Hunter Heart, Snow Country Introduction Letter, Poncho Style Fluffy
    // Dress, Penguin on the Head, Fur Carpet (White Bear), Snow Country Coat, Fluffy Boots, Cantera, Snow Country
    // Hood, Flip Tail (White), Owl (ECO shop news, 2020; see the item source notes).
    (
        20050622,
        &[
            10090100, 10090001, 10075235, 60130700, 50115100, 31163500, 60130900, 50217200, 60087000, 50115200,
            61021114, 31134300,
        ],
    ),
];

/// Lottery BOX (90000792), items 20050563-20050654 and 20051480-20051481: a choose-one box gives the picked item,
/// a set box gives all its items. Boxes whose lineup is not known do nothing and are kept.
pub const LOTTERY_BOX: EventDef =
    event_def(90000792, "Script.ItemSpecific.S90000792", EventKind::Item, lottery_box);

fn lottery_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        if let Some(&(box_item, items)) = SETS.iter().find(|s| s.0 == used) {
            let give: Vec<(u32, u16)> = items.iter().map(|&i| (i, 1)).collect();
            // security: box and contents change hands in one step, so a full bag keeps the box
            if ctx.exchange(&[(box_item, 1)], &give)? {
                ctx.play_sound(2040, false, 100, 50)?;
            }
            return Ok(());
        }
        let Some(&(box_item, list)) = BOXES.iter().find(|b| b.0 == used) else {
            return Ok(());
        };
        let names: Vec<&str> = list.iter().map(|i| i.1).chain(["Cancel"]).collect();
        let r = ctx.select("Choose one item.", "", &names).await?;
        let Some(&(item, _)) = usize::from(r).checked_sub(1).and_then(|i| list.get(i)) else {
            return Ok(());
        };
        // security: box and pick change hands in one step after the menu, so a box dropped while the menu is open
        // gives nothing and a full bag keeps the box
        if ctx.exchange(&[(box_item, 1)], &[(item, 1)])? {
            ctx.play_sound(2040, false, 100, 50)?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[LOTTERY_BOX];
