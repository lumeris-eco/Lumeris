//! Snopp Snowfield and Sky Open Cafe: the Water Spirit (Crystal, spiritualist pilgrimage and water infusions), the
//! cafe butterfly, Songstress Nana, the male hairstyle letters and the Minstrel.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Crystal, Job2X_06, RLSXYFlags};

// ---- Snopp Snowfield: Water Spirit (11000112) -------------------------------------------------------------------

const CRYSTAL: u32 = 10014300;
const AQUAMARINE: u32 = 60091051;
const HUNTER_BOW: u32 = 10012200;
const WATER_BOW: u32 = 60091053;
const WATER_STONE: u32 = 10011203;
const WOODEN_ARROW: u32 = 10026400;
const WATER_ARROW: u32 = 10026504;
const LUGGAGE_FULL: &str = "Your luggage is too full$R;";
const MISUNDERSTOOD: &str = "Oh my...I misunderstood you$R;";

/// Water Spirit (11000112), Snopp Snowfield (map 10002000): infuses the Crystal, blesses spiritualist pilgrims, turns
/// a Hunter Battle Bow into its water form for an Aquamarine and Wooden Arrows into Water Arrows for a stone.
pub const WATER_SPIRIT: EventDef = event_def(11000112, "Script.M10002000.S11000112", EventKind::Npc, water_spirit);

fn water_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (crystal, talked, prayed, job_started) = ctx.pc_mut(|pc| {
            let c = |f| pc.c_mask.test_flag(f);
            (
                [
                    c(Crystal::StartedCollecting),
                    c(Crystal::MetWaterSpirit),
                    c(Crystal::MetLightSpirit),
                    c(Crystal::MetDarkSpirit),
                    c(Crystal::MetFireSpirit),
                    c(Crystal::MetEarthSpirit),
                    c(Crystal::MetWindSpirit),
                ],
                pc.c_mask.test_flag(RLSXYFlags::TalkedToWaterSpirit),
                pc.c_mask.test_flag(Job2X_06::PrayedWaterSpirit),
                pc.c_mask.test_flag(Job2X_06::JobChangeStarted),
            )
        })?;
        let [started, met_water, met_light, met_dark, met_fire, met_earth, met_wind] = crystal;

        if started && !met_water && ctx.count_item(CRYSTAL)? >= 1 {
            if !met_light && !met_dark && !met_fire && !met_earth && !met_wind && ctx.count_item(CRYSTAL)? >= 1 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Crystal::MetWaterSpirit, true))?;
                ctx.say(131, "Hello$R;$RMy name is Hilda! I'm the Water Spirit$R;$RWhat is it?$R;$P...$R;$RYou want to infuse power into the 'Crystal'?$R;$RHow did you know that 'Crystal' can$R;be infused with spirit power?$R;Amazing!$R;$PLet's begin then!$R;")?;
                ctx.play_sound(3120, false, 100, 50)?;
                ctx.show_effect(4034)?;
                return ctx.say(131, "Power has been infused into the 'Crystal'$R;...?$R;Cannot add more power$R;");
            }
            return ctx.say(131, "Hello$R;$RMy name is Hilda! I'm the Water Spirit$R;$RWhat is it?$R;$P...$R;$RYou want to infuse power into the 'Crystal'?$R;...?$R;Oh my!$R;Looks like there's already another spirit's power$R;$PI cannot infuse my power$R;here$R;");
        }

        if !talked {
            ctx.say(131, "Hello!$R;$RMy name is Hilda! I'm the Water Spirit$R;$RWhat is it?$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(RLSXYFlags::TalkedToWaterSpirit, true))?;
        } else {
            ctx.say(131, "Hello$R;What can I do for you?$R;")?;
        }

        if prayed {
            return ctx.say(131, "Become the greatest Spiritualist!$R;");
        }

        if job_started {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_06::PrayedWaterSpirit, true))?;
            ctx.say(131, "There are pilgrims again recently?$R;$PShall we begin?$R;$PMay you receive the protection of the Water Spirit...$R;")?;
            return ctx.show_effect(4034);
        }

        if ctx.count_item(AQUAMARINE)? >= 1 && ctx.count_item(HUNTER_BOW)? >= 1 {
            ctx.say(131, "Ah, it's an 'Aquamarine'$R;Exchange the aquamarine$R;to infuse water power into the$R;'Hunter Battle Bow', is that right?$R;")?;
            match ctx.select("What to do?", "", &["Infuse water power", "Forget it"]).await? {
                1 => {
                    if !ctx.check_inventory(WATER_BOW, 1)? {
                        return ctx.say(131, LUGGAGE_FULL);
                    }
                    ctx.play_sound(3068, false, 100, 50)?;
                    ctx.wait(2000)?;
                    // security: the gem and the bow are taken with the reward in one exchange after the menu, so
                    // either dropped meanwhile ends the talk with nothing given
                    if !ctx.exchange(&[(AQUAMARINE, 1), (HUNTER_BOW, 1)], &[(WATER_BOW, 1)])? {
                        return Ok(());
                    }
                    ctx.say(131, "Got the 'Hunter Battle Bow (Water)'$R;")?;
                    ctx.say(131, "'Aquamarine'! Thank you so much!$R;Please come visit again!$R;")?;
                }
                2 => ctx.say(131, MISUNDERSTOOD)?,
                _ => {}
            }
            return Ok(());
        }

        if ctx.count_item(WATER_STONE)? >= 1 && ctx.count_item(WOODEN_ARROW)? >= 1 {
            ctx.say(131, "'Water Summoning Stone'$R;$RTo exchange the summoning stone,$R;infuse water power into the 'Wooden Arrow', is that right?$R;")?;
            match ctx.select("What to do?", "", &["Infuse water power", "Forget it"]).await? {
                1 => {
                    ctx.play_sound(3053, false, 100, 50)?;
                    ctx.wait(3000)?;
                    // the first stack of Wooden Arrows converts, at most 200 at a time
                    let arrows = ctx.count_item(WOODEN_ARROW)?;
                    if arrows > 199 {
                        if !ctx.check_inventory(WATER_ARROW, 200)? {
                            return ctx.say(131, LUGGAGE_FULL);
                        }
                        // security: the stone and the arrows are taken with the reward in one exchange after the
                        // menu
                        if !ctx.exchange(&[(WATER_STONE, 1), (WOODEN_ARROW, 200)], &[(WATER_ARROW, 200)])? {
                            return Ok(());
                        }
                        ctx.say(131, "'Wooden Arrow' became 'Water Arrow'$R;")?;
                        return ctx.say(131, "Suddenly...suddenly!$R;$RCan't make any more$R;If you want to make more$R;bring me a Water Summoning Stone$R;");
                    }
                    let arrows = u16::try_from(arrows).unwrap_or(0);
                    // security: one exchange after the menu; a missing stone or arrow, or a full bag, ends the talk
                    // with nothing given
                    if !ctx.exchange(&[(WATER_STONE, 1), (WOODEN_ARROW, arrows)], &[(WATER_ARROW, arrows)])? {
                        return Ok(());
                    }
                    ctx.say(131, "'Wooden Arrow' became 'Water Arrow'$R;")?;
                    ctx.say(131, "Thank you for the 'Water Spirit Summoning Stone'$R;Please come visit again!$R;")?;
                }
                2 => ctx.say(131, MISUNDERSTOOD)?,
                _ => {}
            }
            return Ok(());
        }
        ctx.say(131, "...?$R;Nothing here$R;")
    })
}

// ---- Sky Open Cafe: Butterfly (11001337) -------------------------------------------------------------------------

/// Butterfly (11001337), Sky Open Cafe (map 20081000): silent fluttering.
pub const BUTTERFLY: EventDef = event_def(11001337, "Script.M11001337.S11001337", EventKind::Npc, butterfly);

fn butterfly(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000260, 131, ".....$R;", "Butterfly") })
}

// ---- Sky Open Cafe: Songstress Nana (11001448) -------------------------------------------------------------------

/// Songstress Nana (11001448), Sky Open Cafe (map 20081000): sings.
pub const DIVA_NANA: EventDef = event_def(11001448, "Script.M11001448.S11001448", EventKind::Npc, diva_nana);

fn diva_nana(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "La la~, la la la la~!$R;La la la~!$R;", "Songstress Nana") })
}

// ---- Sky Open Cafe: Male Hairstyle (11001338) --------------------------------------------------------------------

const TREASURE_BOX_15: u32 = 10022115;
const NO_WIG: u16 = 255;

/// Letter menu entry: the letter item, the hair style it gives and the line shown without it.
const LETTERS: [(&str, u32, u16, &str); 22] = [
    ("Lovely Popular Letter", 10020768, 17, "Lovely Popular Letter required.$R;"),
    ("Classic Letter", 10020770, 18, "Classic Letter required.$R;"),
    ("Latin Letter", 10020774, 34, "Latin Letter required.$R;"),
    ("Wild Letter", 10020776, 37, "Wild Letter required.$R;"),
    ("Samurai Letter", 10020777, 39, "Samurai Letter required.$R;"),
    ("Sky Pirate Letter", 10020787, 55, "Sky Pirate Letter required.$R;"),
    ("Noble Letter", 10020790, 59, "Noble Letter required.$R;"),
    ("Class President Letter", 10020789, 58, "Class President Letter required.$R;"),
    ("Angry Letter", 10075203, 84, "Angry Letter required.$R;"),
    ("Princess Letter", 10020769, 28, "Princess Letter required.$R;"),
    // security: the Midsummer letter checked is also the one taken, so the style is never free
    ("Midsummer Letter", 10020788, 25, "Midsummer Letter required.$R;"),
    ("Halloween Letter", 10020792, 61, "Halloween Letter required.$R;"),
    ("Songstress Letter", 10020784, 47, "Songstress Letter required.$R;"),
    ("Valentine Letter", 10020779, 40, "Valentine Letter required.$R;"),
    ("Debut Letter", 10020780, 41, "Debut Letter required.$R;"),
    ("Part-time Job Letter", 10020795, 73, "Part-time Job Letter required.$R;"),
    ("Legendary Letter", 10020797, 78, "Legendary Letter required.$R;"),
    ("Big Dipper Letter", 10074500, 83, "Big Dipper Letter required.$R;"),
    ("Summer Vacation Letter", 10074800, 85, "Summer Vacation Letter required.$R;"),
    ("Rutile Hair Catalog", 10020759, 19, "Rutile Hair Catalog$R;"),
    // intentional: the Gemini letter gives the same style as the Rutile catalog
    ("Gemini Letter", 10020773, 19, "Gemini Letter required.$R;"),
    ("Selfish Letter", 10075211, 106, "Selfish Letter required.$R;"),
];

/// Male Hairstyle (11001338), Sky Open Cafe (map 20081000): trades a hairstyle letter for its male hair style and
/// opens Treasure Box 15.
pub const MALE_HAIRSTYLE: EventDef = event_def(11001338, "Script.S11001338", EventKind::Npc, male_hairstyle);

fn male_hairstyle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("What would you like to do?", "", &["Change male hairstyle", "Open Treasure Box 15", "Cancel"])
            .await?
        {
            1 => {
                let mut options: Vec<&str> = LETTERS.iter().map(|l| l.0).collect();
                options.push("None");
                let pick = ctx.select("How can I help you?", "", &options).await?;
                let Some(&(_, letter, style, missing)) = LETTERS.get(usize::from(pick).wrapping_sub(1)) else {
                    return Ok(());
                };
                // the count, the new look and the take run in one segment, so the letter cannot leave in between
                if ctx.count_item(letter)? <= 0 {
                    return ctx.say(190, missing);
                }
                ctx.set_hair_style(style)?;
                ctx.set_wig(NO_WIG)?;
                ctx.show_effect(4112)?;
                ctx.play_sound(2213, false, 100, 50)?;
                ctx.take_item(letter, 1)
            }
            2 => {
                if ctx.count_item(TREASURE_BOX_15)? <= 0 {
                    return ctx.say(190, "You don't have Treasure Box 15.$R;");
                }
                // security: the box is taken before the draw
                ctx.take_item(TREASURE_BOX_15, 1)?;
                ctx.give_random_treasure("TREASURE_BOX15")
            }
            _ => Ok(()),
        }
    })
}

// ---- Sky Open Cafe: Minstrel (11001449) --------------------------------------------------------------------------

/// Minstrel (11001449), Sky Open Cafe (map 20081000): offers a song request menu that plays nothing.
pub const MINSTREL: EventDef = event_def(11001449, "Script.M11001448.S11001449", EventKind::Npc, minstrel);

fn minstrel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_t(
            65535,
            &format!("{name}.$R;My guitar is for someone$R;as beautiful as you.$R;$RPlease, request anything.$R;I'll play it with all my heart.$R;"),
            "Minstrel",
        )?;
        // intentional: the request is read and ignored
        ctx.select(
            "Make a request?",
            "",
            &[
                "Crispy winey early spring",
                "blossom shower",
                "Fireworks!",
                "The Laughing Man",
                "Holy day, Holy night",
                "Restore original song",
                "Don't request",
            ],
        )
        .await?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[WATER_SPIRIT, BUTTERFLY, DIVA_NANA, MALE_HAIRSTYLE, MINSTREL];
