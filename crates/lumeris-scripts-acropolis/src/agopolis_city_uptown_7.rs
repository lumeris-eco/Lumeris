//! Uptown: Tailor Auntie's House (dyeing, tailoring and the cat spirit quests) and the Uptown street NPCs Amis,
//! Apprentice Blacksmith Arus, the travelling backpack merchants and the Ballerina.

use futures::future::BoxFuture;
use lumeris_db::item::{EquipSlot, SearchType};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{
    AYEFlags, Beginner01, Lv35Clothes01, Lv85Clothes, NDFlags, Neko_01, Neko_02, Neko_04, Puppet_02, TutorialStep,
};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Tailor Auntie's House: Dyeing Girl (11003014) -----------------------------------------------------------------

/// Dyeing Girl (11003014), Tailor Auntie's House (map 30020000): opens the dyeing window and explains dyeing.
pub const DYEING_GIRL: EventDef = event_def(11003014, "Script.M30020000.S11003014", EventKind::Npc, dyeing_girl);

fn dyeing_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("Would you like to change the color of your equipment?", "", &[
                "Dye equipment",
                "What is dyeing?",
                "Do nothing",
            ])
            .await?
        {
            1 => ctx.item_exchange(1).await?,
            2 => ctx.say_t(131, "I can change the color of dyeable$R;weapons and armor for you.$R;$PBring the piece you'd like to recolor,$R;pick the shade you fancy,$R;and I'll take care of the rest.$R;", "Dyeing Girl")?,
            _ => {}
        }
        Ok(())
    })
}

// ---- Tailor Auntie's House: Tailor Auntie (11000149) ---------------------------------------------------------------

const MOMO: &str = "Cat Spirit (Momo)";
const MIDORI: &str = "Cat Spirit (Midori)";
/// Momoko and Midori, the cat spirit dolls worn in the pet slot or carried.
const MOMOKO_DOLL: u32 = 10017900;
const MIDORI_DOLL: u32 = 10017902;
const COTTON_RIBBON: u32 = 10043700;
const CLOTH: u32 = 10021300;
const THREAD: u32 = 10019800;
const TAILOR_BANDANA: u32 = 10017904;
const DOLL_CLOTH: u32 = 10020208;
const TEDDY_MATERIALS: [(u32, u16); 6] =
    [(DOLL_CLOTH, 1), (10019701, 1), (10019702, 1), (10019703, 1), (10024002, 1), (10019600, 1)];
const ACTION_DOLL_TEDDY: u32 = 10022000;
const COME_BACK: &str = "Come back and play$R;";
const HURRY: &str = "If you can, hurry and stop the 'Prototype' from reviving$R;";
const PINK_SPIRIT: &str = "?...$RIt's a pink cat spirit...$RReally can't be helped...$R;";
const GREEN_SPIRIT: &str = "?...$RIt's a grass-green cat spirit...$RReally can't be helped...$R;";
const LAN_DISAPPEARS: &str = "But...$RIf that happens... Lan... will disappear too!!$R;$PThat won't do!!$R;";
const LAST_TWO: &str = "...Please$RAll our friends died in the war$R;$R...Now there's only the two of us left$R;$R...Only the two of us left$R;";
const SAME_MATERIALS: &str = "...$R;Understood$RThough I can't promise...$R;$PCan you bring the same materials as before?$R;'Cotton Ribbon', 'Cloth' and 'Thread'$R;$PI'll make a triangle bandana$Rjust like that cat spirit's$R;$PWe can only trust the cat spirit will inhabit$Rthe triangle bandana I make$R;$RAlright now?$R;";
const BANDANA_MATERIALS: [(u32, u16); 3] = [(COTTON_RIBBON, 1), (CLOTH, 1), (THREAD, 1)];

/// Tailor Auntie (11000149), Tailor Auntie's House (map 30020000): the cat spirit quest steps and their triangle
/// bandana, the Action Doll Teddy commission, clothing shops, tailoring and cooking.
pub const TAILOR_AUNTIE: EventDef = event_def(11000149, "Script.M30020000.S11000149", EventKind::Npc, tailor_auntie);

fn tailor_auntie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (c, a, pet, has_materials) = ctx.pc_mut(|pc| {
            let has = |id| pc.inventory.get_item_by(id, SearchType::ItemId).is_some_and(|i| i.stack >= 1);
            (
                pc.c_mask.clone(),
                pc.a_mask.clone(),
                pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id),
                has(COTTON_RIBBON) && has(CLOTH) && has(THREAD),
            )
        })?;
        let cat_doll_worn = pet == Some(MOMOKO_DOLL) || pet == Some(MIDORI_DOLL);

        if a.test_flag(Neko_04::QuestStarted)
            && !a.test_flag(Neko_04::QuestDone)
            && c.test_flag(Neko_04::AskedAboutCulprit)
            && !c.test_flag(Neko_04::ToldCulpritIsChild)
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::ToldCulpritIsChild, true))?;
            ctx.say_npc_t(0, 131, "Momo!$RWho is this granny?$R;", MIDORI)?;
            ctx.say_npc_t(0, 131, "What?$RMidori! What granny?!$R;", MOMO)?;
            ctx.say(131, "Granny?$RYou call me granny?$R;$RHmm hmm... call me granny!!$R;")?;
            ctx.say_npc_t(0, 131, "Mew mew meow...$R;", MOMO)?;
            ctx.say(131, "So that's how it is$R...You're being haunted by cat spirits again?$R;$RAre you too kind or just too foolish?$R;")?;
            ctx.say_npc(0, 131, "It's... still like that (sigh)$R;")?;
            ctx.say_npc(0, 131, "Mew mew! Mew mew meow! Meow!$R;$RMew mew! Mew mew meow! Meow!$R;")?;
            ctx.say(131, "Hmm hmm! Is that so!$R;$R...Although I don't know what it means,$Rit seems she's saying 'The culprit is a child!'$R;$P...What does that mean?$R;")?;
            return ctx.say_npc(0, 131, "The culprit is a child...??$R;");
        }
        if c.test_flag(Neko_02::AokoQuestFailed) {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::AokoQuestFailed, false))?;
            return ctx.say(131, "...Stop the 'Prototype' quickly, the kitten's soul...$Ris truly pitiful$R;$RDon't be so sad, it's not your fault$R;$RYou just did something$Rthat anyone would have to do$R;$RThat cat spirit will understand someday$R;");
        }
        let aoko_open = !a.test_flag(Neko_02::AokoQuestDone);
        if aoko_open
            && c.test_flag(Neko_02::LearnedOrigin)
            && !c.test_flag(Neko_02::GotAoko)
            && !c.test_flag(Neko_02::GotBandana)
            && has_materials
        {
            if ctx.select("Want to commission the 'Tailor Auntie's Triangle Bandana'?", "", &["Commission", "Forget it"]).await?
                == 1
            {
                // security: the materials are taken again after the menu; one dropped meanwhile ends the dialog
                if !ctx.exchange(&BANDANA_MATERIALS, &[(TAILOR_BANDANA, 1)])? {
                    return Ok(());
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::GotBandana, true))?;
                ctx.say(131, "Got 'Tailor Auntie's Triangle Bandana'.$R;")?;
                ctx.say(131, HURRY)?;
            }
            return Ok(());
        }
        if aoko_open && c.test_flag(Neko_02::LearnedOrigin) && !c.test_flag(Neko_02::GotAoko) {
            return ctx.say(131, HURRY);
        }
        if aoko_open && c.test_flag(Neko_02::HeardAdvice) && !c.test_flag(Neko_02::LearnedOrigin) && cat_doll_worn {
            return aoko(ctx, pet);
        }
        if aoko_open && c.test_flag(Neko_02::FirstTalkTailorAunt) && !c.test_flag(Neko_02::LearnedRepairMethod) {
            ctx.say(131, "If you repair the broken Action Doll$Rthe cat spirit will leave the doll and come back$R;$RIf you find a Tonka person they might tell you$Rhow to repair the Action Doll$R;$RThe craftsmen disguise themselves as Item Appraisers$R;Wonder if there's one in Acropolis~$R;")?;
            return judge(ctx).await;
        }
        if aoko_open
            && c.test_flag(Neko_02::AokoQuestStarted)
            && !c.test_flag(Neko_02::FirstTalkTailorAunt)
            && cat_doll_worn
        {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::FirstTalkTailorAunt, true))?;
            ctx.say(131, "Oh my! The cat spirit is so noisy!$R;$RWhat's wrong?$R;")?;
            ctx.say_npc_t(0, 131, "Mew!! Meow meow!! Mew...$R;", MOMO)?;
            ctx.say(131, "Really now!$R;Is that so? Like that?$RNo matter what, I'll make it for you$R;")?;
            ctx.say(131, "...??$R;")?;
            ctx.say(131, "Your cat spirit seems to have found a friend$R;$PIt may have mistaken the broken Action Doll$Rfor its master$PIn the possessed state, it can't leave at all$R;")?;
            ctx.say_npc_t(0, 131, "Meow~~~$R;", MOMO)?;
            ctx.say(131, "If you repair the broken Action Doll$Rthe cat spirit will leave the doll and come back$R;$RIf there's a Tonka person they might tell you$Rhow to repair the Action Doll$R;$RTonka is the largest producer$Rof Action Dolls and Airships$R;$RBut it's really strange...$RWhy would a 'Cat Spirit'$Rinhabit a lifeless Action Doll...$R;$RCould it be...? No... it can't be$R;")?;
            return ctx.say(131, "...?$R;");
        }

        if !a.test_flag(Neko_01::MomokoQuestDone)
            && c.test_flag(Neko_01::TalkedToPriestAgain)
            && !c.test_flag(Neko_01::GotTailorBandana)
        {
            ctx.say(131, "Oh my!$RWhat a cute pet!$R;$PSitting on your shoulder...$Rit looks... so... happy$R;")?;
            ctx.say_npc_t(0, 131, "Mew~ow$R;", "")?;
            ctx.say(131, "...??$R;")?;
            if has_materials {
                ctx.say(131, "Oh my!$R;That 'Cotton Ribbon' and 'Cloth' and 'Thread'!$R;$PWith just these three things$RI can make a lovely gift for that little one$R;$RHow about it? Want me to make one?$R;")?;
                match ctx.select("Want me to make one?", "", &["Yes", "No"]).await? {
                    1 => {
                        // security: the materials are taken again after the menu; one dropped meanwhile ends the
                        // dialog
                        if !ctx.exchange(&BANDANA_MATERIALS, &[(TAILOR_BANDANA, 1)])? {
                            return Ok(());
                        }
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::GotTailorBandana, true))?;
                        ctx.say(131, "Got 'Tailor Auntie's Triangle Bandana'.$R;")?;
                        ctx.say_npc(0, 131, "Mew-mew-meow$R;")?;
                        ctx.say(131, "How cute... it looks so happy$RWonderful$R;$POh my! Your little kitten is gone?$RWhat happened?$R;$RSo cute...$R;$R...That's right!$RMy granny said kittens love 'warm light'$R;$P If you give that kitten warm light$Rmaybe you'll see its form? How about it?$R;")?;
                        ctx.say_npc(0, 131, "Meow~$R;")?;
                    }
                    2 => ctx.say(131, "Really... can't be helped...$RCome back next time$R;")?,
                    _ => {}
                }
                return Ok(());
            }
            return ctx.say(131, "What a shame...$RIf you had 'Cotton Ribbon' and 'Cloth' and 'Thread',$R;I could make a lovely gift for it...$R;");
        }
        judge(ctx).await
    })
}

/// The Teddy commission when it is asked for or its cloth is carried, otherwise the plain shop menu.
async fn judge(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppet_02::AskedToMakeTeddy))? {
        return teddy(ctx).await;
    }
    if ctx.count_item(DOLL_CLOTH)? >= 1 {
        ctx.say(131, "Huh? That thing in your hand$R;looks like 'Cloth for Sewing Dolls'$R;$R...So that's how it is$R;$PThis is the material for the moving doll$R;'Action Doll Teddy'!$R;$RIf you want, I can make one for you$R;")?;
        match ctx.select("Want to ask her for help?", "", &["Yes", "No"]).await? {
            1 => {
                ctx.say(131, "Don't be in a hurry, a few materials are still missing$R;$ROne is 'Cotton' and another$R;is 'Arachne's Silk'$R;And finally, 3 'Needles'$R;$PBut those needles aren't ordinary needles$R;$PThey are 3 special needles$R;blessed by the God of Tailoring$R;$PHow can you get those needles?$R;$RUm... I don't really know$R;I never go outside$R;$PNo matter what, try looking around$R;I'll be waiting here$R;")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_02::AskedToMakeTeddy, true))?;
            }
            2 => plain_shop(ctx).await?,
            _ => {}
        }
        return Ok(());
    }
    plain_shop(ctx).await
}

/// Shop entries 1 to 5 shared by both menus: clothing shops, selling, tailoring and cooking.
async fn shop_entry(ctx: &mut ScriptCtx, choice: u8) -> ScriptResult {
    match choice {
        1 => {
            ctx.open_shop_buy(19).await?;
            ctx.say(131, COME_BACK)
        }
        2 => {
            ctx.open_shop_buy(20).await?;
            ctx.say(131, COME_BACK)
        }
        3 => {
            ctx.open_shop_sell(20).await?;
            ctx.say(131, COME_BACK)
        }
        4 => ctx.synthese(2054, 5, false).await,
        5 => ctx.synthese(2040, 5, false).await,
        _ => Ok(()),
    }
}

async fn plain_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let choice = ctx
        .select("What would you like to do?", "", &[
            "Buy men's clothing",
            "Buy women's clothing",
            "Sell items",
            "Commission Tailoring",
            "Commission Cooking",
            "Do nothing",
        ])
        .await?;
    shop_entry(ctx, choice).await
}

/// The shop menu with the Action Doll Teddy commission; a missing material lists them and shows the menu again.
async fn teddy(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        let choice = ctx
            .select("What is it?", "", &[
                "Buy men's clothing",
                "Buy women's clothing",
                "Sell items",
                "Commission Tailoring",
                "Commission Cooking",
                "Make Action Doll Teddy",
                "Do nothing",
            ])
            .await?;
        if choice != 6 {
            return shop_entry(ctx, choice).await;
        }
        let mut ready = true;
        for (id, _) in TEDDY_MATERIALS {
            ready &= ctx.count_item(id)? >= 1;
        }
        if ready {
            ctx.say(131, "All the materials are gathered!$R;Now it's time for me to do my part$R;Leave it to me!$R;")?;
            ctx.say(131, "Gave her 'Cloth for Sewing Dolls'$R;Gave her 'Arachne's Silk'$R;Gave her 'Cotton'$R;Gave her 'Morning Needle'$R;Gave her 'Daytime Needle'$R;Gave her 'Night Needle'$R;")?;
            ctx.fade(1, 0)?;
            ctx.wait(1000)?;
            ctx.wait(1000)?;
            ctx.fade(0, 0)?;
            ctx.say(131, "There!$R;My masterpiece, made with all my heart$R;$RSo cute, right?$R;Treasure and use it well!$R;")?;
            ctx.play_sound(4006, false, 100, 50)?;
            ctx.say(131, "Got 'Action Doll Teddy'.$R;")?;
            // security: the materials and the doll change hands in one step; a full bag keeps the materials
            ctx.exchange(&TEDDY_MATERIALS, &[(ACTION_DOLL_TEDDY, 1)])?;
            return Ok(());
        }
        ctx.say(131, "The materials for Action Doll Teddy are$R;'Cloth for Sewing Dolls'$R;'Cotton'$R;'Arachne's Silk'$R;'Needles'$R;$PThe needles must be special needles$R;blessed by the God of Tailoring,$R;or it won't work$R;$RThe God of Tailoring takes the form of a butterfly$R;watching over this world$R;$PNo matter what, search for them$R;I'll be waiting!$R;")?;
    }
}

/// Tailor Auntie reveals the Prototype; the cat spirits then plead for Lan, depending on which dolls are worn or
/// carried.
fn aoko(ctx: &mut ScriptCtx, pet: Option<u32>) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::LearnedOrigin, true))?;
    ctx.say(131, "Still like that!?$R;$RThis is a big deal...!$R;")?;
    ctx.say_npc_t(0, 131, "...!?$R;", " ")?;
    ctx.say(131, "Calm down and listen carefully$R;$RThat Action Doll Tai$Risn't an Action Doll you know$R;$PThat Tai is a 'Prototype'$R;")?;
    ctx.say_npc_t(0, 131, "...Prototype...?$R;", MOMO)?;
    ctx.say(131, "Yes~$R;$PThe Action Doll Tai$Ris a replica of an automatic combat weapon$Rmade by attaching tin to its body$Rbased on blueprints from the Mechanical Civilization era$R;$PWith current technology$Rits original performance can't be brought out$Rso it's only used as an Action Doll$R;")?;
    ctx.say(131, "It can be said that among Tais$Rthis one truly has 'original performance'$R;$PThat's called the 'Prototype'$RThe 'Prototype' with artificial intelligence$Rcan supposedly destroy a village$Rby itself in an instant$R;$PIf a 'Prototype' appears$Rthe technicians will stop the Action Doll$Rand immediately destroy it afterward$R;$PIf the old 'destruction commands'$Rremain in its electronic brain$Rthat would be a disaster$R;")?;
    ctx.say_npc_t(0, 131, "...$R;", " ")?;
    ctx.say(131, "We have to stop the 'Prototype' from activating...$R;$RNow I'll tell you how to stop Tai$R;$RThere's a maintenance box on Tai's back$R;$ROpen it, inside there's a yellow plug$RJust pull it out$R;$PThat way the 'Prototype' will$Rstop activity right away$R;$PIf the 'Prototype' recovers on its own$Rthen there's no way to stop it$R;$RIf you can, hurry and stop the 'Prototype' from reviving$R;")?;

    let has_momoko = ctx.count_item(MOMOKO_DOLL)? >= 1;
    let has_midori = ctx.count_item(MIDORI_DOLL)? >= 1;
    match pet {
        Some(MOMOKO_DOLL) if has_midori => both_plead(ctx),
        Some(MOMOKO_DOLL) => momo_pleads(ctx),
        Some(MIDORI_DOLL) => midori_pleads(ctx),
        _ if has_momoko && has_midori => both_plead(ctx),
        _ if has_momoko => momo_pleads(ctx),
        _ if has_midori => midori_pleads(ctx),
        _ => Ok(()),
    }
}

fn both_plead(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 131, "Wait!!$R;", MOMO)?;
    ctx.say(131, PINK_SPIRIT)?;
    ctx.say_npc_t(0, 131, LAN_DISAPPEARS, MOMO)?;
    ctx.say(131, "...$R;")?;
    ctx.say_npc_t(0, 131, "...Save Lan$R;", MIDORI)?;
    ctx.say_npc_t(0, 131, "Midori!?$R;", MOMO)?;
    ctx.say_npc_t(0, 131, LAST_TWO, MIDORI)?;
    ctx.say_npc_t(0, 131, "Midori...$R;", MOMO)?;
    ctx.say(131, SAME_MATERIALS)?;
    ctx.say_npc(0, 131, "Meow$R;")
}

fn momo_pleads(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 131, "Wait!!$R;", MOMO)?;
    ctx.say(131, PINK_SPIRIT)?;
    ctx.say_npc_t(0, 131, LAN_DISAPPEARS, MOMO)?;
    ctx.say(131, "...$R;")?;
    ctx.say(131, SAME_MATERIALS)?;
    ctx.say_npc(0, 131, "Meow$R;")
}

fn midori_pleads(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 131, "...Save Lan$R;", MIDORI)?;
    ctx.say(131, GREEN_SPIRIT)?;
    ctx.say_npc_t(0, 131, LAST_TWO, MIDORI)?;
    ctx.say(131, "...$R;")?;
    ctx.say(131, SAME_MATERIALS)?;
    ctx.say_npc(0, 131, "Meow$R;")
}

// ---- Uptown: Amis (18000989) ---------------------------------------------------------------------------------------

/// Amis (18000989), Uptown (map 10023000): sends new players to the Sky Garden, starts the tutorial chain for
/// graduates and points tutorial finishers to the Lv120 weapon quest.
pub const AMIS: EventDef = event_def(18000989, "Script.M10023000.S18000989", EventKind::Npc, amis);

fn amis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (finished, graduated) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(TutorialStep::Step12Done), pc.c_mask.test_flag(Beginner01::GotEmilBadge))
        })?;
        if finished {
            ctx.say_t(131, "Ah, you've come about the$R;Divine Artifact Awakening?$R;$RThe path to Lv120 weapons is$R;a long and challenging one.$R;", "Amis")?;
            ctx.say_t(131, "You'll need to have completed$R;the prerequisites first:$R;$P- Defeated the Yellow Storm of Ruin$R;$P- Cleared the Tiny & Kanpani quest$R;$P- Cleared the Flying Workshop quest$R;", "Amis")?;
            ctx.say_t(131, "If you've done all that,$R;then you're ready to begin$R;the Divine Artifact quest chain.$R;$PTalk to Sharon at the Ancient Arc Lobby$R;to start the journey!$R;", "Amis")?;
            return ctx.navigate(0, 0);
        }
        if graduated {
            ctx.say_t(131, "Welcome back, adventurer!$R;$RCongratulations on graduating!$R;$PNow it's time for your first$R;real assignment!$R;", "Amis")?;
            ctx.say_t(131, "Go talk to Dark Feather$R;at the East Drawbridge.$R;$PShe has a task for you!$R;", "Amis")?;
            if ctx.select("Ready to begin?", "", &["I'll go right away!", "Send me to the Sky Garden"]).await? == 2 {
                return ctx.warp(20081002, 13, 20);
            }
            ctx.pc_mut(|pc| pc.c_int["Tutorial_SubStep"] = 1)?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(131, "Hello there!$R;$RI'm Teacher Amis!$R;It looks like you're still new$R;to this world.$R;", "Amis")?;
        ctx.say_t(131, "You should visit me at my$R;Sky Garden first!$R;$PThere's so much I need to teach you$R;before you're ready for the$R;adventures ahead!$R;", "Amis")?;
        match ctx.select("What would you like to do?", "", &["Send me to the Sky Garden", "I'll go on my own"]).await? {
            1 => {
                ctx.say_t(131, "Great! Let's go!$R;$PGood luck with your training!$R;", "Amis")?;
                ctx.warp(20081002, 13, 20)?;
            }
            2 => ctx.say_t(131, "Alright then!$R;$PWhen you're ready, come find me$R;at the Sky Garden!$R;", "Amis")?,
            _ => {}
        }
        Ok(())
    })
}

// ---- Uptown: Apprentice Blacksmith Arus (11000510) -----------------------------------------------------------------

const ARUS: &str = "Apprentice Blacksmith Arus";
/// The c_int key holding the material Arus asks for (1-8, 0 = not asked yet).
const ARUS_REQUEST: &str = "LV35_Clothes_01";
const SHORT_ON_MATERIALS: &str = "Ahh... what should I do?$R;Still short on materials...$R;";
const THANKS: &str = "Really? Are you sure?$R;You won't change your mind, will you?$R;$RI'm so grateful!$R;$PIf you ever come to 'Iansaus',$R;be sure to drop by my shop!$R;It's small, but we have everything...$R;$RI'll keep it running until then... heh!$R;";
/// The cursed Lv85 job armors that start the curse talk.
const CURSED_ARMORS: [u32; 24] = [
    60002951, 60101351, 60101451, 60101551, 60101651, 60101751, 60101851, 60101951, 60102051, 60102151, 60102251,
    60102351, 60102451, 60102551, 60102651, 60102751, 60102851, 60102951, 60103051, 60103151, 60103251, 60103351,
    60103451, 60103551,
];

/// What Arus needs, the line when it is missing and the line when it is handed over.
type ArusRequest = (&'static [(u32, u16)], &'static str, &'static str);

/// The material request `n`.
fn arus_request(n: i32) -> Option<ArusRequest> {
    Some(match n {
        1 => (&[(10015600, 10)], "Without 10 'Iron Blocks'...$R;I'm... I'm... done for...$R;", "Handed over the 'Iron Blocks'.$R;"),
        2 => (&[(10014650, 10)], "Without 10 'Hard Stones'...$R;I'm... I'm... done for...$R;", "Handed over the 'Hard Stones'.$R;"),
        3 => (&[(10016300, 10)], "Without 10 'Wood'...$R;I'm... I'm... done for...$R;", "Handed over the 'Wood'.$R;"),
        4 => (&[(10016605, 170)], "Without 170 'Branches'...$R;I'm... I'm... done for...$R;", "Handed over the 'Branches'.$R;"),
        5 => (&[(10006600, 40)], "Without 40 'Bones'...$R;I'm... I'm... done for...$R;", "Handed over the 'Bones'.$R;"),
        6 => (&[(10014600, 40)], "Without 40 'Stones'...$R;I'm... I'm... done for...$R;", "Handed over the 'Stones'.$R;"),
        7 => (
            &[(10011201, 1), (10011203, 1), (10011205, 1), (10011207, 1)],
            "Without one each of Fire/Water/Earth/Wind$R;'Summon Stones'...$R;I'm... I'm... done for...$R;",
            "Handed over the Fire/Water/Earth/Wind$R;'Summon Stones'.$R;",
        ),
        8 => (
            &[(10011209, 1), (10011210, 1)],
            "Without one each of Light/Dark$R;'Summon Stones'...$R;I'm... I'm... done for...$R;",
            "Handed over the Light/Dark$R;'Summon Stones'.$R;",
        ),
        _ => return None,
    })
}

/// Apprentice Blacksmith Arus (11000510), Uptown (map 10023000): the Lv35 clothes material request, the Lv85 cursed
/// armor talk, the Aion City search for him, and his armor shops.
pub const APPRENTICE_BLACKSMITH_ARUS: EventDef =
    event_def(11000510, "Script.M10023000.S11000510", EventKind::Npc, apprentice_blacksmith_arus);

fn apprentice_blacksmith_arus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (request_done, search_started, found, lv85_done, final_talk, lv85_started, talked) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Lv35Clothes01::ArusRequestDone),
                c.test_flag(AYEFlags::SearchArusStarted),
                c.test_flag(AYEFlags::FoundArus),
                c.test_flag(Lv85Clothes::QuestDone),
                c.test_flag(Lv85Clothes::FinalTalk),
                c.test_flag(Lv85Clothes::QuestStarted),
                c.test_flag(Lv85Clothes::TalkedToArus),
            )
        })?;
        if lv85_done {
            if !final_talk {
                ctx.say_t(131, "Ah, did the curse on the armor get lifted?$R;Glad to hear that...$R;$PI'm scared of curses and ghosts$R;I'm a pathetic guy, but$R;I thought about what I could do.$R;$PI made a few things that might match$R;the armor from earlier.$R;$RIf you don't mind, take a look.$R;", ARUS)?;
            } else {
                ctx.say_t(131, "Ah, what should I do...$RShort on materials again...$R;$PI feel that way...$R;", ARUS)?;
            }
            let shop = match ctx
                .select("What would you like?", "", &[
                    "Iron Armor",
                    "Buy men's pants",
                    "Buy men's shoes",
                    "Buy women's shoes",
                    "Nothing",
                ])
                .await?
            {
                1 => 61,
                2 => 262,
                3 => 263,
                4 => 264,
                _ => return Ok(()),
            };
            return ctx.open_shop_buy(shop).await;
        }
        if request_done && lv85_started && !talked {
            let mut cursed = false;
            for id in CURSED_ARMORS {
                cursed |= ctx.count_item(id)? > 0;
            }
            if cursed {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Lv85Clothes::TalkedToArus, true))?;
                return ctx.say_t(131, "Wha... you can't be serious?!$R;That armor you have!!!$R;$P......$R;$PAh, you've gotten your hands on$R;something terrible.$R;$RIt's all over now...$R;$P...Well.$R;$RIt's not like there's no way$R;to break the curse...$R;$PHuh, you want to break the curse?$R;$POh, me...$R;Curses, ghosts...$R;I can't deal with that stuff...$R;$RYou know, it's scary...$R;$PAh, but my girlfriend$R;could probably break the curse.$R;$R...She's stronger than me.$R;$PIf you really want to break the curse$R;ask her.$R;$RShe's living in the lower district$R;of Iron City right now.$R;The house with the blue roof.$R;$P*sigh*...$R;I'm so pathetic...$R;", ARUS);
            }
        }
        if search_started && !found {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::FoundArus, true))?;
            return ctx.say(131, "What! Mom?!$R;$POkay...$R;$RPlease tell her, once I've gathered all the materials$R;I'll head back, alright?$R;$P*sigh*... I don't want to go back yet$R;$PHonestly, mom doesn't get along with my girlfriend$R;$RJust thinking about going back to break up their fights again...$R;$P*sigh*... what should I do$R;neither way works$R;");
        }
        if !request_done {
            return arus_material_request(ctx);
        }
        if talked {
            ctx.say_t(131, "My girlfriend is living in$R;the lower district of Iron City.$R;", ARUS)?;
        } else {
            ctx.say_t(131, "Ahh... what should I do...$R;$RStill short on materials...$R;", ARUS)?;
        }
        if ctx.select("What would you like to buy?", "", &["Iron Armor", "Nothing"]).await? == 1 {
            ctx.open_shop_buy(61).await?;
        }
        Ok(())
    })
}

/// Arus picks a material on the first talk (by level) and takes it on a later one.
fn arus_material_request(ctx: &mut ScriptCtx) -> ScriptResult {
    let asked = ctx.pc_mut(|pc| pc.c_int[ARUS_REQUEST])?;
    if asked == 0 {
        let low = ctx.pc_mut(|pc| pc.level() < 20)?;
        ctx.say_t(131, SHORT_ON_MATERIALS, ARUS)?;
        let pick = if low { ctx.random(1, 5)? } else { ctx.random(7, 7)? };
        ctx.pc_mut(|pc| pc.c_int[ARUS_REQUEST] = pick)?;
        if let Some((_, missing, _)) = arus_request(pick) {
            ctx.say_t(131, missing, ARUS)?;
        }
        return Ok(());
    }
    let Some((needs, missing, handed)) = arus_request(asked) else { return Ok(()) };
    let mut enough = true;
    for &(id, n) in needs {
        enough &= ctx.count_item(id)? >= i32::from(n);
    }
    if !enough {
        return ctx.say_t(131, missing, ARUS);
    }
    ctx.play_sound(2040, false, 100, 50)?;
    for &(id, n) in needs {
        ctx.take_item(id, n)?;
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Lv35Clothes01::ArusRequestDone, true))?;
    ctx.say_npc_t(0, 0, handed, " ")?;
    ctx.say_t(131, THANKS, ARUS)
}

// ---- Uptown: Backpack Merchant Traveling (11000616, 11000617) ------------------------------------------------------

/// Backpack Merchant Traveling (11000616), Uptown (map 10023000): no dialog.
pub const BACKPACK_MERCHANT_WEST: EventDef = event_def(11000616, "Script.M10023000.S11000616", EventKind::Npc, silent);

/// Backpack Merchant Traveling (11000617), Uptown (map 10023000): no dialog.
pub const BACKPACK_MERCHANT_EAST: EventDef = event_def(11000617, "Script.M10023000.S11000617", EventKind::Npc, silent);

// ---- Uptown: Ballerina (11000511) ----------------------------------------------------------------------------------

/// Ballerina (11000511), Uptown (map 10023000): records the meeting for the Norton Ballerina quest, without dialog.
pub const BALLERINA: EventDef = event_def(11000511, "Script.M10023000.S11000511", EventKind::Npc, ballerina);

fn ballerina(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.pc_mut(|pc| pc.c_mask.set_flag(NDFlags::MetBallerinaInUptown, true)) })
}

pub static EVENTS: &[EventDef] = &[
    DYEING_GIRL,
    TAILOR_AUNTIE,
    AMIS,
    APPRENTICE_BLACKSMITH_ARUS,
    BACKPACK_MERCHANT_WEST,
    BACKPACK_MERCHANT_EAST,
    BALLERINA,
];
