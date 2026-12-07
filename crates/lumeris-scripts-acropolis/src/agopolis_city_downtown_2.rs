//! Agopolis Downtown: the Tavern's Cafe Owner (shop, quest counter, seasonal coupon gifts, the Emil letter
//! introduction), the card workshop of Gray Colchica, the Auto-Medic card tutorial and idle townsfolk.

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{
    EmilLetter, Halloween_00, Halloween_03, Hunting_Mushroom_00, Iris_1, TutorialStep, Valentine_Day_00,
    Valentine_Day_01, White_Valentine_Day_00, White_Valentine_Day_01,
};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Tavern: Cafe Owner (11000002) -------------------------------------------------------------------------------

const OWNER: &str = "Cafe Owner";
const COUPON: u32 = 10048002;
const EMIL_LETTER: u32 = 10043081;
const CANDY: u32 = 10009200;
const DRINK: &str = "Care for a drink?";
const ALREADY: &str = "Have you already exchanged?$R;$RIf you have any leftover tickets,$R;you can give them to friends.$R;";
const THANKS: &str = "I'm always troubling you,$R;thank you so much.$R;$RI'll continue to look forward to your work!$R;";

/// Cafe Owner (11000002), Tavern (map 30010000): shop, quest counter, seasonal coupon gifts and the Emil letter
/// introduction quest.
pub const CAFE_OWNER: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 1,
        already_has_quest: "Is the quest going smoothly?$R;",
        got_normal_quest: "I'll leave it to you then.$R;$RCome back to me when the quest is done.$R;",
        got_transport_quest: "Yeah, the items are too heavy, right?$R;$RSo if you can't bring them all at once,$R;you can deliver them in several trips.$R;",
        quest_completed: "You've worked hard.$R;$RCongratulations, the quest is complete.$R;$PHere! Take your reward!$R;",
        transport: "Oh... have you collected everything?$R;",
        quest_canceled: "Hmm... if it's you, I believe you can do it,$R;I'm looking forward to it...$R;",
        quest_failed: "......$R;$PFailed?$R;$RWhat a mess,$R;I don't know what to say.$R;$PThere's nothing we can do about it this time,$R;next time you must succeed!$R;$RGot it?$R;",
        not_enough_quest_point: "Hmm...$R;$RThere's nothing special to ask of you right now,$R;how about going on another adventure?$R;",
        quest_too_easy: "Hmm... but for you,$R;this might be too easy a quest.$R;$RIs that okay with you?$R;",
        quest_too_hard: "This is a bit difficult for you, isn't it?$R;$RIs that okay with you?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000002, "Script.M30010000.S11000002", EventKind::Npc, cafe_owner)
};

fn cafe_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // the seasonal event periods are switched off here; each season's menu runs only while its flag is on
        let (valentine, white, halloween, mushroom) = ctx.pc_mut(|pc| {
            let m = &mut pc.c_mask;
            m.set_flag(Valentine_Day_00::EventActive, false);
            m.set_flag(White_Valentine_Day_00::EventActive, false);
            m.set_flag(Halloween_00::EventActive, false);
            m.set_flag(Hunting_Mushroom_00::EventActive, false);
            (
                m.test_flag(Valentine_Day_00::EventActive),
                m.test_flag(White_Valentine_Day_00::EventActive),
                m.test_flag(Halloween_00::EventActive),
                m.test_flag(Hunting_Mushroom_00::EventActive),
            )
        })?;
        if valentine && ctx.pc_mut(|pc| pc.fame())? > 10 {
            coupon_menu(ctx, false).await?;
        }
        if white && ctx.pc_mut(|pc| pc.fame())? > 10 {
            coupon_menu(ctx, true).await?;
        }
        if halloween && !ctx.pc_mut(|pc| pc.c_mask.test_flag(Halloween_03::GotTrickCandyFromCafeOwner))? {
            trick_or_treat(ctx).await?;
        }
        if mushroom && ctx.pc_mut(|pc| pc.fame())? > 10 {
            mushroom_menu(ctx).await?;
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(EmilLetter::QuestDone))? && ctx.count_item(EMIL_LETTER)? > 0 {
            return emil_letter(ctx).await;
        }
        match ctx.select(DRINK, "", &["Buy items", "Sell items", "Quest counter", "Do nothing"]).await? {
            n @ 1..=3 => counter(ctx, n).await,
            _ => Ok(()),
        }
    })
}

/// Menu entries 1-3 shared by every Cafe Owner menu: buy, sell, quest counter.
async fn counter(ctx: &mut ScriptCtx, n: u8) -> ScriptResult {
    match n {
        1 => ctx.open_shop_buy(4).await,
        2 => ctx.open_shop_sell(4).await,
        _ => ctx.handle_quest(6).await,
    }
}

/// A coupon gift of the Valentine (`white` false) or White Valentine (`white` true) season.
struct Gift {
    name: &'static str,
    item: u32,
    mark: fn(&mut ActorPc),
}

const WALLPAPER: Gift = Gift {
    name: "Heart Pattern Wallpaper",
    item: 30040012,
    mark: |pc| pc.c_mask.set_flag(Valentine_Day_01::ExchangedHeartWallpaper, true),
};
// intentional: the floor exchange marks the wallpaper flag, so the floor stays exchangeable and the wallpaper does not
const FLOOR: Gift = Gift {
    name: "Heart Pattern Floor",
    item: 30050113,
    mark: |pc| pc.c_mask.set_flag(Valentine_Day_01::ExchangedHeartWallpaper, true),
};
const SMALL_RUG: Gift = Gift {
    name: "Small Carpet (White Valentine's)",
    item: 31130027,
    mark: |pc| pc.c_mask.set_flag(White_Valentine_Day_01::ExchangedSmallRug, true),
};
const LARGE_RUG: Gift = Gift {
    name: "Large Carpet (White Valentine's)",
    item: 31130109,
    mark: |pc| pc.c_mask.set_flag(White_Valentine_Day_01::ExchangedLargeRug, true),
};

/// The two "exchanged" flags of the season: (first gift, second gift).
fn exchanged(ctx: &mut ScriptCtx, white: bool) -> Result<(bool, bool), lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        if white {
            (m.test_flag(White_Valentine_Day_01::ExchangedSmallRug), m.test_flag(White_Valentine_Day_01::ExchangedLargeRug))
        } else {
            (m.test_flag(Valentine_Day_01::ExchangedHeartWallpaper), m.test_flag(Valentine_Day_01::ExchangedHeartFloor))
        }
    })
}

/// The season menu with the extra "Exchange 'Tavern Coupon'" entry.
async fn coupon_menu(ctx: &mut ScriptCtx, white: bool) -> ScriptResult {
    let opts = ["Buy items", "Sell items", "Quest counter", "Exchange 'Tavern Coupon'", "Do nothing"];
    match ctx.select(DRINK, "", &opts).await? {
        n @ 1..=3 => counter(ctx, n).await,
        4 => {
            if exchanged(ctx, white)? == (false, false) {
                return coupon_exchange(ctx, white).await;
            }
            ctx.play_sound(2041, false, 100, 50)?;
            ctx.say_t(131, ALREADY, OWNER)
        }
        _ => Ok(()),
    }
}

/// Picks the gift: both while neither was exchanged, otherwise the one left.
async fn coupon_exchange(ctx: &mut ScriptCtx, white: bool) -> ScriptResult {
    if ctx.count_item(COUPON)? < 15 {
        ctx.play_sound(2041, false, 100, 50)?;
        ctx.say_npc_t(0, 65535, "Not enough 'Tavern Coupons'.$R;", " ")?;
        let msg = if white {
            "During the event, take on 'White Valentine Series' quests at the [Tavern],$R;and if you complete them successfully,$R;you can earn 'Tavern Coupons'.$R;$RCollect 15 'Tavern Coupons',$R;and you can exchange them for lovely gifts.$R;"
        } else {
            "During the event, take on 'Valentine Series' quests at the [Tavern],$R;and if you complete them successfully,$R;you can earn 'Tavern Coupons'.$R;$RCollect 15 'Tavern Coupons',$R;and you can exchange them for lovely gifts.$R;"
        };
        return ctx.say_t(131, msg, OWNER);
    }
    let (first, second) = if white { (&SMALL_RUG, &LARGE_RUG) } else { (&WALLPAPER, &FLOOR) };
    let done = exchanged(ctx, white)?;
    if done == (false, false) {
        let opts = [format!("Exchange '{}'", first.name), format!("Exchange '{}'", second.name)];
        match ctx.select("Which gift would you like to exchange for?", "", &[&opts[0], &opts[1]]).await? {
            1 => return give_gift(ctx, first).await,
            2 => return give_gift(ctx, second).await,
            _ => {}
        }
    }
    match done {
        (false, true) => give_gift(ctx, first).await,
        (true, false) => give_gift(ctx, second).await,
        _ => Ok(()),
    }
}

/// Fifteen Tavern Coupons for one gift.
async fn give_gift(ctx: &mut ScriptCtx, g: &Gift) -> ScriptResult {
    ctx.say_t(
        131,
        &format!(
            "Oh!$R;$RAren't those 'Tavern Coupons'?$R;$PWould you like to exchange 15 'Tavern Coupons'$R;for the '{}'?$R;$RAs I've mentioned before,$R;but I want to remind you,$R;the gift is a bit heavy,$R;so please be careful.$R;",
            g.name
        ),
        OWNER,
    )?;
    if ctx.select("What will you do?", "", &["Don't exchange", "Exchange"]).await? != 2 {
        return Ok(());
    }
    // security: the coupons are counted again after the menu and change hands with the gift in one step, so short
    // coupons or a full bag give nothing and set no flag
    if !ctx.exchange(&[(COUPON, 15)], &[(g.item, 1)])? {
        return Ok(());
    }
    ctx.pc_mut(g.mark)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 65535, &format!("Got '{}'!$R;", g.name), " ")?;
    ctx.say_t(131, THANKS, OWNER)
}

/// Head gear that counts as a Halloween costume.
const COSTUMES: [u32; 14] = [
    50025800, 50024350, 50024351, 50024352, 50024353, 50024354, 50024355, 50024356, 50024357, 50024358, 50022500,
    50022600, 50022700, 50022800,
];

/// Trick or treat: a costume on the head earns one candy per character.
async fn trick_or_treat(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select("What would you like to do?", "", &["Greet as usual", "Trick or treat!!"]).await? != 2 {
        return Ok(());
    }
    let (head, got) = ctx.pc_mut(|pc| {
        let head = pc.inventory.equipment(EquipSlot::Head).map(|i| i.id);
        (head, pc.c_mask.test_flag(Halloween_03::GotTrickCandyFromCafeOwner))
    })?;
    let Some(head) = head else {
        return ctx.say_t(131, "Ah... this won't do!$R;Go back and dress up, then come back.$R;", OWNER);
    };
    if !COSTUMES.contains(&head) {
        return Ok(());
    }
    ctx.say_t(131, "Ah... a monster?$R;$RHey!$R;Don't play tricks, I'll give you candy.$R;", OWNER)?;
    // security: the candy flag is read again after the menu, so one character gets one candy
    if got {
        return Ok(());
    }
    if ctx.check_inventory(CANDY, 1)? {
        // gift: one candy per character, guarded by GotTrickCandyFromCafeOwner set right after
        ctx.give_item(CANDY, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Halloween_03::GotTrickCandyFromCafeOwner, true))?;
        return Ok(());
    }
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say_t(
        131,
        "......$R;$PYour bag is too full, I can't give you a reward!$R;$RYou could throw away some items you don't need,$R;or come back after reducing your inventory.$R;",
        OWNER,
    )
}

/// The mushroom hunting season menu.
async fn mushroom_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Buy items", "Sell items", "Quest counter", "Learn 'Mushroom Cuisine'", "Do nothing"];
    match ctx.select(DRINK, "", &opts).await? {
        n @ 1..=3 => counter(ctx, n).await,
        4 => mushroom_recipes(ctx).await,
        _ => Ok(()),
    }
}

async fn mushroom_recipes(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Now I'll teach you how to make 'Mushroom Cuisine',$R;which one would you like to learn?$R;", OWNER)?;
    let opts = ["Mushroom Soup", "Mushroom Bun", "Mushroom Curry", "Mushroom Stew", "Not interested"];
    let msg = match ctx.select("Which cooking method would you like to learn about?", "", &opts).await? {
        1 => "To cook 'Mushroom Soup',$R;you need 'Mushroom' and 'Wild Vegetable Juice',$R;these two ingredients.$R;",
        2 => "To cook 'Mushroom Bun',$R;you need 'Mushroom', 'Breadfruit', 'Salt',$R;these three ingredients.$R;",
        3 => "To cook 'Mushroom Curry',$R;you need 'Mushroom', 'Meat', 'Mineral Water'$R;and 'Spices',$R;these four ingredients.$R;",
        4 => "To cook 'Mushroom Stew',$R;you need 'Mushroom', 'Premium Meat', 'Mineral Water'$R;and 'Cream',$R;these four ingredients.$R;",
        5 => "Huh...?$R;",
        _ => return Ok(()),
    };
    ctx.say_t(131, msg, OWNER)
}

/// The Emil letter introduction: a free meal, then the quest explanations until "Give up".
async fn emil_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilLetter::QuestStarted, true))?;
    ctx.say_t(
        131,
        "Oh?!$R;Is that 'Emil's Letter of Introduction'?$R;$RIs it? You came at the right time!$R;$PYou must be a beginner, right?$R;$RIt must be tough, since this is your first time here?$R;It's on me! Eat as much as you like!$R;",
        OWNER,
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.heal()?;
    ctx.say_npc_t(0, 65535, "Was treated to homemade cake and black tea!$R;", " ")?;
    ctx.say_t(131, "Have you thought about trying out some quests?$R;", OWNER)?;
    let opts = ["What kind of quests are there?", "Take on a quest", "Give up"];
    loop {
        match ctx.select("Do you want to try a quest?", "", &opts).await? {
            1 => quest_kinds(ctx).await?,
            2 => defeat_piruru(ctx).await?,
            3 => return Ok(()),
            _ => {}
        }
    }
}

/// The quest kinds explained until "Nothing".
async fn quest_kinds(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "Quest requirements are usually surprisingly simple!$R;$RThe [Tavern] not only provides food and drink,$R;but also introduces work to adventurers!$R;$POver time, our reputation has grown,$R;so around [Acropolis],$R;many branches have opened.$R;$RWhen you travel, be sure to check them out.$R;$PQuest content mainly consists of$R;[Defeat monsters], [Collect/Transport items], etc.$R;$ROf course, depending on the quest content,$R;you'll receive an appropriate reward!$R;$PDifferent jobs have different methods.$R;$RWould you like to hear a detailed explanation?$R;",
        OWNER,
    )?;
    let opts = ["Quest precautions", "About [Defeat Quests]", "About [Collection Quests]", "About [Transport Quests]", "Nothing"];
    loop {
        let msg = match ctx.select("What would you like to hear about?", "", &opts).await? {
            5 => return Ok(()),
            1 => "If you complete a quest successfully,$R;you can get the corresponding experience and reward.$R;$RBut there aren't that many quests available,$R;sometimes supply exceeds demand, it's unbalanced!$R;$PSo there's a limit to how much work you can take.$R;$RI'm really sorry, but since there are other adventurers,$R;we have no choice, please understand!$R;$PIn addition,$R;to prevent people from taking quests and not reporting back,$R;all quests have a time limit!$R;$RIf you don't complete the quest within the time limit,$R;it will be considered a failure!$R;The quest will then go to another adventurer.$R;$PYour remaining quest points and time$R;can be checked in the [Quest Window].$R;$RTry not to fail,$R;please do your best!$R;",
            2 => "[Defeat Quests] require you to defeat$R;a specified number of monsters in a specified area.$R;$PFor example:$R;Defeat 5 [Piruru] in$R;[Acronia Eastern Plains].$R;$RWhen you take this kind of quest,$R;as long as you catch 5 [Piruru] in the specified area,$R;the quest is complete!$R;$P[Piruru] in other places$R;won't count. Please pay attention!$R;$PQuest details and progress$R;can be checked at any time in the [Quest Window]!$R;$RWhen on a quest, just open this window$R;to check anytime, very convenient, right?$R;$PAfter completing the quest, remember to report back$R;to receive your reward.$R;$RAs for [rewards],$R;you can collect them at any nearby [Quest Counter],$R;so just go to the nearest [Counter].$R;",
            3 => "[Collection Quests] require you to collect specified items!$R;$PIf you take a quest to collect 3 'Jellico',$R;$Ras long as you find a way to collect 3 'Jellico',$R;the quest is complete.$R;$PAfter collecting,$R;just bring the items to the [Quest Counter].$R;$RWhen you accept a [Collection Quest],$R;select [Quest Counter]$R;and a trade window will appear!$R;$PMove the collected items$R;from your inventory to the left side of the trade window,$R;$Rclick 'Confirm' then 'Trade',$R;and the items are delivered to the [Counter].$R;$PAfter trading the specified amount,$R;the quest is complete.$R;$RIf the items are too heavy$R;to trade all at once, you can deliver in batches.$R;$PI'll count the traded items.$R;$RI won't make a mistake, don't worry!!$R;",
            4 => "[Transport Quests] require you to take items from a client$R;and deliver them to a recipient!$R;$PFor example:$R;In [Downtown],$R;from [Madonna of the Tavern]$R;get 4 'Jellico'.$R;$RThen bring them to the$R;[Cafe Owner] in [Tavern].$R;$PIf you take this kind of quest,$R;just get 4 'Jellico' from [Madonna] outside the shop,$R;and deliver them to me, then it's complete.$R;$PTo deliver items,$R;just talk to the relevant person.$R;$RAfter the quest is successful,$R;just like [Defeat Quests],$R;go to the [Quest Counter] to collect your reward.$R;",
            _ => continue,
        };
        ctx.say_t(131, msg, OWNER)?;
    }
}

/// The first quest: defeat Piruru. Taking it uses up the letter and opens quest group 1.
fn defeat_piruru(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Recently, around [Acropolis],$R;many [Piruru] have appeared,$R;could you defeat them?$R;$R[Piruru] are sky-blue, pudding-like monsters.$R;$PSelect a quest from the quest list,$R;click 'Confirm' to accept the quest.$R;$RSo, would you like to take it on?$R;",
            OWNER,
        )?;
        match ctx.select("What would you like to do?", "", &["Take on the quest", "Hear the explanation again", "Give up"]).await? {
            1 => {
                if ctx.pc_mut(|pc| pc.quest_remaining())? == 0 {
                    return ctx.say_t(131, "Oh dear, your quest points are '0'!!$R;$RYou'll have to come back next time.$R;", OWNER);
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilLetter::QuestDone, true))?;
                // a letter given away during the menus is simply not taken; the quest counter is open to anyone
                if ctx.count_item(EMIL_LETTER)? > 0 {
                    ctx.take_item(EMIL_LETTER, 1)?;
                }
                ctx.handle_quest(1).await
            }
            2 => defeat_piruru(ctx).await,
            _ => Ok(()),
        }
    })
}

// ---- Lower Town: Elmina (18000010) ---------------------------------------------------------------------------------

/// Elmina (18000010), Lower Town (map 10024000): three lines of idle talk.
pub const ELMINA: EventDef = event_def(18000010, "Script.E18000010", EventKind::Npc, elmina);

fn elmina(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "Haa... Haa.....", "Elmina")?;
        ctx.say_t(0, "My lower body... feels so hot", "Elmina")?;
        ctx.say_t(0, "QAQ Huh? I didn't say anything!", "Elmina")
    })
}

// ---- Lower Town: Senior Archer (18000039) --------------------------------------------------------------------------

/// Senior Archer (18000039), Lower Town (map 10024000): no dialog.
pub const SENIOR_ARCHER: EventDef = event_def(18000039, "Script.M10024000.S18000039", EventKind::Npc, nothing);

// ---- Lower Town: Gray Colchica (11001977) --------------------------------------------------------------------------

const BAKIA: u32 = 11001975;
const GRAY: &str = "Gray Colchica";
const WRECKER: &str = "Wrecker Bakia";

/// Gray Colchica (11001977), Lower Town (map 10024000): Iris slot expansion and card assembly, after a first talk
/// with Wrecker Bakia that ends at the workshop.
pub const GRAY_COLCHICA: EventDef = event_def(11001977, "Script.M10024000.S11001977", EventKind::Npc, gray_colchica);

fn gray_colchica(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Iris_1::AfterFirstTalk))? {
            return colchica_first_talk(ctx).await;
        }
        ctx.say_t(131, "What is it?$R;", "Colchica")?;
        let opts = [
            "What is a card",
            "Expand equipment slot",
            "Hear explanation about expanding slots",
            "Upgrade card (not recommended)",
            "Hear explanation about upgrading cards",
        ];
        match ctx.select("What will you do?", "", &opts).await? {
            1 => ctx.say_t(
                131,
                "If you want to add an extra equipment slot$R;you need to bring the corresponding items$R;and there is a certain amount of risk$R;so you must be mentally prepared!$R;",
                "Colchica",
            ),
            2 => ctx.item_add_slot().await,
            3 => {
                let opts = ["What is an equipment slot expansion?", "What items are needed?", "Equipment level requirements"];
                match ctx.select("Which explanation would you like to hear?", "", &opts).await? {
                    1 => {
                        ctx.say_t(131, "Expanding equipment is used as$R;an IRIS card slot.$R;As for what equipment can be expanded?$R;$PRight-hand weapons and$R;two-handed weapons are okay$R;but throwing weapons are different.$R;Since they're thrown, it's impossible!$R;", GRAY)?;
                        ctx.say_t(131, "Here's an explanation about upper and lower body equipment$R;Upper and lower body armor can also be expanded$R;", GRAY)?;
                        ctx.say_t(131, "Lastly, here are other explanations$R;Specifically, regarding where$R;if you want to add various slots$R;you need to prepare items and processing fees.$R;Also, don't forget the risk of failure$R;don't forget about that.$R;", GRAY)
                    }
                    2 => {
                        ctx.say_t(131, "Simply put$R;the item \"Crystal of Thoughts\"$R;is required.$R;$PThis adds a slot$R;and your equipment can change a bit.$R;It's something that can be used easily, but ordinary$R;\"Crystals of Thoughts\" are relatively...$R;difficult to handle$R;to a certain extent, repeated handling builds experience$R;when players seek more changes in equipment ability$R;they must use Crystals of Thoughts with ideal effects.$R;", GRAY)?;
                        ctx.say_t(131, "Just so you know, Crystals of Thoughts$R;cannot be sold at shops.$R;If you ask Dr. Ginya,$R;the items will be turned into raw materials,$R;those won't be processed$R;and although the item itself will be transferred$R;", GRAY)
                    }
                    _ => Ok(()),
                }
            }
            4 => ctx.iris_card_assemble().await,
            5 => {
                ctx.say_t(131, "First, when preparing items$R;$PFirst, prepare ordinary cards$R;10 of them are required.$R;They must all be the same card$R;otherwise it won't work.$R;$PWhen the power of thoughts is mixed in$R;where it skillfully doesn't happen one after another$R;the whole gets mixed in, and seems to disappear.$R;", GRAY)?;
                ctx.say_t(131, "There are 4 levels of assembly from level 1 to 4.$R;The effects become more substantial$R;the more times the card is clearly assembled?$R;$PAs I just said, to make a level 1 card$R;10 ordinary cards$R;are needed,$R;and when level 1 is complete$R;you can challenge by using 2 of those level 1 cards as material$R;to make a level 2 card.$R;$PIn an unexpected way,$R;use 2 level 2 cards as material to make a level 3 card.$R;You can then make 2 level 3 cards.$R;Use as material for a level 4 card$R;theoretically it might just work out.$R;", GRAY)?;
                ctx.say_t(131, "Each time you assemble, that card's$R;effect is completed.$R;Even when straightforward, the risk is used up,$R;and because it's a thing$R;so when you've assembled it to where it's needed$R;$POne option is to leave the hand in?$R;Ah, like gambling next door seems good,$R;and maybe it'll suddenly become something or nothing, though I don't intend to complain, but sleep, and uh.$R;", GRAY)?;
                ctx.say_npc_t(BAKIA, 131, "...heh, kushun!$R;Rumor has it you're talking about me, eh?$R;", WRECKER)?;
                ctx.say_t(131, "Oh, what is it.$R;But how should I put it...$R;There are many recent equipment slot expansions$R;and people boldly challenging assembly...$R;", GRAY)?;
                ctx.say_t(131, "Although I won't say this clearly, I think$R;but like ditch expansion, assembly$R;has the risk of failure$R;$PSince assembly turns a single card itself$R;into material, so for others without material$R;even if it's okay...$R;the whole thing disappears, since there's no high success rate$R;so just be mentally prepared to fail!$R;$PLevel 1 assembly$R;still has a higher success rate...$R;because in the whole world$R;there's absolutely no such thing as guaranteed success.$R;", GRAY)
            }
            _ => Ok(()),
        }
    })
}

/// The first talk: Colchica and Bakia introduce cards, then Bakia leads the PC to the workshop.
async fn colchica_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(BAKIA, 138, "Go on, do it! One more time!$R;If it's this one, we can do it!$R;We can absolutely do it!$R;", WRECKER)?;
    ctx.say_t(131, "Let's go!$R;The risk is high but let's go!$R;We can't back down anymore!$R;", GRAY)?;
    ctx.say_npc_t(BAKIA, 158, "Ahh~~$R;Th-the borrowed Stunblade is...$R;Also, being penniless, going back or~~$R;", WRECKER)?;
    ctx.say_npc_t(0, 0, "(......What are they doing?)$R;", " ")?;
    ctx.say_npc_t(BAKIA, 134, "Damn~~,$R;From tomorrow on I'll live using a fake name.$R;", WRECKER)?;
    ctx.show_effect_on(BAKIA, 4516)?;
    ctx.say_npc_t(BAKIA, 131, "Hm?$R;Am I being merciful?$R;", WRECKER)?;
    ctx.show_effect(4506)?;
    ctx.say_npc_t(0, 0, "No, that's not it...$R;", " ")?;
    ctx.show_effect_on(11001977, 4516)?;
    ctx.say_t(131, "Bakia. You're being noisy, so come out.$R;", GRAY)?;
    ctx.say_npc_t(BAKIA, 210, "...the package then, but I'm penniless, suffering deeply, so I become myself, my tail won't move.$R;And, sorry about that.$R;I'll leave you here.$R;$PThere's that, I'm Colchica.$R;That one over there is the idiot Bakia.$R;", WRECKER)?;
    ctx.say_t(131, "Ah is that so?$R;No, bad bad. Hot harvest is not the wise wise everything's nature~.$R;What is it...?$R;Whatever, when there's a clear danger, must be a man's western, and so Bakia.$R;$PYou're like the western reason of an ordinary gambler, no?$R;Originally, the success rate of doing it properly beforehand is low, that's how it is.$R;Then it's best to stop, individually, but only the western shoot loses, the side originally has confidence in repeatedly aiming.$R;", GRAY)?;
    ctx.say_npc_t(BAKIA, 131, "That.$R;", WRECKER)?;
    ctx.say_t(131, "...the package then$R;but I'm penniless,$R;suffering deeply,$R;so I become myself$R;$PAnd, sorry about that.$R;I'll leave you here.$R;There's that, I'm Colchica.$R;That one over there is the idiot Bakia.$R;", GRAY)?;
    ctx.say_npc_t(BAKIA, 131, "What are you doing$R;...ah, hello?$R;You adventurer, are you really aiming$R;to harvest those dream fragments?$R;Got it, the name.$R;", WRECKER)?;
    ctx.say_npc_t(BAKIA, 131, "Confused, knowing the card, are you?$R;Apparently, like in the capital$R;and \"power of thoughts\" what's its nature became cards on the western side.$R;Seems to be that thing.$R;$PThe fine details I don't understand,$R;but the reason is, first process weapons and armor$R;and inserting cards lets me, no, capable of clean and tidy nature.$R;That result$R;$PAnd when you insert the card, that set$R;benefits, since the harvest of mysterious power is great.$R;", WRECKER)?;
    ctx.say_npc_t(0, 0, "Harvesting mysterious power?$R;", " ")?;
    ctx.say_t(131, "What's the actual reason?,$R;Why don't you ask the doctor$R;", GRAY)?;
    ctx.say_npc_t(BAKIA, 131, "Is that so...?$R;Wouldn't it be best to commission that to my home first?$R;", WRECKER)?;
    ctx.say_npc_t(0, 0, "As a result, what becomes of the western side after all...?$R;", " ")?;
    ctx.say_npc_t(BAKIA, 361, "Ah...$R;About the equipment processing earlier...$R;I was told, right?$R;$POriginally, regarding this card$R;research isn't finished yet,$R;and that kind of processing of course can still fail...$R;", WRECKER)?;
    ctx.say_t(131, "The first time at home is still easy to succeed.$R;But hold on, there's a chance of failure$R;From the 3rd time, it's quite dangerous.$R;$RWhen that comes out and you fail...$R;", GRAY)?;
    ctx.say_npc_t(BAKIA, 158, "Just like me, beautifully break all the equipment$R;", WRECKER)?;
    ctx.say_npc_t(BAKIA, 134, "Ah well! It's already fine!$R;Let's forget that kind of past!$R;We should look to the future!$R;We should keep moving forward!$R;", WRECKER)?;
    ctx.say_t(131, "What more should we learn from the past?$R;$PIf when failing, the high-risk gamble is hard$R;for example.$R;$RWhen carelessly messing with borrowed equipment,$R;and being scolded by friends.$R;", GRAY)?;
    ctx.show_effect_on(BAKIA, 4506)?;
    ctx.say_npc_t(BAKIA, 131, "No, that's done as...$R;$PHo, ho ho.$R;Because making people wait is bad$R;let's go to a faster place.$R;$PBut there's a reason it's bad$R;I can't say.$R;Even silently to the Mixed Knight Order?$R;Since I'm the guide, follow me.$R;", WRECKER)?;
    ctx.warp(30166000, 9, 16)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Iris_1::AfterFirstTalk, true))
}

// ---- Lower Town: Auto-Medic (18001906) -----------------------------------------------------------------------------

const MEDIC: &str = "Auto-Medic";
const SUB_STEP: &str = "Tutorial_SubStep";
const STEP11_GIFT: &str = "Tutorial_Step11Gift";

/// Auto-Medic (18001906), Lower Town (map 10024000): card slot tutorial step; hands out a weapon and a card, then a
/// headgear reward.
pub const AUTO_MEDIC: EventDef = event_def(18001906, "Script.M10024000.S18001906", EventKind::Npc, auto_medic);

fn auto_medic(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(TutorialStep::Step11Done), pc.c_int[SUB_STEP]))?;
        if done {
            return ctx.say_t(131, "Hello again!$R;$RHow's your weapon doing?$R;", MEDIC);
        }
        if sub >= 2 {
            ctx.say_t(131, "You set a card on your weapon?$R;$RGreat job!$R;$PHere, take this as a reward!$R;", MEDIC)?;
            // gift: once per character, guarded by Step11Done set in the same step
            ctx.give_item(10063708, 1, 0, 0)?;
            ctx.say_npc_t(0, 0, "Received Auto-Medic's Headgear!$R;", " ")?;
            ctx.say_t(131, "Now go report to Teacher Amis$R;at the Sky Garden!$R;", MEDIC)?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(TutorialStep::Step11Done, true);
                pc.c_int[SUB_STEP] = 0;
            })?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(131, "Hello there!$R;$RI'm Auto-Medic.$R;$PTeacher Amis sent you?$R;$RWelcome to the Card Lab!$R;", MEDIC)?;
        ctx.say_t(131, "I want to teach you about$R;card slots.$R;$PCards can be set on weapons$R;to give them special abilities.$R;$PEach weapon has a certain number$R;of card slots.$R;", MEDIC)?;
        ctx.say_t(131, "Here, take this weapon$R;and this card.$R;$PTry setting the card on$R;the weapon!$R;", MEDIC)?;
        // security: the weapon and card are handed out once per character; the shared sub step is reset by other NPCs
        let first = ctx.pc_mut(|pc| {
            let first = pc.c_int[STEP11_GIFT] == 0;
            pc.c_int[STEP11_GIFT] = 1;
            first
        })?;
        if first {
            // gift: the tutorial weapon, once per character (`STEP11_GIFT`)
            ctx.give_item(10001050, 1, 0, 0)?;
            // gift: the tutorial card, once per character (`STEP11_GIFT`)
            ctx.give_item(10009551, 1, 0, 0)?;
        }
        ctx.say_npc_t(0, 0, "Received a weapon and a card!$R;", " ")?;
        ctx.say_t(131, "Try setting the card on$R;the weapon, then talk to me again!$R;", MEDIC)?;
        ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
        ctx.navigate(0, 0)
    })
}

// ---- Lower Town: Backpack Merchant (Traveling) (11000620, 11000621) ------------------------------------------------

/// Backpack Merchant (Traveling) (11000620), Lower Town (map 10024000): no dialog.
pub const BACKPACK_MERCHANT_1: EventDef = event_def(11000620, "Script.M10024000.S11000620", EventKind::Npc, nothing);

/// Backpack Merchant (Traveling) (11000621), Lower Town (map 10024000): no dialog.
pub const BACKPACK_MERCHANT_2: EventDef = event_def(11000621, "Script.M10024000.S11000621", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] =
    &[CAFE_OWNER, ELMINA, SENIOR_ARCHER, GRAY_COLCHICA, AUTO_MEDIC, BACKPACK_MERCHANT_1, BACKPACK_MERCHANT_2];
