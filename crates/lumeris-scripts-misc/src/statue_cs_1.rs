//! The golem statue task menu; the Island of the Tower Reaching the Heavens (map 10058000): Eric's dragon stone and
//! mane crafting, the Resistance Mercenary and the sky tower keyhole; the administrator's investigation room, the
//! elevator room control board, the house of beginnings and the Titania and Dominion transfer rooms.

use futures::future::BoxFuture;
use lumeris_db::actor::GolemType;
use lumeris_db::data::gd;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

/// Takes `cost` gold when the PC has it; false and nothing taken otherwise.
fn pay(ctx: &mut ScriptCtx, cost: i64) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        if pc.gold() < cost {
            return false;
        }
        pc.set_gold(pc.gold() - cost);
        true
    })
}

// ---- Golem: Statue (0xFFFFFF33) ------------------------------------------------------------------------------------

/// Statue (0xFFFFFF33), any map: picks the task of the golem the PC is about to place.
pub const STATUE: EventDef = event_def(0xFFFF_FF33, "Script.石像", EventKind::Npc, statue);

/// The session golem's task and its item name; `None` without a session golem.
fn golem_state(ctx: &mut ScriptCtx) -> Result<Option<(GolemType, String)>, ScriptError> {
    ctx.with(|w, h| {
        let g = w.sessions.get(&h.sid?)?.partner.golem.as_ref()?;
        let name = g.item.as_ref().map(|it| it.base_data(&gd().items.items).name.clone()).unwrap_or_default();
        Some((g.golem_type, name))
    })
}

fn statue(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some((current, name)) = golem_state(ctx)? else { return Ok(()) };
        let job = match current {
            GolemType::Sell => "Tend Shop",
            GolemType::Buy => "Purchase",
            GolemType::Plant => "Collect [ Plants ]",
            GolemType::Mineral => "Collect [ Minerals ]",
            GolemType::Food => "Collect [ Food ]",
            GolemType::Magic => "Collect [ Magic Items ]",
            GolemType::TreasureBox => "Collect [ Treasure Boxes ]",
            GolemType::Excavation => "Collect [ Excavated Items ]",
            GolemType::Any => "Collect [ Various Items ]",
            GolemType::Strange => "Collect [ Unknown Items ]",
            GolemType::None => "Stop",
        };
        let previous = format!("Previous setting [ {job} ]");
        let options = [
            "Stop : Make [ Stop ]",
            "Tend Shop : Make [ Tend Shop ]",
            "Purchase : Make [ Purchase ]",
            "Collect : Collect [ Plants ]",
            "Collect : Collect [ Minerals ]",
            "Collect : Collect [ Food ]",
            "Collect : Collect [ Magic Items ]",
            "Collect : Collect [ Treasure Boxes ]",
            "Collect : Collect [ Excavated Items ]",
            "Collect : Collect [ Various Items ]",
            "Collect : Collect [ Unknown Items ]",
            previous.as_str(),
        ];
        let t = match ctx.select(&format!("Select task for {name}"), "", &options).await? {
            1 => GolemType::None,
            2 => GolemType::Sell,
            3 => GolemType::Buy,
            4 => GolemType::Plant,
            5 => GolemType::Mineral,
            6 => GolemType::Food,
            7 => GolemType::Magic,
            8 => GolemType::TreasureBox,
            9 => GolemType::Excavation,
            10 => GolemType::Any,
            11 => GolemType::Strange,
            12 => match golem_state(ctx)? {
                Some((t, _)) => t,
                None => return Ok(()),
            },
            _ => return Ok(()),
        };
        if !ctx.set_golem_type(t)? {
            // guess: the refusal line; the permission item is sold in the item shop
            ctx.say(0, "A 'Golem Gathering Permission' is needed$R;to give the collect task.$R;")?;
        }
        Ok(())
    })
}

// ---- Island of the Tower Reaching the Heavens: Eric (11001575) -----------------------------------------------------

const ERIC: &str = "Eric";
const MANE_FEE: i64 = 100_000;
const NO_FEE: &str = "The crafting fee is 100,000G. What did you come here for without money?$R;";
const MANE_PRODUCT: u32 = 50057652;

/// One crafting tier: amount taken, Eric's line, the roll `0..=range` and the winning rolls below `chance`.
struct Tier {
    count: u16,
    line: &'static str,
    range: i32,
    chance: i32,
}

/// A mane Eric can process: item, menu title, the short-stock line and the 1, 5 and 10 tiers.
struct Mane {
    item: u32,
    title: &'static str,
    short: &'static str,
    tiers: [Tier; 3],
}

const MANES: [Mane; 3] = [
    Mane {
        item: 10031152,
        title: "High-Quality Purple Dragon Mane?",
        short: "Not enough Mane of the Purple Dragon shining in gold$R;",
        tiers: [
            Tier { count: 1, line: "It's a gamble$R;", range: 999, chance: 8 },
            Tier { count: 5, line: "This might just work$R;", range: 999, chance: 50 },
            Tier { count: 10, line: "I have a feeling it won't fail$R;", range: 999, chance: 800 },
        ],
    },
    Mane {
        item: 10031151,
        title: "High-Quality Purple Dragon Mane?",
        short: "Not enough Purple Dragon Mane$R;",
        tiers: [
            Tier { count: 1, line: "Don't blame me if it fails$R;", range: 999, chance: 1 },
            Tier { count: 5, line: "It's quite tough but...$R;", range: 999, chance: 5 },
            Tier { count: 10, line: "It's a gamble$R;", range: 999, chance: 8 },
        ],
    },
    Mane {
        item: 10031150,
        title: "Purple Dragon Mane?",
        short: "Not enough Purple Dragon Mane$R;",
        tiers: [
            Tier { count: 1, line: "Don't expect this to succeed$R;", range: 9999, chance: 1 },
            Tier { count: 5, line: "It's difficult, but...$R;", range: 9999, chance: 5 },
            Tier { count: 10, line: "Don't blame me if it fails$R;", range: 999, chance: 1 },
        ],
    },
];

/// Eric (11001575), Island of the Tower Reaching the Heavens (map 10058000): sells the Dragon-Calling Stone for
/// 5,000G, retells the dragon story and gambles 100,000G plus manes on a crafted mane.
pub const ERIC_EVENT: EventDef = event_def(11001575, "Script.M10058000.S11001575", EventKind::Npc, eric);

fn eric(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say_t(131, "Oh! It's you!$R;What can I do for you today?$R;", ERIC)?;
        let options = [
            "I want a 'Dragon-Calling Stone'",
            "I'd like to hear that story again",
            "Process a 'Mane' (100,000G)",
            "Nothing",
        ];
        match ctx.select("What can I do for you today?", "", &options).await? {
            1 => dragon_stone(ctx).await,
            2 => {
                ctx.say_t(131, "You want to hear the story again?$R;$P......$R;$P............$R;$P..................$R;Well, I suppose that's fine.$R;", ERIC)?;
                ctx.say_t(131, "It's a recent tale.$R;$PA group of remarkably skilled adventurers$R;entered this tower to slay$R;the white dragon that lives here.$R;$P......Well, after a fierce battle,$R;they managed to defeat the white dragon.$R;$RBut afterward, something happened$R;that no one could have foreseen!$R;$PThe area suddenly grew dark, and$R;a massive dragon with a great purple mane$R;and purple scales appeared,$R;leading other dragons of its kind, and$R;looked down upon the adventurers.$R;", ERIC)?;
                ctx.say_t(131, "The adventurers were already exhausted$R;after the battle with the white dragon,$R;but the dragon's power was overwhelming-$R;no, it would be more accurate to say$R;it was beyond human comprehension.$R;$P......In that battle,$R;the leader of the adventurers lost his life.$R;The other adventurers who barely escaped$R;with their lives were so terrified$R;that they could never wield a sword again.$R;$RExcept for one of them.$R;$PThat person, to avenge the leader-$R;their childhood friend who was killed by the dragon-$R;climbed this tower again and again.$R;$RTime and time again.$R;$PBut no matter how far they went,$R;that dragon never once appeared$R;before them.$R;$R......Why do you think that was?$R;$PHeh, of course you wouldn't know.$R;$PThe stone in the necklace that person$R;had given them as their first and last gift$R;was what had been calling that dragon.$R;$P......And, well, that's the story.$R;", ERIC)?;
                ctx.say_t(131, "Anything else you need?$R;", ERIC)
            }
            3 => process_mane(ctx).await,
            _ => Ok(()),
        }
    })
}

/// The 5,000G Dragon-Calling Stone.
async fn dragon_stone(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "It'll cost 5,000G......$R;Is that all right with you?$R;", ERIC)?;
    let options = ["Pay 5,000G", "On second thought, never mind"];
    if ctx.select("Buy a 'Dragon-Calling Stone'?", "", &options).await? != 1 {
        return Ok(());
    }
    if ctx.pc_mut(|pc| pc.gold())? < 5000 {
        return Ok(());
    }
    ctx.say_t(131, "Obtained 'Dragon-Calling Stone'!$R;", ERIC)?;
    if !pay(ctx, 5000)? {
        return Ok(());
    }
    // gift: paid with the gold taken in the step above
    ctx.give_item(10011605, 1, 0, 0)?;
    ctx.say_t(131, "Heh heh, much obliged~ ~$R;$PUsing it is simple.$R;Just hold up the 'Dragon-Calling Stone'$R;in front of the tower.$R;That's all there is to it.$R;$PThe quality is inferior to the stone in the story,$R;but it's more than enough to summon a dragon.$R;$PYou've made a great purchase!$R;$RI'll be praying for your success~.$R;", ERIC)
}

/// Offers each mane the PC holds in turn; a finished craft ends the talk.
async fn process_mane(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.gold())? < MANE_FEE {
        return ctx.say_t(131, NO_FEE, ERIC);
    }
    for mane in &MANES {
        if ctx.count_item(mane.item)? <= 0 {
            continue;
        }
        let pick = ctx.select(mane.title, "", &["1", "5", "10", "Nothing"]).await?;
        let Some(tier) = mane.tiers.get(usize::from(pick).wrapping_sub(1)) else { continue };
        if ctx.select("Really craft it?", "", &["Yes", "No"]).await? != 1 {
            continue;
        }
        if ctx.count_item(mane.item)? < i32::from(tier.count) {
            if tier.count > 1 {
                ctx.say_t(0, mane.short, ERIC)?;
            }
            continue;
        }
        // security: the fee is checked again after the menus and taken with the manes in the same step.
        if !pay(ctx, MANE_FEE)? {
            return ctx.say_t(131, NO_FEE, ERIC);
        }
        ctx.take_item(mane.item, tier.count)?;
        ctx.say_t(0, tier.line, ERIC)?;
        if ctx.random(0, tier.range)? < tier.chance {
            ctx.give_item(MANE_PRODUCT, 1, 0, 0)?;
            return ctx.say_t(0, "Success$R;", ERIC);
        }
        return ctx.say_t(0, "Failed$R;", ERIC);
    }
    ctx.say_t(131, "Which one shall we work on?$R;", ERIC)?;
    ctx.say_t(131, "......$R;$PHm?$R;There's nothing here at all.$R;", ERIC)
}

// ---- Island of the Tower Reaching the Heavens: Resistance Mercenary (11001685) -------------------------------------

/// Resistance Mercenary (11001685), Island of the Tower Reaching the Heavens (map 10058000): explains the ride to
/// Acropolis is broken.
pub const RESISTANCE_MERCENARY: EventDef =
    event_def(11001685, "Script.M10058000.S11001685", EventKind::Npc, resistance_mercenary);

fn resistance_mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Go to Acropolis?", "", &["Don't go", "Go"]).await? == 2 {
            ctx.say_t(131, "Ah, sorry about this.$R;My beloved ride that I'm so proud of$R;seems to have broken down,$R;so I can't take you$R;all the way to Acropolis.$R;$PSorry, but could you$R;make it back on your own?$R;$RIt'll be fine!$R;Someone like you should have no trouble!$R;", "Resistance Mercenary")?;
        }
        Ok(())
    })
}

// ---- Island of the Tower Reaching the Heavens: Sky Tower Keyhole (12002090) ----------------------------------------

/// Sky Tower Keyhole (12002090), Island of the Tower Reaching the Heavens (map 10058000): shows the open lock.
pub const SKY_TOWER_KEYHOLE: EventDef =
    event_def(12002090, "Script.M10058000.S12002090", EventKind::Npc, sky_tower_keyhole);

fn sky_tower_keyhole(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 131, "The lock switch is set to the 'Open' position.$R;", " ") })
}

// ---- Administrator's Investigation Room: ECO Operations Team (18000002) --------------------------------------------

/// ECO Operations Team (18000002), Administrator's Investigation Room (map 20080001): one line of talk.
pub const ECO_OPERATIONS_TEAM: EventDef =
    event_def(18000002, "Script.M20080001.S18000002", EventKind::Npc, eco_operations_team);

fn eco_operations_team(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Did you do something bad?$R;$ROtherwise why would you have been brought here!$R;", "ECO Operations Team")
    })
}

// ---- Elevator Room: Control Board (12001162) ------------------------------------------------------------------------

/// Slots checked after the transfer, in this order.
const LEVEL_CHECKED_SLOTS: [EquipSlot; 12] = [
    EquipSlot::Back,
    EquipSlot::ChestAcce,
    EquipSlot::Face,
    EquipSlot::FaceAcce,
    EquipSlot::Head,
    EquipSlot::HeadAcce,
    EquipSlot::LeftHand,
    EquipSlot::LowerBody,
    EquipSlot::RightHand,
    EquipSlot::Shoes,
    EquipSlot::Socks,
    EquipSlot::UpperBody,
];

/// Control Board (12001162), Elevator Room (map 20170000): teleports to the Titania realm, or transfers to the
/// Dominion realm and takes off equipment above the Dominion level.
pub const CONTROL_BOARD: EventDef = event_def(12001162, "Script.M20170000.S12001162", EventKind::Npc, control_board);

/// Says why the PC cannot pass (possession or an open quest); true when it can.
fn can_pass(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if ctx.possessioned_count()? != 0 {
        ctx.say(131, "You'll need to release possession before you can pass through.")?;
        return Ok(false);
    }
    if ctx.pc_mut(|pc| pc.quest.is_some())? {
        ctx.say(131, "You need to turn in the quest before you can pass through.")?;
        return Ok(false);
    }
    Ok(true)
}

fn control_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "The control panel's$R;power is still connected$R;", "")?;
        let options = ["Operate", "Press the upper button", "Press the lower button"];
        match ctx.select("Operate the panel?", "", &options).await? {
            2 => {
                ctx.show_effect(5289)?;
                ctx.say_npc_t(0, 131, "Beep......$R;$P......$R;$P............$R;$P..................$R;$PAccess successful.$R;Beginning teleport to the Titania realm.$R;", " ")?;
                ctx.show_effect(5314)?;
                ctx.wait(990)?;
                ctx.warp(11058000, 128, 157)
            }
            3 => {
                if !can_pass(ctx)? {
                    return Ok(());
                }
                ctx.show_effect(5289)?;
                ctx.say_npc_t(0, 0, "Beep......$R;$P......$R;$P............$R;$P..................$R;$PConnection successful.$R;Transfer to the Dominion realm?$R;", "")?;
                if ctx.select("Transfer?", "", &["Begin dimensional rebirth"]).await? != 1 {
                    return Ok(());
                }
                // security: possession and quest are checked again after the menu.
                if !can_pass(ctx)? {
                    return Ok(());
                }
                let (lv, job_lv) = ctx.pc_mut(|pc| (pc.dominion_level(), pc.dominion_job_level()))?;
                let info = format!(
                    "Now showing your information in the Dominion realm$R;$RLV$R;{lv}$RJOBLV$R;{job_lv}.$R;"
                );
                ctx.say_npc_t(0, 0, &info, "")?;
                ctx.show_effect(5313)?;
                ctx.wait(990)?;
                ctx.warp(12058000, 127, 155)?;
                ctx.set_home_point(12058000, 128, 155)?;
                for slot in LEVEL_CHECKED_SLOTS {
                    let over = ctx.pc_mut(|pc| {
                        let items = &gd().items.items;
                        pc.inventory.equipment(slot).is_some_and(|it| it.base_data(items).possible_lv > pc.dominion_level())
                    })?;
                    if over {
                        ctx.remove_equipment(slot)?;
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    })
}

// ---- House of Beginnings: Starting Home (18000189) -----------------------------------------------------------------

/// Starting Home (18000189), House of Beginnings (map 30090002): a knock at the door, then out to Istoh Cape.
pub const STARTING_HOME: EventDef = event_def(18000189, "Script.M30090002.S18000189", EventKind::Npc, starting_home);

fn starting_home(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "Knock knock!$R;$R(It seems someone has come......)$R;", "")?;
        ctx.warp(10018104, 204, 65)
    })
}

// ---- Titania Transfer Room: Tania Teleport Room (18000190) ---------------------------------------------------------

/// Tania Teleport Room (18000190), Titania Transfer Room (map 30140000): the chief's farewell, then out to Istoh
/// Cape.
pub const TANIA_TELEPORT_ROOM: EventDef =
    event_def(18000190, "Script.M30140000.S18000190", EventKind::Npc, tania_teleport_room);

fn tania_teleport_room(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        let msg = format!("{name}......$R;$RFrom now on, you$R;shall make your way to the world of Emil.$R;$PIt is the custom of us Titanian people$R;to be cast into a foreign land$R;on the day of the 1,200th moon after our birth.$R;$PI imagine the elder of your clan$R;has already taught you of this.$R;$PThere is one thing I must$R;tell you before you go.$R;$PThe key to ending the trials that lie before you$R;is within your own mind.$R;$R......Though you will not be able$R;to recall it now.$R;$PAs you continue your journey in the land of Emil,$R;the seal on your memory will be broken,$R;and you will come to remember it.$R;$PSeek it out by your own strength-$R;the key that unlocks the seal of your memory.$R;$PGo forth, young one.$R;May great fortune lie ahead of you.$R;");
        ctx.say_t(131, &msg, "Titania Transfer Room Chief")?;
        ctx.warp(10018104, 203, 64)
    })
}

// ---- Dominion Transfer Room: Domini Teleport Room (18000191) -------------------------------------------------------

/// Domini Teleport Room (18000191), Dominion Transfer Room (map 30141000): the chief's farewell, then out to Istoh
/// Cape.
pub const DOMINI_TELEPORT_ROOM: EventDef =
    event_def(18000191, "Script.M30141000.S18000191", EventKind::Npc, domini_teleport_room);

fn domini_teleport_room(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        let msg = format!("{name}......$R;$RSo you really intend to go.$R;$PIn that world, there are not only the Emil people$R;but also the Titania people, who are the eternal$R;sworn enemies of us Dominions.$R;$P......I suppose there is no use in saying it.$R;$PSeeking the power to fight and triumph$R;over the invaders who threaten our world,$R;wandering the three realms is the destiny of our race.$R;$RIt seems that, at last,$R;that time has come for you as well......$R;$P......Go forth then.$R;$RI shall pray here that your battles$R;may bear much fruit.$R;");
        ctx.say_t(131, &msg, "Dominion Transfer Room Chief")?;
        ctx.warp(10018104, 204, 64)
    })
}

pub static EVENTS: &[EventDef] = &[
    STATUE,
    ERIC_EVENT,
    RESISTANCE_MERCENARY,
    SKY_TOWER_KEYHOLE,
    ECO_OPERATIONS_TEAM,
    CONTROL_BOARD,
    STARTING_HOME,
    TANIA_TELEPORT_ROOM,
    DOMINI_TELEPORT_ROOM,
];
