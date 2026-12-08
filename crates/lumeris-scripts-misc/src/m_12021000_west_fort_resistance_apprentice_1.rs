//! West Fort (map 12021000): the Resistance Apprentice Girl guide, the Resistance Guard reward shops, the tailor and
//! weapon shops, the symbol generators, the WRP ranking boards and the town talk NPCs.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::bases;

const APPRENTICE_BOY: u32 = 11001602;
const APPRENTICE_BOY_NAME: &str = "Resistance Apprentice Boy";

// ---- West Fort: Resistance Apprentice Girl (11001603) ---------------------------------------------------------------

/// Resistance Apprentice Girl (11001603), West Fort (map 12021000): town guide that points the navigation arrow.
pub const RESISTANCE_APPRENTICE_GIRL: EventDef =
    event_def(11001603, "Script.M12021000.S11001603", EventKind::Npc, resistance_apprentice_girl);

/// Shows the arrow to `(x, y)` and names the destination.
fn guide_to(ctx: &mut ScriptCtx, x: u8, y: u8, msg: &str) -> ScriptResult {
    ctx.navigate(x, y)?;
    ctx.say_npc_t(APPRENTICE_BOY, 131, msg, APPRENTICE_BOY_NAME)
}

fn resistance_apprentice_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "This is the Resistance Headquarters!$R;Westfort!$R;$RIf you'd like, let me, an$R;apprentice of the Resistance,$R;show you around!$R;", "Resistance Apprentice Girl")?;
        let options = [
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
        match ctx.select("Want me to guide you around the city?", "", &options).await? {
            1 => guide_to(ctx, 161, 147, "Follow the arrow direction,$R;it will lead you to the \"Resistance Reception\".$R;"),
            2 => guide_to(ctx, 155, 147, "Follow the arrow direction,$R;it will lead you to the \"Merchant\".$R;"),
            3 => guide_to(ctx, 161, 107, "Follow the arrow direction,$R;it will lead you to the \"Item Refiner\".$R;"),
            4 => guide_to(ctx, 155, 107, "Follow the arrow direction,$R;it will lead you to the \"Appraisal Shop\".$R;"),
            5 => guide_to(ctx, 82, 171, "Follow the arrow direction,$R;it will lead you to the \"General Store\".$R;"),
            6 => guide_to(ctx, 82, 163, "Follow the arrow direction,$R;it will lead you to the \"Weapon Shop\".$R;"),
            7 => guide_to(ctx, 82, 155, "Follow the arrow direction,$R;it will lead you to the \"Tailor Shop\".$R;"),
            8 => {
                let options = ["Fortune Teller", "Fairy", "Resistance Headquarters", "No need for guidance"];
                match ctx.select("Want me to guide you around the city?", "", &options).await? {
                    1 => guide_to(ctx, 82, 83, "Follow the arrow direction,$R;it will lead you to the \"Fortune Teller\".$R;"),
                    2 => guide_to(ctx, 59, 155, "Follow the arrow direction,$R;it will lead you to the \"Fairy\".$R;"),
                    3 => guide_to(ctx, 62, 131, "Follow the arrow direction,$R;it will lead you to the \"Resistance Headquarters\".$R;"),
                    _ => Ok(()),
                }
            }
            9 => ctx.say_t(131, "If there's anything you don't understand,$R;just come ask me, the Resistance$R;apprentice!$R;", "Resistance Apprentice Girl"),
            _ => Ok(()),
        }
    })
}

// ---- West Fort: Resistance Guard (11001619) -------------------------------------------------------------------------

const GUARD: &str = "Resistance Guard";

/// Resistance Guard (11001619), West Fort (map 12021000): CP reward shops and talk about WRP.
pub const RESISTANCE_GUARD: EventDef =
    event_def(11001619, "Script.M12021000.S11001619", EventKind::Npc, resistance_guard);

fn resistance_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say_t(131, "This is the Resistance Headquarters.$R;", GUARD)?;
        match ctx.select("Need something from me?", "", &["I want to see reward items", "What is WRP?", "Quit"]).await? {
            1 => {
                let options = [
                    "Quit",
                    "I want to see rare items",
                    "I want to see equipment",
                    "I want to see medicine",
                    "I want to see materials",
                ];
                match ctx.select("CP Reward Items", "", &options).await? {
                    2 => ctx.open_shop_buy(352).await,
                    3 => ctx.open_shop_buy(353).await,
                    4 => ctx.open_shop_buy(354).await,
                    5 => ctx.open_shop_buy(355).await,
                    _ => Ok(()),
                }
            }
            2 => {
                ctx.say_t(131, "$CTW$CDar$R;$CTR$CDecord$R;$CTP$CDoint$R;commonly called WRP.$R;$RIn other words, it's the$R;battle record in the Dominion world.$R;", GUARD)?;
                ctx.say_t(131, "Anything else you'd like to ask?$R;", GUARD)?;
                let options = [
                    "Ask about how to obtain WRP",
                    "Ask about my own WRP",
                    "You're handsome, mister",
                    "Never mind",
                ];
                match ctx.select("What now?", "", &options).await? {
                    1 => ctx.say_t(131, "WRP, you see, in PvP$R;fight! fight! fight!$R;Points are given to those who win.$R;$RIn short, those who have$R;lots of WRP are strong.$R;$PBesides that, depending on your$R;contribution to the city, you can also$R;obtain points called \"CP\".$R;$RWell, for the sake of this world,$R;do your best.$R;", GUARD),
                    2 => ctx.say_t(131, "Your own WRP is always$R;displayed on the main$R;window screen.$R;$RAlso, at the entrance of the city$R;there's a WRP ranking board,$R;so you can check what level$R;you're currently at.$R;$POnly the top 100 players$R;have their names on the board.$R;Anyone else is unranked.$R;$PIf you make it into the top 10,$R;something good might happen.$R;", GUARD),
                    3 => ctx.say_t(131, "O, oh.$R;Stop it, you're embarrassing me.$R;$RBut, I have someone I've already$R;set my heart on. Sorry about that.$R;$PWhen this fight against DEM is over,$R;I'm thinking of marrying her......$R;......$R;...wait, what am I saying.$R;No, well, um$R;please pretend you didn't hear that just now.$R;", GUARD),
                    _ => Ok(()),
                }
            }
            _ => Ok(()),
        }
    })
}

// ---- West Fort: Resistance Pilot (11001668) -------------------------------------------------------------------------

/// Resistance Pilot (11001668), West Fort (map 12021000): talks about his machine.
pub const RESISTANCE_PILOT: EventDef =
    event_def(11001668, "Script.M12021000.S11001668", EventKind::Npc, resistance_pilot);

fn resistance_pilot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Hey! Welcome!$R;$RGot a question for me, the pilot?$R;No need to hold back!$R;Ask me anything!$R;", "Resistance Pilot")?;
        ctx.say_t(131, "......What is it?$R;$RYou're interested in this machine,$R;......my machine!?$R;$P......Heh heh.$R;All right, I'll answer your question!$R;", "Resistance Pilot")?;
        ctx.say_t(163, "My cute little darling$R;is this machine!$R;", "Resistance Pilot")?;
        ctx.say_t(131, "......How about it?$R;This color and shine, this body without a single scratch,$R;and......this form!$R;Don't you think it's beautiful!?$R;", "Resistance Pilot")
    })
}

// ---- West Fort: Sky-Gazing Boy (11001613) ---------------------------------------------------------------------------

/// Sky-Gazing Boy (11001613), West Fort (map 12021000): talk.
pub const SKY_GAZING_BOY: EventDef = event_def(11001613, "Script.M12021000.S11001613", EventKind::Npc, sky_gazing_boy);

fn sky_gazing_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(209, "When I look at the sun and moon$R;floating in the sky, I feel uneasy somehow.$R;$RWhy is that?$R;It was never like this before......$R;", "Boy Looking at the Sky")
    })
}

// ---- West Fort: Smith (11001611) ------------------------------------------------------------------------------------

/// Smith (11001611), West Fort (map 12021000): talk.
pub const SMITH: EventDef = event_def(11001611, "Script.M12021000.S11001611", EventKind::Npc, smith);

fn smith(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(135, "Damn DEM bastards.$R;They've reduced my precious collection$R;to such a mess......$R;$ROne day I'll turn them into scrap.$R;", "Smith")
    })
}

// ---- West Fort: Symbol No.1-7 Generators (12001193-12001199) --------------------------------------------------------

fn symbol_generator(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(0, 131, "(......beep)$R;$RWestfort Symbol$R;...... preparing deployment.$R;", "System")
    })
}

/// Symbol No.1 Generator (12001193), West Fort (map 12021000): beeps, the symbol is not deployed.
pub const SYMBOL_GENERATOR_1: EventDef =
    event_def(12001193, "Script.M12021000.S12001193", EventKind::Npc, symbol_generator);
/// Symbol No.2 Generator (12001194), West Fort (map 12021000): beeps, the symbol is not deployed.
pub const SYMBOL_GENERATOR_2: EventDef =
    event_def(12001194, "Script.M12021000.S12001194", EventKind::Npc, symbol_generator);
/// Symbol No.3 Generator (12001195), West Fort (map 12021000): beeps, the symbol is not deployed.
pub const SYMBOL_GENERATOR_3: EventDef =
    event_def(12001195, "Script.M12021000.S12001195", EventKind::Npc, symbol_generator);
/// Symbol No.4 Generator (12001196), West Fort (map 12021000): beeps, the symbol is not deployed.
pub const SYMBOL_GENERATOR_4: EventDef =
    event_def(12001196, "Script.M12021000.S12001196", EventKind::Npc, symbol_generator);
/// Symbol No.5 Generator (12001197), West Fort (map 12021000): beeps, the symbol is not deployed.
pub const SYMBOL_GENERATOR_5: EventDef =
    event_def(12001197, "Script.M12021000.S12001197", EventKind::Npc, symbol_generator);
/// Symbol No.6 Generator (12001198), West Fort (map 12021000): beeps, the symbol is not deployed.
pub const SYMBOL_GENERATOR_6: EventDef =
    event_def(12001198, "Script.M12021000.S12001198", EventKind::Npc, symbol_generator);
/// Symbol No.7 Generator (12001199), West Fort (map 12021000): beeps, the symbol is not deployed.
pub const SYMBOL_GENERATOR_7: EventDef =
    event_def(12001199, "Script.M12021000.S12001199", EventKind::Npc, symbol_generator);

// ---- West Fort: Tailor Shop (11001583) ------------------------------------------------------------------------------

const TAILOR: &str = "Tailor";
const FUSION_NOTES: &str = "To perform equipment fusion,$R;$Ryou'll need an item to inherit the appearance$R;and an item to inherit the abilities,$R;$Rtwo items in total.$R;$PWhen you perform equipment fusion, the two items$R;become one,$R;$Rand \"can't be returned to their original state,\"$R;$Rso be careful~!$R;$PItems have compatibility,$R;and if they're not compatible$R;you can't perform equipment fusion.$R;$RThere are various compatibility conditions,$R;but the main ones are......$R;$PThey must be the same type of equipment.$R;$RI mean, you can't put the appearance$R;of a helmet onto an armor,$R;no matter how you think about it, right?$R;$POther conditions include gender, race,$R;job, affiliation, LV, and more,$R;various conditions,$R;so search around for items$R;with good compatibility yourself!$R;$PWhen equipment fusion succeeds,$R;a star mark will appear on the icon.$R;$RIf you want to know more details about$R;what it looks like,$R;right-click on the icon and check$R;the appearance information section.$R;$PIf possible, I think you should try$R;with cheap items first.$R;$PEquipment fusion can be performed$R;as many times as you want,$R;$Rso if the item that you've changed$R;the appearance of starts to break,$R;you can also move the appearance$R;to a different item.$R;$PUse your favorites carefully$R;for a long time.$R;$P......$R;$POh right, there's a rumor though.$R;$RThey say in this world, there's an item$R;called \"Stylish Thread\"$R;that increases fusion success rate.$R;$RI wonder how to obtain it?$R;";

/// Tailor Shop (11001583), West Fort (map 12021000): clothing shops, with an extra shop for the WRP top 10.
pub const TAILOR_SHOP: EventDef = event_def(11001583, "Script.M12021000.S11001583", EventKind::Npc, tailor_shop);

fn tailor_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.wrp_ranking <= 10)? {
            ctx.say_t(131, "Oh my! You must be$R;one of the top rankers......!$R;$RWhat an honor~!$R;I have to give you a fitting welcome!$R;", TAILOR)?;
            let options = [
                "Buy clothing (For top rankers)",
                "Buy clothing",
                "Buy other clothing",
                "Sell items",
                "Equipment fusion",
                "Hear about equipment fusion notes",
                "Nothing",
            ];
            match ctx.select("Take your time browsing~!", "", &options).await? {
                1 => ctx.open_shop_buy(274).await?,
                2 => ctx.open_shop_buy(281).await?,
                3 => ctx.open_shop_buy(282).await?,
                4 => ctx.open_shop_sell(282).await?,
                6 => ctx.say_t(131, FUSION_NOTES, TAILOR)?,
                _ => {}
            }
            return ctx.say_t(131, "How was it~? Are you satisfied?$R;$RPlease come again~!$R;", TAILOR);
        }
        ctx.say_t(131, "Welcome~!$R;$RBesides selling clothing,$R;we also offer \"Equipment Fusion\"~!$R;", TAILOR)?;
        let options = [
            "Buy clothing",
            "Buy other clothing",
            "Sell items",
            "Equipment fusion",
            "Hear about equipment fusion notes",
            "Nothing",
        ];
        match ctx.select("Take your time browsing~!", "", &options).await? {
            1 => {
                ctx.open_shop_buy(281).await?;
                ctx.say_t(131, "Stay a little longer~.$R;", TAILOR)
            }
            2 => {
                ctx.open_shop_buy(282).await?;
                ctx.say_t(131, "Stay a little longer~.$R;", TAILOR)
            }
            3 => {
                ctx.open_shop_sell(282).await?;
                ctx.say_t(131, "Stay a little longer~.$R;", TAILOR)
            }
            5 => ctx.say_t(131, FUSION_NOTES, TAILOR),
            _ => Ok(()),
        }
    })
}

// ---- West Fort: Thor (11001774) -------------------------------------------------------------------------------------

const YORN: u32 = 11001773;

/// Thor (11001774), West Fort (map 12021000): talk with Yorn.
pub const THOR: EventDef = event_def(11001774, "Script.M12021000.S11001774", EventKind::Npc, thor);

fn thor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Why did you come to this$R;world?$R;", "Thor")?;
        ctx.say_npc_t(YORN, 131, "Well, you see.$R;I thought I could make a name for myself$R;in this world.$R;", "Yorn")?;
        ctx.say_t(131, "What an improper motive.$R;Is that all you can think of$R;looking at the state of this world?$R;", "Thor")?;
        ctx.say_npc_t(YORN, 131, "Well......yeah, I do feel it.$R;That's why I thought we couldn't$R;just live carefree by ourselves,$R;so I figured I'd lend my strength,$R;you know.$R;", "Yorn")?;
        ctx.say_t(132, "Hm, seems I need to revise my$R;perception of the Titania race a bit.$R;", "Thor")?;
        ctx.say_npc_t(YORN, 134, "Hey, what kind of prejudice$R;do you have against Titania?$R;", "Yorn")
    })
}

// ---- West Fort: WRP Ranking boards (12001171-12001174) --------------------------------------------------------------

/// WRP Ranking (12001171), West Fort (map 12021000): opens the WRP ranking window.
pub const WRP_RANKING_1: EventDef = bases::wrp_ranking(12001171, "Script.M12021000.S12001171");
/// WRP Ranking (12001172), West Fort (map 12021000): opens the WRP ranking window.
pub const WRP_RANKING_2: EventDef = bases::wrp_ranking(12001172, "Script.M12021000.S12001172");
/// WRP Ranking (12001173), West Fort (map 12021000): opens the WRP ranking window.
pub const WRP_RANKING_3: EventDef = bases::wrp_ranking(12001173, "Script.M12021000.S12001173");
/// WRP Ranking (12001174), West Fort (map 12021000): opens the WRP ranking window.
pub const WRP_RANKING_4: EventDef = bases::wrp_ranking(12001174, "Script.M12021000.S12001174");

// ---- West Fort: Wandering Bard (11001614) ---------------------------------------------------------------------------

/// Wandering Bard (11001614), West Fort (map 12021000): talk.
pub const WANDERING_BARD: EventDef =
    event_def(11001614, "Script.M12021000.S11001614", EventKind::Npc, wandering_bard);

fn wandering_bard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(435, "La la la~~ ♪$R;$RI am a wandering bard.$R;$RIn order to pass down this war to future generations$R;I wander all over the world~~ ♪$R;$P(strum ♪)$R;$P......many people see me singing$R;and say I am being careless.$R;$RBut to convey the cruelty of war$R;to future generations$R;I think this is a very important thing.$R;$PDon't you think so?$R;", "Wandering Bard")
    })
}

// ---- West Fort: War Tuner (11001727) --------------------------------------------------------------------------------

/// War Tuner (11001727), West Fort (map 12021000): no dialog; the event only ends.
pub const WAR_TUNER: EventDef = event_def(11001727, "Script.M12021000.S11001727", EventKind::Npc, war_tuner);

fn war_tuner(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- West Fort: Weapon Shop (11001582) ------------------------------------------------------------------------------

const WEAPON_SHOP_NAME: &str = "Weapon Shop";
const UPGRADE_FEE: &str = "As a service fee, each upgrade costs$R;5000 gold!$R;$RThe gold is deducted automatically,$R;so watch your balance!$R;";
const UPGRADE_NOTES: &str = "Equipment upgrades put a considerable$R;strain on items.$R;$PYou can upgrade a single piece of$R;equipment up to '10 times' max,$R;but the more you upgrade,$R;the easier it breaks,$R;so be careful!$R;$PAlso, if it breaks during the upgrade,$R;no refunds, no item guarantees,$R;absolutely none, so please$R;keep that in mind!$R;$RThat said, breaking on the first$R;or second upgrade$R;is quite rare.$R;$POh! And the equipment you want to upgrade$R;must be unequipped first!$R;";

/// Weapon Shop (11001582), West Fort (map 12021000): weapon shops, with an extra shop for the WRP top 10; upgrade
/// and synthesis only talk.
pub const WEAPON_SHOP: EventDef = event_def(11001582, "Script.M12021000.S11001582", EventKind::Npc, weapon_shop);

fn weapon_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.wrp_ranking <= 10)? {
            ctx.say_t(131, "For ranked players,$R;I have suitable items prepared!$R;", WEAPON_SHOP_NAME)?;
            let options = [
                "Buy weapons (For top rankers)",
                "Buy weapons",
                "Buy other weapons",
                "Sell items",
                "Equipment upgrade",
                "Equipment upgrade notes",
                "Request synthesis",
                "Nothing",
            ];
            match ctx.select("Take your time browsing!", "", &options).await? {
                1 => ctx.open_shop_buy(273).await?,
                2 => ctx.open_shop_buy(283).await?,
                3 => ctx.open_shop_buy(284).await?,
                4 => ctx.open_shop_sell(283).await?,
                5 => ctx.say_t(131, UPGRADE_FEE, WEAPON_SHOP_NAME)?,
                6 => ctx.say_t(131, UPGRADE_NOTES, WEAPON_SHOP_NAME)?,
                _ => {}
            }
            return ctx.say_t(131, "Strong customers like you are always welcome.$R;Come again!$R;", WEAPON_SHOP_NAME);
        }
        let options = [
            "Buy weapons",
            "Buy other weapons",
            "Sell items",
            "Equipment upgrade",
            "Equipment upgrade notes",
            "Request synthesis",
            "Nothing",
        ];
        match ctx.select("Hey! Welcome!", "", &options).await? {
            1 => ctx.open_shop_buy(283).await,
            2 => ctx.open_shop_buy(284).await,
            3 => ctx.open_shop_sell(283).await,
            4 => ctx.say_t(131, UPGRADE_FEE, WEAPON_SHOP_NAME),
            5 => ctx.say_t(131, UPGRADE_NOTES, WEAPON_SHOP_NAME),
            _ => Ok(()),
        }
    })
}

// ---- West Fort: Wendy (11001612) ------------------------------------------------------------------------------------

/// Wendy (11001612), West Fort (map 12021000): talk.
pub const WENDY: EventDef = event_def(11001612, "Script.M12021000.S11001612", EventKind::Npc, wendy);

fn wendy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......?$R;$RWhat do you want.$R;Are you saying you want to join$R;our team?$R;", "Wendy")
    })
}

// ---- West Fort: West Fort Guards (11001615, 11001620, 11001621) -----------------------------------------------------

/// West Fort Guard (11001615), West Fort (map 12021000): talk.
pub const WEST_FORT_GUARD_1: EventDef =
    event_def(11001615, "Script.M12021000.S11001615", EventKind::Npc, west_fort_guard_1);

fn west_fort_guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......I.$R;When this war is over$R;I'm going to marry that person......$R;", "Westfort Guard")
    })
}

fn west_fort_gate_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "You finally made it.$R;This is Westfort.$R;$RFor us Dominion people$R;this can be called the last hope.$R;$PEntry to Westfort is not allowed at night,$R;so please be aware.$R;", "Westfort Guard")
    })
}

/// West Fort Guard (11001620), West Fort (map 12021000): welcomes the PC and warns about night entry.
pub const WEST_FORT_GUARD_2: EventDef =
    event_def(11001620, "Script.M12021000.S11001620", EventKind::Npc, west_fort_gate_guard);
/// West Fort Guard (11001621), West Fort (map 12021000): welcomes the PC and warns about night entry.
pub const WEST_FORT_GUARD_3: EventDef =
    event_def(11001621, "Script.M12021000.S11001621", EventKind::Npc, west_fort_gate_guard);

pub static EVENTS: &[EventDef] = &[
    RESISTANCE_APPRENTICE_GIRL,
    RESISTANCE_GUARD,
    RESISTANCE_PILOT,
    SKY_GAZING_BOY,
    SMITH,
    SYMBOL_GENERATOR_1,
    SYMBOL_GENERATOR_2,
    SYMBOL_GENERATOR_3,
    SYMBOL_GENERATOR_4,
    SYMBOL_GENERATOR_5,
    SYMBOL_GENERATOR_6,
    SYMBOL_GENERATOR_7,
    TAILOR_SHOP,
    THOR,
    WRP_RANKING_1,
    WRP_RANKING_2,
    WRP_RANKING_3,
    WRP_RANKING_4,
    WANDERING_BARD,
    WAR_TUNER,
    WEAPON_SHOP,
    WENDY,
    WEST_FORT_GUARD_1,
    WEST_FORT_GUARD_2,
    WEST_FORT_GUARD_3,
];
