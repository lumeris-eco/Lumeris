//! Island of the Tower Reaching the Heavens (map 12058000): the merchants, the point reset service, the Resistance
//! quest counter, the airship to Battleship Island, the WRP ranking boards and the Tuner of War. Gunkan Island
//! Underground (map 22197000): the shops and the Resistance talk NPCs.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::PcRace;
use lumeris_db::item::{EquipSlot, WarehousePlace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::bases;
use lumeris_scripts::flags::{Neko_09, saga8_01};

const INSUFFICIENT_GOLD: &str = "Insufficient gold$R;";

// ---- Island of the Tower Reaching the Heavens: General Merchant (11001588) ------------------------------------------

const GENERAL_MERCHANT_NAME: &str = "General Merchant";
const GOOD_NIGHT: &str = "Well then, good night~$R;";

/// General Merchant (11001588), Island of the Tower Reaching the Heavens (map 12058000): shop, bank, warehouse and a
/// paid rest that heals, or sends a PC holding every soul shard into the night.
pub const GENERAL_MERCHANT: EventDef =
    event_def(11001588, "Script.M12002101.S11001588", EventKind::Npc, general_merchant);

fn general_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome.$R;$RIf you're tired, you can enter the tent$R;to rest.$R;", GENERAL_MERCHANT_NAME)?;
        let options = [
            "Buy items",
            "Sell items",
            "Bank deposit",
            "Bank withdrawal",
            "Use warehouse (500G)",
            "Rest (300G)",
            "Nothing",
        ];
        match ctx.select("Is there anything I can help with?", "", &options).await? {
            1 => ctx.open_shop_buy(265).await,
            2 => ctx.open_shop_sell(265).await,
            3 => ctx.bank(true).await,
            4 => ctx.bank(false).await,
            5 => ctx.open_ware_house(WarehousePlace::TowerGoesToHeaven).await,
            6 => rest(ctx).await,
            _ => Ok(()),
        }
    })
}

/// The 300 gold rest: with item 10002002 and all four soul shards it warps into the night, otherwise it heals.
async fn rest(ctx: &mut ScriptCtx) -> ScriptResult {
    let shards = ctx.count_item(10002002)? > 0
        && ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(Neko_09::GotSoulShard1)
                && pc.c_mask.test_flag(Neko_09::GotSoulShard2)
                && pc.c_mask.test_flag(Neko_09::GotSoulShard3)
                && pc.c_mask.test_flag(Neko_09::GotSoulShard4)
        })?;
    if shards {
        if ctx.pc_mut(|pc| pc.gold())? < 300 {
            return ctx.say(131, INSUFFICIENT_GOLD);
        }
        ctx.say_t(131, "......Eh!?$R;You want me to wake you when night comes?$R;$RWell, as long as you pay,$R;I don't really mind.$R;$RBut the flying garden to Battleship Island isn't running, you know?$R;", GENERAL_MERCHANT_NAME)?;
        if ctx.select("What to do?", "", &["Then I'll skip it after all.", "I don't mind"]).await? == 2 {
            ctx.say_t(131, "Then I'll wake you when night comes.$R;", GENERAL_MERCHANT_NAME)?;
            ctx.say_t(131, GOOD_NIGHT, GENERAL_MERCHANT_NAME)?;
            // security: the gold is checked again after the menu and taken in the same step.
            if !pay(ctx, 300)? {
                return ctx.say(131, INSUFFICIENT_GOLD);
            }
            ctx.play_sound(4001, false, 100, 50)?;
            ctx.warp(50063000, 121, 236)?;
        }
        return Ok(());
    }
    if !pay(ctx, 300)? {
        return ctx.say(131, INSUFFICIENT_GOLD);
    }
    ctx.play_sound(4001, false, 100, 50)?;
    ctx.fade(1, 0)?;
    ctx.wait(10000)?;
    ctx.fade(0, 0)?;
    ctx.heal()?;
    ctx.wait(1000)?;
    ctx.say_t(131, GOOD_NIGHT, GENERAL_MERCHANT_NAME)?;
    ctx.wait(8250)?;
    ctx.wait(990)
}

/// Takes `cost` gold when the PC has at least that much; false otherwise.
fn pay(ctx: &mut ScriptCtx, cost: i64) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        if pc.gold() < cost {
            return false;
        }
        pc.set_gold(pc.gold() - cost);
        true
    })
}

// ---- Island of the Tower Reaching the Heavens: Passerby (11001637) --------------------------------------------------

const DEM_NO_RESET: &str = "DEM cannot reset points$R;";

/// Passerby (11001637), Island of the Tower Reaching the Heavens (map 12058000): resets stat or skill points, free up
/// to level 11 and 100,000 gold above.
pub const PASSERBY: EventDef = event_def(11001637, "Script.M12002102.S11001637", EventKind::Npc, passerby);

fn passerby(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000405, 131, "Did you allocate stat points wrong and want to reset them?$R;", "Passerby")?;
        let options = ["Reset stat points (Free under LV10)", "Reset skill points (Free under LV10)", "Nothing"];
        match ctx.select("Reset points", "", &options).await? {
            1 => {
                // intentional: a DEM only gets the message, the reset still follows
                if ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
                    ctx.say(131, DEM_NO_RESET)?;
                }
                let (level, gold) = ctx.pc_mut(|pc| (pc.level(), pc.gold()))?;
                if level > 11 && gold <= 100000 {
                    return ctx.say(131, INSUFFICIENT_GOLD);
                }
                ctx.reset_status_point()?;
                reset_effect(ctx)?;
                if level > 11 {
                    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 100000))?;
                }
                ctx.say(131, "Returned to initial state$R;")
            }
            2 => {
                if ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
                    ctx.say(131, DEM_NO_RESET)?;
                }
                let (level, gold, no_skills) =
                    ctx.pc_mut(|pc| (pc.level(), pc.gold(), pc.skills.is_empty() && pc.skills2.is_empty()))?;
                if no_skills {
                    return ctx.say(131, "You have no skills$R;");
                }
                if level > 11 && gold <= 100000 {
                    return ctx.say(131, INSUFFICIENT_GOLD);
                }
                ctx.reset_skill(1)?;
                ctx.reset_skill(2)?;
                reset_effect(ctx)?;
                if level > 11 {
                    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 100000))?;
                }
                ctx.say(131, "Skills have been reset$R;")
            }
            _ => Ok(()),
        }
    })
}

fn reset_effect(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)
}

// ---- Island of the Tower Reaching the Heavens: Resistance Reception (11001589) --------------------------------------

const COMMUNICATOR: &str = "Resistance Communicator";
const LITTLE_WARRIOR: &str = "Little warrior.$R;$RMay your noble soul$R;not be tainted by this world......$R;";

/// Resistance Reception (11001589), Island of the Tower Reaching the Heavens (map 12058000): quest counter (groups 61
/// and 253) and the newcomer guide.
pub const RESISTANCE_RECEPTION: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Oh dear, your remaining quest points are 0$R;Come back next time$R;",
        least_quest_point: 1,
        quest_failed: "Failed?$R;$RWhat a shame$R;Make sure you succeed next time$R;",
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'm counting on you$R;$RCome find me again after the quest is done;",
        got_transport_quest: "Yes, the items are too heavy$R;so if you can't deliver them all at once$R;you can deliver in several batches;",
        quest_completed: "Well done$R;$RThe quest succeeded$R;Here! This is for you!;",
        transport: "Oh oh... did you bring everything?;",
        quest_canceled: "Hmm... if it's you, I believe you can do it$R;I'm looking forward to it......;",
        quest_too_easy: "Hmm... but for you$R;this might be too easy$R;$RIs that all right?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11001589, "Script.M12002102.S11001589", EventKind::Npc, resistance_reception)
};

fn resistance_reception(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say_t(131, "You finally came.$R;Warrior of another world......$R;$PI'm a warrior of the \"Resistance\".$R;$RTo protect this world from invaders,$R;I take action.$R;$PThe airship over there$R;can take you to the Akronia continent mainland.$R;Will you go......$R;$RBefore that, let me explain.$R;$PYou, newly born,$R;are like a baby.$R;$RLet me guide you$R;", COMMUNICATOR)?;
        let options = [
            "Quest",
            "CP Quest",
            "Ask about Battlefield Champions",
            "About the Resistance?",
            "Recommended starting enemies?",
            "About surrounding monsters",
            "Nothing",
        ];
        match ctx.select("How about it?", "", &options).await? {
            1 => {
                ctx.say_t(131, LITTLE_WARRIOR, COMMUNICATOR)?;
                ctx.handle_quest(61).await
            }
            2 => {
                ctx.say_t(131, "Our work$R;isn't just about fighting invaders.$R;$RIt also includes repelling dangerous monsters$R;that attack people,$R;securing supplies, and transportation.$R;$PWe need many supporters$R;beyond just members,$R;so please lend us your strength.$R;$PAlso, for adventurers in production-type jobs,$R;we have other work prepared.$R;$RPlease ask the \"Communicator\"$R;for detailed explanations.$R;", "Resistance Reception")?;
                ctx.say_t(131, "This quest will consume$R;'2' remaining quest points.$R;", COMMUNICATOR)?;
                ctx.say_t(131, LITTLE_WARRIOR, COMMUNICATOR)?;
                ctx.handle_quest(253).await
            }
            3 => ctx.say_t(131, "Battlefield Champions$R;are only 10 people in this world$R;who possess special abilities.$R;$PFor detailed information, please ask$R;the Tuner of War next to the bulletin$R;board in front of headquarters.$R;", COMMUNICATOR),
            4 => ctx.say_t(131, "We fight invaders$R;and continue the resistance movement$R;to retake \"Acropolis\".$R;$PIf you're interested,$R;report to headquarters established$R;in \"Westfort\".$R;$PFor Westfort,$R;you take the flying garden from here,$R;pass through Akronia,$R;then cross the desert to arrive.$R;$PThe area around Westfort$R;is relatively safe, but$R;dangerous monsters may appear on the way.$R;$PYou can take a detour, but$R;if you get caught up,$R;you can ride a \"riding pet\"$R;to keep moving.$R;", COMMUNICATOR),
            5 => ctx.say_t(131, "LV1~: Marsus$R;LV5~: Piyopiyo$R;LV8~: Gorchin$R;LV13~: Musket Spinne$R;LV16~: Lunatic$R;", COMMUNICATOR),
            6 => ctx.say_t(131, "If you have \"remaining quest points\",$R;you can first take quests you can do$R;from me.$R;$RQuests suitable for you$R;are shown in yellow.$R;$PIf you have no remaining quest points,$R;fight with the apples of this island... uh, no, my mistake.$R;$RFight with the \"Wild Apples\".$R;$PWild Apples are$R;the weakest monsters in the Dominion world.$R;Like the \"Pelulu\" in the Emil world.$R;$PAfter leveling up,$R;please challenge the \"Little Cuckoo Chick\".$R;$RIt's stronger than Wild Apples, but$R;it shouldn't be an unbeatable enemy.$R;$PFrom that flying garden over there$R;crossing the Akronia continent,$R;since there are Wild Apples and Little Cuckoo Chicks,$R;those who want to cross the continent quickly$R;can advance without much problem.$R;$PHowever, ahead is a PvP area.$R;It's the land of Dominion where strength decides everything.$R;$RAfter LV5, you become$R;a target for PvP,$R;so be aware of your surroundings.$R;$PAfter crossing the continent,$R;the resistance presence weakens$R;and there are tents for refuge.$R;$RInside the tents is not a PvP area$R;$PThere are no resistance members inside either,$R;so if you're in trouble, please stay there for a while.$R;", COMMUNICATOR),
            _ => Ok(()),
        }
    })
}

// ---- Island of the Tower Reaching the Heavens: Teleport Point (10001627) --------------------------------------------

const ATTENDANT: &str = "Flying Garden Attendant";

/// Slots checked after the flight, in this order.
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

/// Teleport Point (10001627), Island of the Tower Reaching the Heavens (map 12058000): the 100 gold airship to
/// Battleship Island; equipment above the Dominion level is taken off on arrival.
pub const TELEPORT_POINT: EventDef = event_def(10001627, "Script.M12058000.S10001627", EventKind::Npc, teleport_point);

fn teleport_point(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "This is the airship to \"Battleship Island\".$R;$RAhead is $COa PvP-enabled area$CD.$R;$R$COLV5 and above$CD can engage in PvP.$R;Be careful of your surroundings.$R;", ATTENDANT)?;
        let options = ["Don't want to ride yet", "Ride the airship (100G)"];
        if ctx.select("Take the airship to Battleship Island", "", &options).await? != 2 {
            return Ok(());
        }
        if !pay(ctx, 100)? {
            return ctx.say_npc_t(10000023, 131, "What......$R;No money!$R;$RGet out of here$R;", ATTENDANT);
        }
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc_t(0, 0, "Paid 100G!$R;", "")?;
        ctx.say_npc_t(0, 0, "......it's shaking.$R;$RDon't fall off, okay?$R;", ATTENDANT)?;
        ctx.play_sound(2426, false, 100, 50)?;
        ctx.say_npc_t(0, 0, "......departing for Battleship Island!$R;", ATTENDANT)?;
        ctx.play_sound(2438, false, 100, 50)?;
        ctx.show_effect_at(128, 252, 8066)?;
        ctx.wait(1980)?;
        ctx.warp(12035000, 48, 159)?;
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
    })
}

// ---- Island of the Tower Reaching the Heavens: WRP Ranking (12001169, 12001170) -------------------------------------

/// WRP Ranking (12001169), Island of the Tower Reaching the Heavens (map 12058000): opens the WRP ranking window.
pub const WRP_RANKING_1: EventDef = bases::wrp_ranking(12001169, "Script.M12058000.S12001169");

/// WRP Ranking (12001170), Island of the Tower Reaching the Heavens (map 12058000): opens the WRP ranking window.
pub const WRP_RANKING_2: EventDef = bases::wrp_ranking(12001170, "Script.M12058000.S12001170");

// ---- Island of the Tower Reaching the Heavens: War Tuner (11001728) -------------------------------------------------

const TUNER: &str = "Tuner of War";

/// War Tuner (11001728), Island of the Tower Reaching the Heavens (map 12058000): hands a Field Champion the Proof of
/// Victor once and talks about the champion and siege battles.
pub const WAR_TUNER: EventDef = event_def(11001728, "Script.M11001728.S11001728", EventKind::Npc, war_tuner);

fn war_tuner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (champion, has_proof) =
            ctx.pc_mut(|pc| (pc.wrp_ranking <= 10, pc.c_mask.test_flag(saga8_01::GotVictorsProof)))?;
        if champion {
            if has_proof {
                return Ok(());
            }
            ctx.say_t(111, "You appear to be a Field Champion,$R;but you don't seem to have the \"Proof of Victor\".$R;$PIf you equip the \"Proof of Victor\",$R;you'll be able to use the champion skill$R;\"Hero's Blessing\".$R;$PThis is the \"Proof of Victor\".$R;$RAs a Field Champion,$R;I bestow this upon you.$R;$PThe \"Proof of Victor\" is an item$R;given unconditionally to those who are$R;Field Champions.$R;$RIf you lose it,$R;come back to me.$R;", TUNER)?;
            // gift: once per character, guarded by the GotVictorsProof flag set right after
            ctx.give_item(50106100, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(saga8_01::GotVictorsProof, true))?;
        }
        ctx.say_t(111, "I am the administrator of the Field Champions.$R;$RI oversee all battles between$R;warriors in this world.$R;$RWhat is your business?$R;", TUNER)?;
        let options = [
            "Participate in the champion battle",
            "Ask about Field Champions",
            "Ask about the siege battle",
            "Nothing",
        ];
        match ctx.select("What is your business?", "", &options).await? {
            1 => {
                ctx.say_t(111, "Will you participate in the battle?$R;$RIf you declare your participation here,$R;you'll fight and compete with other warriors$R;in the field.$R;$RAre you prepared?$R;", TUNER)?;
                if ctx.select("Participate in the battle?", "", &["Participate", "Don't participate"]).await? == 1 {
                    ctx.say_t(111, "I have registered you as a participant$R;in the champion battle.$R;$RPolish each other and$R;seize glory with your own hands.$R;", TUNER)?;
                }
                Ok(())
            }
            3 => ctx.say_t(111, "The siege battle is$R;a battle between the Dominion race and DEM$R;for ownership of Westfort.$R;", TUNER),
            _ => Ok(()),
        }
    })
}

// ---- Island of the Tower Reaching the Heavens: Weapon & Armor Merchant (11001641) -----------------------------------

const ANYTHING: &str = "Is there anything I can help with?";

/// Weapon & Armor Merchant (11001641), Island of the Tower Reaching the Heavens (map 12058000): weapon and armor
/// shops and the bank.
pub const WEAPON_ARMOR_MERCHANT: EventDef =
    event_def(11001641, "Script.M12002101.S11001641", EventKind::Npc, weapon_armor_merchant);

fn weapon_armor_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Ouch ouch......$R;Sneaking up on people$R;is too cruel......$R;$RAh, is there anything I can help with?$R;", "Weapons Merchant")?;
        let options = [
            "View weapons and armor",
            "Sell items",
            "Bank deposit",
            "Bank withdrawal",
            "Use warehouse (500G)",
            "Nothing",
        ];
        match ctx.select(ANYTHING, "", &options).await? {
            1 => match ctx.select(ANYTHING, "", &["Buy weapons", "Buy armor", "Buy other weapons", "Nothing"]).await? {
                1 => ctx.open_shop_buy(266).await,
                2 => ctx.open_shop_buy(267).await,
                3 => ctx.open_shop_buy(268).await,
                _ => Ok(()),
            },
            2 => ctx.open_shop_sell(266).await,
            3 => ctx.bank(true).await,
            4 => ctx.bank(false).await,
            5 => ctx.say_t(131, "Not yet installed$R;", GENERAL_MERCHANT_NAME),
            _ => Ok(()),
        }
    })
}

// ---- Gunkan Island Underground: Armor Merchant (11002035) -----------------------------------------------------------

const ARMOR_MERCHANT_NAME: &str = "Armor Merchant";

/// Armor Merchant (11002035), Gunkan Island Underground (map 22197000): armor shop; the back-channel goods are only
/// talk.
pub const ARMOR_MERCHANT: EventDef = event_def(11002035, "Script.M22197000.S11002035", EventKind::Npc, armor_merchant);

fn armor_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome!$R;$RFrom practical armor to back-channel goods,$R;I can humbly say I have$R;some confidence in my selection!$R;", ARMOR_MERCHANT_NAME)?;
        let options = ["Buy armor", "Buy back-channel armor", "Sell items", "Nothing"];
        match ctx.select("What can I do for you?", "", &options).await? {
            1 => {
                ctx.open_shop_buy(290).await?;
                ctx.say_t(131, "I'll be looking forward$R;to your patronage again.$R;", ARMOR_MERCHANT_NAME)
            }
            2 => {
                ctx.say_t(131, "......hmm.$R;Back-channel goods...... is it?$R;$PNo no, I'll sell them.$R;But these aren't items I can casually offer$R;to just anyone......$R;", ARMOR_MERCHANT_NAME)?;
                ctx.say_t(131, "Let me see.$R;$PI hear there's an ore called Demslite$R;deeper inside.$R;$RIf you could provide me with about 10$R;'Demslite Fragments',$R;how about we trade in back-channel goods$R;from then on?$R;", ARMOR_MERCHANT_NAME)
            }
            3 => {
                ctx.open_shop_sell(290).await?;
                ctx.say_t(131, "Please come again.$R;", "General Goods Merchant")
            }
            _ => Ok(()),
        }
    })
}

// ---- Gunkan Island Underground: Dianthus (11002017) -----------------------------------------------------------------

const MINA: u32 = 11002016;

/// Dianthus (11002017), Gunkan Island Underground (map 22197000): talk with Mina.
pub const DIANTHUS: EventDef = event_def(11002017, "Script.M22197000.S11002017", EventKind::Npc, dianthus);

fn dianthus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(MINA, 131, "Um~$R;What's going to happen from now on?$R;", "Mina")?;
        ctx.say_t(131, "Sigh~$R;What were you even listening to!?$R;", "Dianthus")?;
        ctx.say_npc_t(MINA, 131, "Sorry~$R;", "Mina")?;
        ctx.say_t(131, "Listen carefully...... (going on and on)$R;", "Dianthus")?;
        ctx.say_npc_t(MINA, 131, "Aha$R;So in other words......$R;", "Mina")?;
        ctx.say_t(131, "Yes yes!$R;", "Dianthus")?;
        ctx.say_npc_t(MINA, 131, "..........$R;$P......$R;$P...$R;$PI don't really get it~$R;", "Mina")?;
        ctx.say_t(131, "(thud)$R;", "Dianthus")
    })
}

// ---- Gunkan Island Underground: Garage (11002021) -------------------------------------------------------------------

/// Garage (11002021), Gunkan Island Underground (map 22197000): talk.
pub const GARAGE: EventDef = event_def(11002021, "Script.M22197000.S11002021", EventKind::Npc, garage);

fn garage(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "You're getting in the way of work.$R;Save the talk for later.$R;", "Garage")
    })
}

// ---- Gunkan Island Underground: General Goods Merchant (11002036) ---------------------------------------------------

const GOODS_MERCHANT_NAME: &str = "General Goods Merchant";

/// General Goods Merchant (11002036), Gunkan Island Underground (map 22197000): general goods shop; the supply goods
/// are only talk.
pub const GENERAL_GOODS_MERCHANT: EventDef =
    event_def(11002036, "Script.M22197000.S11002036", EventKind::Npc, general_goods_merchant);

fn general_goods_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome.$R;$RMy, my, the merchants of Emil$R;are quite ambitious.$R;Well, I can't be outdone either.$R;", GOODS_MERCHANT_NAME)?;
        let options = ["Buy general goods", "Buy supply goods", "Sell items", "Nothing"];
        match ctx.select("You won't be sorry for looking!", "", &options).await? {
            1 => ctx.open_shop_buy(291).await,
            2 => {
                ctx.say_t(131, "I'm truly sorry, but$R;the supply of materials is still unstable......$R;$PRegarding supply goods, we limit$R;the eligible parties.$R;", GOODS_MERCHANT_NAME)?;
                ctx.say_t(131, "I won't ask how you obtain them, but$R;if you can prepare about 10$R;'Large Bolts',$R;I'll be happy to make a deal.$R;", GOODS_MERCHANT_NAME)
            }
            3 => ctx.open_shop_sell(291).await,
            _ => Ok(()),
        }
    })
}

// ---- Gunkan Island Underground: Harnas (11002014) -------------------------------------------------------------------

/// Harnas (11002014), Gunkan Island Underground (map 22197000): talk.
pub const HARNAS: EventDef = event_def(11002014, "Script.M22197000.S11002014", EventKind::Npc, harnas);

fn harnas(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "If the Dominion world is fully invaded,$R;our world will be in danger next.$R;If this fight leads to protecting our homeland,$R;that's reason enough to fight.$R;", "Harnas")
    })
}

// ---- Gunkan Island Underground: Makina (11002022) -------------------------------------------------------------------

/// Makina (11002022), Gunkan Island Underground (map 22197000): talk.
pub const MAKINA: EventDef = event_def(11002022, "Script.M22197000.S11002022", EventKind::Npc, makina);

fn makina(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "This is no good......$R;Not just the radiator damage,$R;but the balancer's busted too.$R;$PWhat kind of enemies did you fight$R;to end up like this!?$R;", "Makina")
    })
}

// ---- Gunkan Island Underground: Mike Tarpa (11002239) ---------------------------------------------------------------

const MIKE: u32 = 11002239;
const MIKE_NAME: &str = "Mike Tarpa";

/// Mike Tarpa (11002239), Gunkan Island Underground (map 22197000): a staged fight with the Tarpa, or talk.
pub const MIKE_TARPA: EventDef = event_def(MIKE, "Script.M22197000.S11002239", EventKind::Npc, mike_tarpa);

/// Moves Mike to (107, 77) with the attack motion at motion speed `motion_speed`, then plays motion 342.
fn mike_lunge(ctx: &mut ScriptCtx, motion_speed: u16, wait: u32) -> ScriptResult {
    ctx.npc_move(MIKE, 107, 77, 410, 0, 7, 364, motion_speed, 0)?;
    ctx.npc_motion_ex(MIKE, 342, true, 10)?;
    ctx.wait(wait)
}

fn mike_tarpa(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.npc_move_actor(MIKE, 4350, -1350, 135, 0)?;
        ctx.show_effect_on(MIKE, 4501)?;
        ctx.say_t(65535, "--!?$R;", MIKE_NAME)?;
        ctx.wait(495)?;
        ctx.npc_motion_ex(MIKE, 331, true, 10)?;
        ctx.wait(990)?;
        match ctx.select("What to do?", "", &["It's a monster, exterminate!", "Talk to it", "Ignore it"]).await? {
            1 => {
                ctx.wait(990)?;
                ctx.say_t(65535, "--Wai, ......waitwaitwait!$R;$RMe not bad monster!!$R;Me, just a 'Tarpa'!$R;", MIKE_NAME)?;
                ctx.wait(330)?;
                ctx.say_t(65535, "......$R;$P......do you understand?$R;", MIKE_NAME)?;
                if ctx.select("......do you understand?", "", &["I don't, exterminate!", "I understand!"]).await? != 1 {
                    return Ok(());
                }
                ctx.say_t(65535, "You, person who doesn't understand!$R;$PCan't be helped......$R;", MIKE_NAME)?;
                ctx.say_t(65535, "Mike, fight you!$R;", MIKE_NAME)?;
                ctx.wait(330)?;
                ctx.npc_motion_ex(MIKE, 364, true, 10)?;
                ctx.wait(2640)?;
                ctx.npc_motion_ex(MIKE, 331, true, 10)?;
                ctx.wait(330)?;
                ctx.say_t(65535, "--Prepare yourself!$R;", MIKE_NAME)?;
                ctx.wait(330)?;
                ctx.say_t(65535, "Toya~~!!$R;", MIKE_NAME)?;
                ctx.wait(330)?;
                ctx.npc_motion_ex(MIKE, 342, true, 10)?;
                ctx.wait(2970)?;
                ctx.say_t(65535, "Not yet~!!$R;", MIKE_NAME)?;
                mike_lunge(ctx, 12, 2970)?;
                mike_lunge(ctx, 14, 2970)?;
                ctx.say_t(65535, "Sti~ll go~ing!!$R;", MIKE_NAME)?;
                ctx.wait(330)?;
                mike_lunge(ctx, 16, 1980)?;
                mike_lunge(ctx, 18, 3960)?;
                ctx.say_t(65535, "......$R;", MIKE_NAME)?;
                mike_lunge(ctx, 14, 1980)?;
                mike_lunge(ctx, 10, 1980)?;
                mike_lunge(ctx, 6, 2970)?;
                ctx.say_t(65535, "......u, ugh.$R;", MIKE_NAME)?;
                ctx.wait(330)?;
                ctx.npc_motion_ex(MIKE, 362, true, 10)?;
                ctx.wait(2640)?;
                ctx.npc_motion_ex(MIKE, 363, true, 10)?;
                ctx.wait(330)?;
                ctx.say_t(65535, "......you, pretty good......$R;$P......urp.$R;$R......ugh, feels sick......$R;", MIKE_NAME)?;
                ctx.wait(1980)?;
                ctx.wait(990)?;
                ctx.npc_move(MIKE, 107, 77, 410, 0, 7, 111, 10, 0)?;
                ctx.wait(990)
            }
            2 => ctx.say_t(65535, "Here, all Tarpa, dug!$R;$RTarpa, Resistance!$R;", MIKE_NAME),
            _ => Ok(()),
        }
    })
}

// ---- Gunkan Island Underground: Nanashi (11002015) ------------------------------------------------------------------

/// Nanashi (11002015), Gunkan Island Underground (map 22197000): talk.
pub const NANASHI: EventDef = event_def(11002015, "Script.M22197000.S11002015", EventKind::Npc, nanashi);

fn nanashi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......$R;$P...don't bother me.$R;Sorry, but I'm not good with women.$R;", "Nanashi")
    })
}

// ---- Gunkan Island Underground: Resistance Doctor (11002018) and Nurse (11002019) -----------------------------------

const DOCTOR: u32 = 11002018;
const NURSE: u32 = 11002019;
const WOUNDED: u32 = 11002020;
const WOUNDED_NAME: &str = "Resistance Wounded Soldier";
const DOCTOR_NAME: &str = "Resistance Doctor";
const NURSE_NAME: &str = "Resistance Nurse";

/// Resistance Doctor (11002018), Gunkan Island Underground (map 22197000): talk with the wounded soldier and nurse.
pub const RESISTANCE_DOCTOR: EventDef =
    event_def(DOCTOR, "Script.M22197000.S11002018", EventKind::Npc, resistance_doctor);

/// Resistance Nurse (11002019), Gunkan Island Underground (map 22197000): the same talk as the doctor.
pub const RESISTANCE_NURSE: EventDef = event_def(NURSE, "Script.M22197000.S11002019", EventKind::Npc, resistance_nurse);

/// The doctor scene; `doctor` and `nurse` are the faces shown for each speaker (0 is the clicked NPC).
fn doctor_scene(ctx: &mut ScriptCtx, doctor: u32, nurse: u32) -> ScriptResult {
    let say = |ctx: &mut ScriptCtx, npc: u32, motion: u16, msg: &str, title: &str| {
        if npc == 0 { ctx.say_t(motion, msg, title) } else { ctx.say_npc_t(npc, motion, msg, title) }
    };
    say(ctx, WOUNDED, 112, "Owowowowow.$R;", WOUNDED_NAME)?;
    say(ctx, doctor, 131, "Hahahahaha$R;Quite a worthwhile modification...... I mean$R;a lively patient worth treating$R;", DOCTOR_NAME)?;
    say(ctx, WOUNDED, 112, "Eh?$R;", WOUNDED_NAME)?;
    say(ctx, doctor, 131, "What, I won't do anything bad.$R;Just a little research......$R;", DOCTOR_NAME)?;
    say(ctx, WOUNDED, 112, "Ah, no, um, sorry!$R;This wound, it must have been my imagination!$R;", WOUNDED_NAME)?;
    say(ctx, nurse, 131, "Doctor!$R;Please don't tease the young ones.$R;Don't you feel sorry for him!$R;", NURSE_NAME)?;
    say(ctx, doctor, 131, "Ah~, sorry sorry.$R;Teasing patients is my bad habit.$R;I'm self-proclaimed 'reliable in skill', so be at ease.$R;", DOCTOR_NAME)?;
    say(ctx, WOUNDED, 112, "S, self-proclaimed!?$R;", WOUNDED_NAME)
}

fn resistance_doctor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { doctor_scene(ctx, 0, NURSE) })
}

fn resistance_nurse(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { doctor_scene(ctx, DOCTOR, 0) })
}

// ---- Gunkan Island Underground: Resistance Pilot (11002023) ---------------------------------------------------------

const PILOT_NAME: &str = "Resistance Pilot";

/// Resistance Pilot (11002023), Gunkan Island Underground (map 22197000): tells how his unit fell in Acropolis.
pub const RESISTANCE_PILOT: EventDef =
    event_def(11002023, "Script.M22197000.S11002023", EventKind::Npc, resistance_pilot);

fn resistance_pilot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(134, "......that's impossible$R;It can't be...... (mumbling)$R;", PILOT_NAME)?;
        if ctx.select("Try to listen?", "", &["What happened?", "Pretend I didn't see"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(134, "Wahh!?$R;Don't startle me$R;", PILOT_NAME)?;
        ctx.say_npc_t(0, 131, "Sorry.$R;I didn't mean to startle you.$R;$PWhat exactly happened?$R;", " ")?;
        ctx.say_t(134, "Both the captain and my comrades got taken out......$R;Those guys are too strong$R;", PILOT_NAME)?;
        let options = ["Please tell me in detail", "Let's leave them alone for now......"];
        if ctx.select("Listen in detail?", "", &options).await? != 1 {
            return ctx.say_t(134, "......sorry.$R;", PILOT_NAME);
        }
        ctx.say_t(134, "Got it.$R;I'll tell you everything.$R;", PILOT_NAME)?;
        ctx.say_npc_t(0, 111, "Please.$R;", " ")?;
        ctx.say_t(134, "We were the advance assault unit$R;and successfully infiltrated Acropolis.$R;Up to that point, it was fine.$R;$PYes, up to that point it was fine.$R;$PThere were strong enemies along the way too,$R;but the strength of the DEM in Acropolis$R;was beyond comparison.$R;$PIn just 5 minutes after entry......$R;", PILOT_NAME)?;
        ctx.say_npc_t(0, 111, "......$R;", " ")?;
        ctx.say_t(134, "I barely escaped with my life,$R;but the captain and all my comrades were taken out.$R;$PI'll give you good advice.$R;$PIf you value your life, give up$R;infiltrating Acropolis.$R;", PILOT_NAME)
    })
}

pub static EVENTS: &[EventDef] = &[
    GENERAL_MERCHANT,
    PASSERBY,
    RESISTANCE_RECEPTION,
    TELEPORT_POINT,
    WRP_RANKING_1,
    WRP_RANKING_2,
    WAR_TUNER,
    WEAPON_ARMOR_MERCHANT,
    ARMOR_MERCHANT,
    DIANTHUS,
    GARAGE,
    GENERAL_GOODS_MERCHANT,
    HARNAS,
    MAKINA,
    MIKE_TARPA,
    NANASHI,
    RESISTANCE_DOCTOR,
    RESISTANCE_NURSE,
    RESISTANCE_PILOT,
];
