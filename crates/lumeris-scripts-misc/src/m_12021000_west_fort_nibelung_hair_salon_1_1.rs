//! West Fort (map 12021000): the Nibelung hair salon, Orphan Nina, the Rashomon gate guards, the recycle device,
//! the Resistance members and the Resistance apprentice boy's town guide.

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

// ---- West Fort: Nibelung Hair Salon (11001663) ----------------------------------------------------------------------

/// The salon takes 10 of each material per visit.
const SALON_MATERIAL_A: u32 = 10032810;
const SALON_MATERIAL_B: u32 = 10037600;

/// One hairstyle of a letter: the menu text, the hair style and wig it sets, and whether the change effect and
/// sound play.
struct Style {
    name: &'static str,
    hair: u16,
    wig: u16,
    effect: bool,
}

/// A hairstyle letter: its menu text (also the title of its style menu) and the styles it offers.
struct Letter {
    name: &'static str,
    styles: &'static [Style],
}

/// Nibelung Hair Salon (11001663), West Fort (map 12021000): changes the hairstyle for 10 of each salon material.
pub const NIBELUNG_HAIR_SALON: EventDef = event_def(
    11001663,
    "Script.M12021000.S11001663",
    EventKind::Npc,
    nibelung_hair_salon,
);

fn nibelung_hair_salon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let female = ctx.pc_mut(|pc| pc.gender != PcGender::Male)?;
        if !has_salon_materials(ctx)? {
            return ctx.say(131, "10 of this and 10 of that...");
        }
        change_hairstyle(ctx, if female { FEMALE_LETTERS } else { MALE_LETTERS }).await?;
        // security: the materials are counted again after the menus; a short count takes nothing
        if has_salon_materials(ctx)? {
            ctx.take_item(SALON_MATERIAL_A, 10)?;
            ctx.take_item(SALON_MATERIAL_B, 10)?;
        }
        Ok(())
    })
}

/// True when the PC holds at least 10 of each salon material.
fn has_salon_materials(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    Ok(ctx.count_item(SALON_MATERIAL_A)? > 9 && ctx.count_item(SALON_MATERIAL_B)? > 9)
}

/// The salon menus: "Back" in a letter returns to the letter list, the last letter entry ("Forget it") or picking
/// a style ends the menus, and "Forget it" in the first menu ends them too.
async fn change_hairstyle(ctx: &mut ScriptCtx, letters: &'static [Letter]) -> ScriptResult {
    let mut names: Vec<&str> = letters.iter().map(|l| l.name).collect();
    names.push("Forget it");
    loop {
        match ctx
            .select(
                "What would you like to do?",
                "",
                &["Change Hairstyle", "Forget it"],
            )
            .await?
        {
            1 => loop {
                let sel = usize::from(
                    ctx.select("Which hairstyle would you like?", "", &names)
                        .await?,
                );
                if sel == names.len() {
                    return Ok(());
                }
                let Some(letter) = sel.checked_sub(1).and_then(|i| letters.get(i)) else {
                    continue;
                };
                let mut opts: Vec<&str> = letter.styles.iter().map(|s| s.name).collect();
                opts.push("Back");
                let pick = usize::from(ctx.select(letter.name, "", &opts).await?);
                let Some(style) = pick.checked_sub(1).and_then(|i| letter.styles.get(i)) else {
                    continue;
                };
                // security: the style changes only while the materials are still held
                if !has_salon_materials(ctx)? {
                    return Ok(());
                }
                ctx.set_hair_style(style.hair)?;
                ctx.set_wig(style.wig)?;
                if style.effect {
                    ctx.show_effect(4112)?;
                    ctx.play_sound(2213, false, 100, 50)?;
                }
                return Ok(());
            },
            2 => return Ok(()),
            _ => {}
        }
    }
}

/// The letters offered to female characters.
const FEMALE_LETTERS: &[Letter] = &[
    Letter {
        name: "Special Letter",
        styles: &[
            Style {
                name: "Twin Tails",
                hair: 5,
                wig: 8,
                effect: true,
            },
            Style {
                name: "Special Pony",
                hair: 5,
                wig: 19,
                effect: false,
            },
        ],
    },
    Letter {
        name: "Pretty Letter",
        styles: &[
            Style {
                name: "Short Twin Tails",
                hair: 7,
                wig: 35,
                effect: true,
            },
            Style {
                name: "Outward Flip Bob",
                hair: 18,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Rutile's Hair Catalog",
        styles: &[Style {
            name: "Rutile's Hairstyle",
            hair: 19,
            wig: 36,
            effect: true,
        }],
    },
    Letter {
        name: "Cute Letter",
        styles: &[
            Style {
                name: "Sporty Pony",
                hair: 20,
                wig: 37,
                effect: true,
            },
            Style {
                name: "Short & Extension",
                hair: 0,
                wig: 38,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Gorgeous Letter",
        styles: &[
            Style {
                name: "Vertical Roll",
                hair: 21,
                wig: 39,
                effect: true,
            },
            Style {
                name: "Classic Braid",
                hair: 22,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Tomboy Letter",
        styles: &[Style {
            name: "Energetic Little Sister Hairstyle",
            hair: 23,
            wig: 40,
            effect: true,
        }],
    },
    Letter {
        name: "Dressed-up Letter",
        styles: &[Style {
            name: "Long Twin",
            hair: 24,
            wig: 41,
            effect: true,
        }],
    },
    Letter {
        name: "Princess Letter",
        styles: &[Style {
            name: "Princess Hairstyle",
            hair: 25,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Lovely Letter",
        styles: &[Style {
            name: "A Hairstyle that Suggests a New Encounter",
            hair: 26,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Classic Letter",
        styles: &[Style {
            name: "One-side Roll Hair",
            hair: 29,
            wig: 43,
            effect: true,
        }],
    },
    Letter {
        name: "Princess's Letter",
        styles: &[
            Style {
                name: "Princess Hairstyle",
                hair: 27,
                wig: 45,
                effect: true,
            },
            Style {
                name: "Prince Hairstyle",
                hair: 28,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Gemini's Letter",
        styles: &[Style {
            name: "Long Hair with Part Tied at Back",
            hair: 31,
            wig: 44,
            effect: true,
        }],
    },
    Letter {
        name: "Machine Age Hair Catalog",
        styles: &[Style {
            name: "For Girls",
            hair: 17,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Latin Letter",
        styles: &[
            Style {
                name: "Passionate Updo",
                hair: 32,
                wig: 46,
                effect: true,
            },
            Style {
                name: "Passionate Short",
                hair: 34,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Witch's Letter",
        styles: &[
            Style {
                name: "Ennui",
                hair: 35,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Hairpin",
                hair: 36,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Wild Letter",
        styles: &[
            Style {
                name: "Wild Short",
                hair: 37,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Wild Medium",
                hair: 38,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Samurai Letter",
        styles: &[Style {
            name: "For Girls",
            hair: 39,
            wig: 49,
            effect: true,
        }],
    },
    Letter {
        name: "Valentine Letter",
        styles: &[Style {
            name: "Cute Two-side Up",
            hair: 40,
            wig: 50,
            effect: true,
        }],
    },
    Letter {
        name: "Sweet Letter",
        styles: &[
            Style {
                name: "Cream Puff Bob",
                hair: 42,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Roll Twin Tails",
                hair: 43,
                wig: 51,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Letter to Debut",
        styles: &[Style {
            name: "Honor Student-like Long Hair",
            hair: 41,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Fairytale Letter",
        styles: &[
            Style {
                name: "Curly Short",
                hair: 45,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Loose Braid",
                hair: 44,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Manager's Letter",
        styles: &[
            Style {
                name: "Cheeky Pony",
                hair: 49,
                wig: 54,
                effect: true,
            },
            Style {
                name: "Caring Short",
                hair: 48,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Diva's Letter",
        styles: &[Style {
            name: "Diva-like Fluffy Long Hair",
            hair: 47,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Midsummer Letter",
        styles: &[Style {
            name: "Long Hair with Mini Twins",
            hair: 56,
            wig: 56,
            effect: true,
        }],
    },
    Letter {
        name: "Class President's Letter",
        styles: &[
            Style {
                name: "Cool Very Short",
                hair: 58,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Cool Bob",
                hair: 57,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Halloween Letter",
        styles: &[
            Style {
                name: "Twin Tails with Ribbon",
                hair: 61,
                wig: 58,
                effect: true,
            },
            Style {
                name: "No Ribbon",
                hair: 61,
                wig: 59,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Midwinter Letter",
        styles: &[Style {
            name: "Coveted Straight Long Hair",
            hair: 62,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "High-collar Letter",
        styles: &[
            Style {
                name: "Boyish Smooth Short",
                hair: 71,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Neat Straight Long (with Wig)",
                hair: 72,
                wig: 63,
                effect: true,
            },
            Style {
                name: "Neat Straight Long (without Wig)",
                hair: 72,
                wig: 255,
                effect: true,
            },
        ],
    },
];

/// The letters offered to male characters.
const MALE_LETTERS: &[Letter] = &[
    Letter {
        name: "Big Brother Letter",
        styles: &[
            Style {
                name: "Mohawk",
                hair: 11,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Pompadour",
                hair: 12,
                wig: 255,
                effect: false,
            },
        ],
    },
    Letter {
        name: "Cute Letter",
        styles: &[
            Style {
                name: "Sporty Pony",
                hair: 20,
                wig: 37,
                effect: true,
            },
            Style {
                name: "Short & Extension",
                hair: 1,
                wig: 38,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Gorgeous Letter",
        styles: &[
            Style {
                name: "Vertical Roll",
                hair: 21,
                wig: 39,
                effect: true,
            },
            Style {
                name: "Classic Braid",
                hair: 22,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Tomboy Letter",
        styles: &[Style {
            name: "Energetic Little Brother Hairstyle",
            hair: 14,
            wig: 40,
            effect: true,
        }],
    },
    Letter {
        name: "Dressed-up Letter",
        styles: &[Style {
            name: "Smooth Bob",
            hair: 15,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Princess Letter",
        styles: &[Style {
            name: "Young Lord's Hairstyle",
            hair: 16,
            wig: 42,
            effect: true,
        }],
    },
    Letter {
        name: "Lovely Letter",
        styles: &[Style {
            name: "A Hairstyle that Suggests a New Encounter",
            hair: 17,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Classic Letter",
        styles: &[Style {
            name: "Refreshing Formal Hairstyle",
            hair: 18,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Princess's Letter",
        styles: &[
            Style {
                name: "Princess Hairstyle",
                hair: 27,
                wig: 45,
                effect: true,
            },
            Style {
                name: "Prince Hairstyle",
                hair: 28,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Gemini's Letter",
        styles: &[Style {
            name: "Mesh-streaked Short Hair",
            hair: 23,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Machine Age Hair Catalog",
        styles: &[Style {
            name: "For Boys",
            hair: 19,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Latin Letter",
        styles: &[
            Style {
                name: "Passionate Updo",
                hair: 32,
                wig: 46,
                effect: true,
            },
            Style {
                name: "Passionate Short",
                hair: 34,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Witch's Letter",
        styles: &[
            Style {
                name: "Ennui",
                hair: 35,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Hairpin",
                hair: 36,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Wild Letter",
        styles: &[
            Style {
                name: "Wild Short",
                hair: 37,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Wild Medium",
                hair: 38,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Samurai Letter",
        styles: &[Style {
            name: "Wild Wanderer-like Hairstyle",
            hair: 39,
            wig: 48,
            effect: true,
        }],
    },
    Letter {
        name: "Valentine Letter",
        styles: &[Style {
            name: "Short with Distinctive Pointy Bangs",
            hair: 40,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Sweet Letter",
        styles: &[
            Style {
                name: "Cream Puff Bob",
                hair: 42,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Roll Twin Tails",
                hair: 43,
                wig: 51,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Letter to Debut",
        styles: &[Style {
            name: "Longer Conservative Hair",
            hair: 41,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Fairytale Letter",
        styles: &[
            Style {
                name: "Curly Short",
                hair: 45,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Loose Braid",
                hair: 44,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Manager's Letter",
        styles: &[
            Style {
                name: "Cheeky Pony",
                hair: 49,
                wig: 54,
                effect: true,
            },
            Style {
                name: "Caring Short",
                hair: 48,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Diva's Letter",
        styles: &[Style {
            name: "Classic-style Tied Hair",
            hair: 47,
            wig: 53,
            effect: true,
        }],
    },
    Letter {
        name: "Midsummer Letter",
        styles: &[Style {
            name: "Spiky Hair with Long Bangs",
            hair: 56,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Class President's Letter",
        styles: &[
            Style {
                name: "Cool Very Short",
                hair: 58,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Cool Bob",
                hair: 57,
                wig: 255,
                effect: true,
            },
        ],
    },
    Letter {
        name: "Halloween Letter",
        styles: &[Style {
            name: "Refreshing Cool-guy-like Long Hair",
            hair: 61,
            wig: 255,
            effect: true,
        }],
    },
    Letter {
        name: "Midwinter Letter",
        styles: &[Style {
            name: "Single-tied Medium Hair",
            hair: 63,
            wig: 60,
            effect: true,
        }],
    },
    Letter {
        name: "High-collar Letter",
        styles: &[
            Style {
                name: "Boyish Smooth Short",
                hair: 71,
                wig: 255,
                effect: true,
            },
            Style {
                name: "Neat Straight Long (with Wig)",
                hair: 72,
                wig: 63,
                effect: true,
            },
            Style {
                name: "Neat Straight Long (without Wig)",
                hair: 72,
                wig: 255,
                effect: true,
            },
        ],
    },
];

// ---- West Fort: Orphan Nina (11001604) ------------------------------------------------------------------------------

/// Orphan Nina (11001604), West Fort (map 12021000): stays silent.
pub const ORPHAN_NINA: EventDef = event_def(
    11001604,
    "Script.M12021000.S11001604",
    EventKind::Npc,
    orphan_nina,
);

fn orphan_nina(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(135, "......$R;", "Orphan Nina") })
}

// ---- West Fort: Rashomon Gate Guards (11001617, 11001618) -----------------------------------------------------------

const GATE_GUARD: &str = "Rashomon Gate Guard";

/// Rashomon Gate Guard (11001617), West Fort (map 12021000): heard something break down a door.
pub const RASHOMON_GATE_GUARD_1: EventDef = event_def(
    11001617,
    "Script.M12021000.S11001617",
    EventKind::Npc,
    rashomon_gate_guard_1,
);

fn rashomon_gate_guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "From inside the gate, there was a sound$R;like something was breaking down a door!$R;",
            GATE_GUARD,
        )
    })
}

/// Rashomon Gate Guard (11001618), West Fort (map 12021000): worries about the young master.
pub const RASHOMON_GATE_GUARD_2: EventDef = event_def(
    11001618,
    "Script.M12021000.S11001618",
    EventKind::Npc,
    rashomon_gate_guard_2,
);

fn rashomon_gate_guard_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "The young master told us not to move from here,$R;but I'm worried......$R;",
            GATE_GUARD,
        )
    })
}

// ---- West Fort: Recycle Device (11003344) ---------------------------------------------------------------------------

const SECRET_PLACE_MAP: u32 = 31301001;
const ECO_MEDAL: u32 = 10128800;
const POINTS_PER_ECO_MEDAL: i64 = 2000;
const GOLD_PER_ECO_MEDAL: i64 = 250000;
const RECYCLE_POINTS: &str = "PC_Recycle_P";

/// Recycle Device (11003344), West Fort (map 12021000): recycle delivery, ECO Medal exchange for points
/// or gold, the world gauge and the trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef = event_def(
    11003344,
    "Script.M12021000.S11003344",
    EventKind::Npc,
    recycle_device,
);

/// The Recycle Device dialog, shared by every recycle device (`npc_recycle_device`).
pub fn recycle_device(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let percent = ctx.sint("Recycle_Percent")?;
        let (pc_count, map) = ctx.pc_mut(|pc| (pc.c_int[RECYCLE_POINTS], pc.map_id))?;
        let in_secret_place = matches!(map, 31301001..=31301003);
        let travel = if in_secret_place {
            "Leave the Secret Place"
        } else {
            "Go to the Secret Place"
        };
        ctx.say_npc_t(0, 65535, &format!("This is the \"Recycle Device\".$R;It converts unwanted items into \"Energy\"$R;and fills up the World Gauge.$R;$RWhen the gauge becomes full,$R;the \"Tinies\" will deliver rewards$R;to adventurers all around the world.$R;$PCurrent Gauge: {percent}%$R;Your Contribution: {pc_count}$R;"), " ")?;
        let opts = [
            "Recycle Items",
            "Exchange [ECO Medal]",
            "Exchange [Gold]",
            "View Gauge",
            travel,
            "About Recycle Item",
            "None",
        ];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.open_recycle_delivery(),
            2 => exchange_eco_medal(ctx).await,
            3 => exchange_gold(ctx).await,
            4 => ctx.open_recycle(),
            5 if in_secret_place => lumeris_scripts::bases::recycle_return(ctx),
            5 => {
                ctx.pc_mut(|pc| {
                    pc.c_int["Recycle_RetMap"] = pc.map_id as i32;
                    pc.c_int["Recycle_RetX"] = i32::from(pc.x);
                    pc.c_int["Recycle_RetY"] = i32::from(pc.y);
                })?;
                ctx.warp(SECRET_PLACE_MAP, 33, 60)
            }
            6 => ctx.say_npc_t(0, 65535, "[About the Recycle System]$R;$RBring unwanted items here to convert$R;them into Recycle Points and fill the$R;World Gauge.$R;$RPoints can be exchanged for ECO Medals,$R;and ECO Medals can also be bought with Gold.$R;When the World Gauge is full,$R;everyone receives a world-wide bonus.$R;", " "),
            _ => Ok(()),
        }
    })
}

/// Reads the medal count from the bank number box (input type 2). `None` ends the talk: an empty reply silently,
/// anything else after the invalid amount message.
async fn medal_count(ctx: &mut ScriptCtx) -> Result<Option<u16>, ScriptError> {
    let input = ctx.input_box("How many ECO Medals?", 2).await?;
    if input.is_empty() {
        return Ok(None);
    }
    // security: the count must fit one give, so the price always matches the medals handed out
    match input
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|&m| m != 0)
        .and_then(|m| u16::try_from(m).ok())
    {
        Some(m) => Ok(Some(m)),
        None => {
            ctx.say_npc_t(0, 65535, "Invalid amount.$R;", " ")?;
            Ok(None)
        }
    }
}

/// Buys ECO Medals with recycle points.
async fn exchange_eco_medal(ctx: &mut ScriptCtx) -> ScriptResult {
    let points = ctx.pc_mut(|pc| pc.c_int[RECYCLE_POINTS])?;
    ctx.say_npc_t(0, 65535, &format!("Exchange Recycle Points for ECO Medals.$R;$R{POINTS_PER_ECO_MEDAL} Points = 1 ECO Medal$R;Your Points: {points}$R;"), " ")?;
    let Some(medals) = medal_count(ctx).await? else {
        return Ok(());
    };
    let cost = i64::from(medals) * POINTS_PER_ECO_MEDAL;
    // security: the points are read and taken in one step after the input box, so they cannot be spent twice
    let paid = ctx.pc_mut(|pc| {
        let have = pc.c_int[RECYCLE_POINTS];
        if i64::from(have) < cost {
            return Err(have);
        }
        pc.c_int[RECYCLE_POINTS] = have - cost as i32;
        Ok(pc.c_int[RECYCLE_POINTS])
    })?;
    match paid {
        Err(have) => ctx.say_npc_t(
            0,
            65535,
            &format!("Not enough Recycle Points.$R;$RNeed: {cost}$R;Have: {have}$R;"),
            " ",
        ),
        Ok(left) => {
            // gift: paid with the recycle points taken in the step above
            ctx.give_item(ECO_MEDAL, medals, 0, 0)?;
            ctx.say_npc_t(0, 65535, &format!("Exchanged {cost} Points$R;for {medals} ECO Medal(s).$R;$RRemaining Points: {left}$R;"), " ")
        }
    }
}

/// Buys ECO Medals with gold.
async fn exchange_gold(ctx: &mut ScriptCtx) -> ScriptResult {
    let gold = ctx.pc_mut(|pc| pc.gold())?;
    ctx.say_npc_t(0, 65535, &format!("Buy ECO Medals with Gold.$R;$R{GOLD_PER_ECO_MEDAL} Gold = 1 ECO Medal$R;Your Gold: {gold}$R;"), " ")?;
    let Some(medals) = medal_count(ctx).await? else {
        return Ok(());
    };
    let cost = i64::from(medals) * GOLD_PER_ECO_MEDAL;
    // security: the gold is read and taken in one step after the input box, so it cannot be spent twice
    let paid = ctx.pc_mut(|pc| {
        let have = pc.gold();
        if have < cost {
            return Err(have);
        }
        pc.set_gold(have - cost);
        Ok(pc.gold())
    })?;
    match paid {
        Err(have) => ctx.say_npc_t(
            0,
            65535,
            &format!("Not enough Gold.$R;$RNeed: {cost}$R;Have: {have}$R;"),
            " ",
        ),
        Ok(left) => {
            // gift: paid with the gold taken in the step above
            ctx.give_item(ECO_MEDAL, medals, 0, 0)?;
            ctx.say_npc_t(
                0,
                65535,
                &format!(
                    "Spent {cost} Gold$R;for {medals} ECO Medal(s).$R;$RRemaining Gold: {left}$R;"
                ),
                " ",
            )
        }
    }
}

// ---- West Fort: Resistance (11001627, 11001673, 11001674) -----------------------------------------------------------

const RESISTANCE: &str = "Resistance";

/// Resistance (11001627), West Fort (map 12021000): sparring with Ada.
pub const RESISTANCE_SPARRING: EventDef = event_def(
    11001627,
    "Script.M12021000.S11001627",
    EventKind::Npc,
    resistance_sparring,
);

fn resistance_sparring(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(347, "Hyaaa!!$R;", RESISTANCE)?;
        ctx.say_npc_t(11001628, 408, "Too soft!$R;", "Ada")
    })
}

/// Resistance (11001673), West Fort (map 12021000): talks with 11001674 about the fairy of Battleship Island.
pub const RESISTANCE_FAIRY_CURIOUS: EventDef = event_def(
    11001673,
    "Script.M12021000.S11001673",
    EventKind::Npc,
    resistance_fairy_curious,
);

fn resistance_fairy_curious(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            132,
            "Do you know the story about a fairy$R;that appears on Battleship Island at night?$R;",
            RESISTANCE,
        )?;
        ctx.say_npc_t(
            11001674,
            65535,
            "I saw it myself......$R;$RThe moment that fairy$R;snatched a person away......$R;",
            RESISTANCE,
        )?;
        ctx.say_t(131, "Hohoo......$R;", RESISTANCE)?;
        ctx.say_npc_t(
            11001674,
            65535,
            "I, I'm not lying!$R;Believe me!$R;",
            RESISTANCE,
        )?;
        ctx.say_t(131, "From what I've heard,$R;it speaks to people about$R;the power of darkness, this and that.$R;", RESISTANCE)?;
        ctx.say_npc_t(
            11001674,
            65535,
            "S, stop it!$R;I don't want to hear that kind of story!$R;",
            RESISTANCE,
        )?;
        ctx.say_t(
            131,
            "I see......$R;Personally, I'm quite$R;interested in it though......$R;",
            RESISTANCE,
        )?;
        ctx.say_npc_t(
            11001674,
            131,
            "You......don't be hasty, okay......?$R;",
            RESISTANCE,
        )
    })
}

/// Resistance (11001674), West Fort (map 12021000): saw the fairy of Battleship Island snatch a person.
pub const RESISTANCE_FAIRY_WITNESS: EventDef = event_def(
    11001674,
    "Script.M12021000.S11001674",
    EventKind::Npc,
    resistance_fairy_witness,
);

fn resistance_fairy_witness(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(112, "I saw it myself......$R;", RESISTANCE)?;
        ctx.say_npc_t(11001673, 131, "Saw what?$R;", RESISTANCE)?;
        ctx.say_t(
            65535,
            "The moment the fairy on Battleship Island$R;snatched a person away......$R;",
            RESISTANCE,
        )?;
        ctx.say_npc_t(
            11001673,
            131,
            "Eh?! Please, don't joke$R;around like that.$R;",
            RESISTANCE,
        )?;
        ctx.say_t(65535, "I, I'm not lying!$R;Believe me!$R;", RESISTANCE)?;
        ctx.say_npc_t(11001673, 132, "I, indeed, recently we've received$R;reports of missing persons$R;......could there be some connection?$R;", RESISTANCE)?;
        ctx.say_t(
            65535,
            "I don't know, I don't know, but$R;I can tell that$R;thing is dangerous......$R;",
            RESISTANCE,
        )?;
        ctx.say_npc_t(
            11001673,
            132,
            "Let sleeping dogs lie......I suppose.$R;",
            RESISTANCE,
        )
    })
}

// ---- West Fort: Resistance Apprentice Boy (11001602) ----------------------------------------------------------------

const APPRENTICE_BOY: u32 = 11001602;
const APPRENTICE_BOY_TITLE: &str = "Resistance Apprentice Boy";

/// Resistance Apprentice Boy (11001602), West Fort (map 12021000): points the way to the town's shops and buildings.
pub const RESISTANCE_APPRENTICE_BOY: EventDef = event_def(
    APPRENTICE_BOY,
    "Script.M12021000.S11001602",
    EventKind::Npc,
    resistance_apprentice_boy,
);

fn resistance_apprentice_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome!$R;Westfort!$R;$RIf you'd like, let me,$R;an apprentice of the Resistance,$R;show you around!$R;", APPRENTICE_BOY_TITLE)?;
        let opts = [
            "Resistance Reception",
            "Merchant",
            "Item Refiner",
            "Appraisal Shop",
            "General Store",
            "Weapon Shop",
            "Tailor Shop",
            "Next page",
            "No need for guidance",
        ];
        let (x, y, msg) = match ctx
            .select("Want me to guide you around the city?", "", &opts)
            .await?
        {
            1 => (
                161,
                147,
                "Follow the arrow direction,$R;it will lead you to the \"Resistance Reception\".$R;",
            ),
            2 => (
                155,
                147,
                "Follow the arrow direction,$R;it will lead you to the \"Merchant\".$R;",
            ),
            3 => (
                161,
                107,
                "Follow the arrow direction,$R;it will lead you to the \"Item Refiner\".$R;",
            ),
            4 => (
                155,
                107,
                "Follow the arrow direction,$R;it will lead you to the \"Appraisal Shop\".$R;",
            ),
            5 => (
                82,
                171,
                "Follow the arrow direction,$R;it will lead you to the \"General Store\".$R;",
            ),
            6 => (
                82,
                163,
                "Follow the arrow direction,$R;it will lead you to the \"Weapon Shop\".$R;",
            ),
            7 => (
                82,
                155,
                "Follow the arrow direction,$R;it will lead you to the \"Tailor Shop\".$R;",
            ),
            8 => {
                let more = [
                    "Fortune Teller",
                    "Fairy",
                    "Resistance Headquarters",
                    "No need for guidance",
                ];
                match ctx
                    .select("Want me to guide you around the city?", "", &more)
                    .await?
                {
                    1 => (
                        82,
                        83,
                        "Follow the arrow direction,$R;it will lead you to the \"Fortune Teller\".$R;",
                    ),
                    2 => (
                        59,
                        155,
                        "Follow the arrow direction,$R;it will lead you to the \"Fairy\".$R;",
                    ),
                    3 => (
                        62,
                        131,
                        "Follow the arrow direction,$R;it will lead you to the \"Resistance Headquarters\".$R;",
                    ),
                    _ => return Ok(()),
                }
            }
            9 => {
                return ctx.say_t(131, "If there's anything you don't understand,$R;feel free to come find me, the Resistance$R;apprentice!$R;", APPRENTICE_BOY_TITLE);
            }
            _ => return Ok(()),
        };
        ctx.navigate(x, y)?;
        ctx.say_npc_t(APPRENTICE_BOY, 131, msg, APPRENTICE_BOY_TITLE)
    })
}

pub static EVENTS: &[EventDef] = &[
    NIBELUNG_HAIR_SALON,
    ORPHAN_NINA,
    RASHOMON_GATE_GUARD_1,
    RASHOMON_GATE_GUARD_2,
    RECYCLE_DEVICE,
    RESISTANCE_SPARRING,
    RESISTANCE_FAIRY_CURIOUS,
    RESISTANCE_FAIRY_WITNESS,
    RESISTANCE_APPRENTICE_BOY,
];
