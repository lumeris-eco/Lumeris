//! Agopolis Uptown: the tutorial almas Baruru and Bau, the Black Hain Hair Salon and idle townsfolk.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::PcGender;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Acropolisut_01, TutorialStep};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

const SUB_STEP: &str = "Tutorial_SubStep";
/// Once-keys for Bau's potions and stamp: a sub step reset by Amis does not give them again.
const BAU_POTIONS: &str = "Tutorial_BauPotions";
const BAU_STAMP: &str = "Tutorial_BauStamp";

// ---- Uptown: Baruru (18001907) -------------------------------------------------------------------------------------

const BARURU: &str = "Baruru";

/// Baruru (18001907), Uptown (map 10023000): the tutorial Sand Crawler hunt and its bat reward.
pub const BARURU_ALMA: EventDef = event_def(
    18001907,
    "Script.M10023000.S18001907",
    EventKind::Npc,
    baruru_alma,
);

fn baruru_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(TutorialStep::Step5Done),
                pc.c_int[SUB_STEP],
            )
        })?;
        if done {
            return ctx.say_t(
                131,
                "Hey! You did great out there!$R;$RThose Sand Crawlers won't bother$R;anyone anymore!$R;",
                BARURU,
            );
        }
        if sub >= 2 {
            ctx.say_t(
                131,
                "You did it!$R;$RThose Sand Crawlers are gone!$R;$PHere, take this as a reward!$R;",
                BARURU,
            )?;
            // gift: once per character, guarded by Step5Done set in the same step
            ctx.give_item(10063703, 1, 0, 0)?;
            ctx.say_npc_t(0, 0, "Received Baruru's Yan-cha Bat!$R;", " ")?;
            ctx.say_t(
                131,
                "Now go report to Teacher Amis$R;at the Sky Garden!$R;",
                BARURU,
            )?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(TutorialStep::Step5Done, true);
                pc.c_int[SUB_STEP] = 0;
            })?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(
            131,
            "Hey there!$R;$RI'm Baruru!$R;$PTeacher Amis sent you?$R;$RGreat, I need your help!$R;",
            BARURU,
        )?;
        ctx.say_t(
            131,
            "The Sand Crawlers at Utena Lake$R;have been causing problems.$R;$RCan you go defeat 10 of them?$R;",
            BARURU,
        )?;
        if ctx
            .select(
                "Accept the request?",
                "",
                &["Let's go!", "I need to prepare first"],
            )
            .await?
            == 1
        {
            ctx.say_t(131, "Awesome!$R;$RUtena Lake is south of here.$R;$PBe careful - they're strong!$R;$PDefeat 10 Sand Crawlers and$R;come back to me!$R;", BARURU)?;
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
            ctx.navigate(0, 0)
        } else {
            ctx.say_t(
                131,
                "No problem!$R;$RCome back when you're ready!$R;",
                BARURU,
            )
        }
    })
}

// ---- Uptown: Bau (18001787) ----------------------------------------------------------------------------------------

const BAU: &str = "Bau";

/// Bau (18001787), Uptown (map 10023000): the tutorial Milk Pitcher errand, its potions and the Bau Stamp.
pub const BAU_ALMA: EventDef = event_def(
    18001787,
    "Script.M10023000.S18001787",
    EventKind::Npc,
    bau_alma,
);

fn bau_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(TutorialStep::Step2Done),
                pc.c_int[SUB_STEP],
            )
        })?;
        if done {
            return ctx.say_t(
                131,
                "Thanks again for your help!$R;$RThe milk was delicious!$R;",
                BAU,
            );
        }
        if sub >= 3 {
            ctx.say_t(
                131,
                "You got everything?$R;$RGreat! Go report to Moo-Moo$R;and then Teacher Amis!$R;",
                BAU,
            )?;
            return ctx.navigate(0, 0);
        }
        if sub >= 2 {
            if ctx.count_item(10001351)? >= 1 {
                ctx.say_t(131, "Oh, you got the milk!$R;$RAnd you defeated the Milk Pitchers?$R;$PThank you so much!$R;$PHere, take this stamp!$R;", BAU)?;
                // security: the stamp comes once per character; a sub step reset by Amis does not repeat it
                let first = ctx.pc_mut(|pc| {
                    let first = pc.c_int[BAU_STAMP] == 0;
                    pc.c_int[BAU_STAMP] = 1;
                    first
                })?;
                if first {
                    // gift: once per character, guarded by Tutorial_BauStamp set just above
                    ctx.give_item(10063701, 1, 0, 0)?;
                    ctx.say_npc_t(0, 0, "Received Bau Stamp!$R;", " ")?;
                }
                ctx.say_t(
                    131,
                    "Now go talk to the Airship Craftsman$R;in Uptown, then report to$R;Teacher Amis!$R;",
                    BAU,
                )?;
                ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 3)?;
                return ctx.navigate(0, 0);
            }
            return ctx.say_t(131, "You still need to:$R;$P- Defeat Milk Pitchers x10$R;$P- Gather Milk x1$R;$RYou can find them in Akronia Forest!$R;", BAU);
        }
        ctx.say_t(
            131,
            "Hello!$R;$RI'm Bau!$R;$PMoo-Moo sent you?$R;$RThat's great!$R;",
            BAU,
        )?;
        ctx.say_t(131, "I need some help.$R;$RThe Milk Pitchers in Akronia Forest$R;are making a mess.$R;$PCan you defeat 10 of them$R;and bring me 1 Milk?$R;", BAU)?;
        if ctx
            .select("Accept the request?", "", &["Of course!", "Not right now"])
            .await?
            == 1
        {
            // security: the potions come once; a quest already accepted or finished during the menu gives nothing.
            // security: the potions come once per character; a sub step reset by Amis does not repeat them
            let (done, sub, given) = ctx.pc_mut(|pc| {
                let given = pc.c_int[BAU_POTIONS] != 0;
                let done = pc.c_mask.test_flag(TutorialStep::Step2Done);
                let sub = pc.c_int[SUB_STEP];
                if !done && sub < 2 {
                    pc.c_int[BAU_POTIONS] = 1;
                }
                (done, sub, given)
            })?;
            if done || sub >= 2 {
                return Ok(());
            }
            ctx.say_t(131, "Thank you!$R;$RYou can find Milk Pitchers in$R;Akronia Forest.$R;$PDefeat 10 of them and gather$R;1 Milk, then come back!$R;", BAU)?;
            if !given {
                // gift: once per character, guarded by Tutorial_BauPotions set before the gifts
                ctx.give_item(10000103, 10, 0, 0)?;
                // gift: same once-guard as above
                ctx.give_item(10000102, 10, 0, 0)?;
                // gift: same once-guard as above
                ctx.give_item(10000108, 10, 0, 0)?;
                ctx.say_npc_t(
                    0,
                    0,
                    "Received HP Potions x10,$R;MP Potions x10, SP Potions x10!$R;",
                    " ",
                )?;
            }
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
            ctx.navigate(0, 0)
        } else {
            ctx.say_t(131, "No problem!$R;$RCome back when you're ready!$R;", BAU)
        }
    })
}

// ---- Uptown: Beryl, Beryl Maiden Supporters, Bulletin Board Circuit Machine -----------------------------------------

/// Beryl (13000071), Uptown (map 10023000): says nothing.
pub const BERYL: EventDef = event_def(
    13000071,
    "Script.M10023000.S13000071",
    EventKind::Npc,
    nothing,
);

/// Beryl Maiden Supporter (13000061), Uptown (map 10023000): says nothing.
pub const BERYL_SUPPORTER_A: EventDef = event_def(
    13000061,
    "Script.M10023000.S13000061",
    EventKind::Npc,
    nothing,
);

/// Beryl Maiden Supporter (13000076), Uptown (map 10023000): says nothing.
pub const BERYL_SUPPORTER_B: EventDef = event_def(
    13000076,
    "Script.M10023000.S13000076",
    EventKind::Npc,
    nothing,
);

// ---- Uptown: Black Hain Hair Salon (11000411) ----------------------------------------------------------------------

const STYLIST: u32 = 11000115;
const SALON: &str = "Black Hain Hair Salon";
const NIBELNOTH: &str = "Nibelnoth Hair Salon";
const CUT_COST: i64 = 3000;
const STYLE_COST: i64 = 10000;
const SALON_EFFECT: u32 = 4112;
/// The wig value for "no wig".
const NO_WIG: u16 = 255;
const COME_AGAIN: &str = "Oh?$R;Come back again!$R;";
const LATER: &str = "Alright then,$R;come back anytime if you want to change your hairstyle!$R;";
const SHORT_OF_GOLD: &str = "...$R;$PAww, too bad~$R;Looks like you don't have enough on you?$R;$RCome back another time.$R;";
const HERE_WE_GO: &str = "Alright, here we go!!$R;";

/// The first-visit hair colour gift: (item id, message), drawn 1 to 12.
const HAIR_COLORS: [(u32, &str); 12] = [
    (10031301, "'Hair Color: Cherry Red'$R;obtained!$R;"),
    (10031302, "'Hair Color: Jade Purple'$R;obtained!$R;"),
    (10031303, "'Hair Color: Blue'$R;obtained!$R;"),
    (10031304, "'Hair Color: Ice Blue'$R;obtained!$R;"),
    (10031305, "'Hair Color: Green'$R;obtained!$R;"),
    (10031306, "'Hair Color: Light Green'$R;obtained!$R;"),
    (10031307, "'Hair Color: Candy Yellow'$R;obtained!$R;"),
    (10031308, "'Hair Color: Orange'$R;obtained!$R;"),
    (10031309, "'Hair Color: Matte Black'$R;obtained!$R;"),
    (10031310, "'Hair Color: Dull Gray'$R;obtained!$R;"),
    (10031311, "'Hair Color: Silver'$R;obtained!$R;"),
    (10031312, "'Hair Color: Moist Silver'$R;obtained!$R;"),
];

/// Styling menus by current male hair style: (styles that match, menu options, resulting style per option). The
/// option after the last style is "Forget it".
const STYLE_MENUS: [(&[u16], &[&str], &[u16]); 7] = [
    (
        &[0],
        &[
            "Make it cool",
            "Make it fresh",
            "Make it understated",
            "Forget it",
        ],
        &[2, 5, 8],
    ),
    (
        &[1, 20],
        &["Make it wild", "Make it cool and slick", "Forget it"],
        &[6, 3],
    ),
    (
        &[2],
        &[
            "Make it natural",
            "Make it fresh",
            "Make it understated",
            "Forget it",
        ],
        &[1, 5, 8],
    ),
    (
        &[3],
        &["Make it natural", "Make it wild", "Forget it"],
        &[1, 6],
    ),
    (
        &[5, 8],
        &[
            "Make it natural",
            "Make it cool",
            "Make it understated",
            "Forget it",
        ],
        &[1, 2, 8],
    ),
    (
        &[6],
        &["Make it natural", "Make it cool and slick", "Forget it"],
        &[1, 3],
    ),
    (
        &[13, 14, 15, 16, 21, 22],
        &[
            "Make it wild",
            "Make it cool and slick",
            "Make it natural",
            "Forget it",
        ],
        &[6, 3, 1],
    ),
];

/// Black Hain Hair Salon (11000411), Uptown (map 10023000): hair ticket styling, paid cuts and styling for men, and
/// a hair colour gift on the first visit.
pub const BLACK_HAIN_HAIR_SALON: EventDef = event_def(
    11000411,
    "Script.M10023000.S11000411",
    EventKind::Npc,
    black_hain_hair_salon,
);

fn black_hain_hair_salon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let tickets = ctx.get_hair_list()?;
        let (gender, marionette, talked) = ctx.pc_mut(|pc| {
            (
                pc.gender,
                pc.marionette.is_some(),
                pc.c_mask.test_flag(Acropolisut_01::TalkedToHairSalon),
            )
        })?;
        if gender == PcGender::Female {
            return ctx.say_npc_t(
                STYLIST,
                131,
                "Sorry,$R;I'm not really into girls...$R;Please find another hair salon!",
                SALON,
            );
        }
        if marionette {
            return ctx.say_npc_t(
                STYLIST,
                131,
                "Please release your marionette first,$R;then come back and see me!$R;",
                SALON,
            );
        }
        if !talked {
            return first_visit(ctx);
        }
        ctx.say_t(131, "Oh! Hello there.$R;Welcome to Black Hain Hair Salon!$R;$RHere you can$R;change to whatever hairstyle you like.$R;$PReady to change your hairstyle?$R;", SALON)?;
        if tickets.is_empty() {
            return basic_menu(ctx).await;
        }
        ticket_styling(ctx, &tickets).await
    })
}

/// Styling with a hair ticket: pick the ticket, then one of its styles; the ticket is used up.
async fn ticket_styling(ctx: &mut ScriptCtx, tickets: &[u32]) -> ScriptResult {
    ctx.say_npc_t(STYLIST, 131, "Oh!$R;$RYou actually brought an introduction letter?$R;$PThis time...$R;looks like a real VIP has arrived!$R;$PMy hands are itching to$R;give you a wonderful hairstyle!$R;$PHow about it?$R;$RDo you want to use the introduction letter$R;to change your hairstyle?$R;", NIBELNOTH)?;
    let items = &gd().items.items;
    let mut names = vec!["Don't use"];
    names.extend(
        tickets
            .iter()
            .map(|&id| items.get(id).map_or("", |d| d.name.as_str())),
    );
    let selected = ctx
        .select("Which letter would you like to use?", "", &names)
        .await?;
    let Some(&ticket) = tickets
        .get(usize::from(selected).wrapping_sub(2))
        .filter(|_| selected > 1)
    else {
        return ctx.say_npc_t(STYLIST, 131, LATER, NIBELNOTH);
    };
    let held = ctx.count_item(ticket)? > 0;
    let styles: Vec<_> = gd()
        .items
        .hairs
        .hairs()
        .iter()
        .filter(|h| held && h.item_id == ticket && (h.gender == 0 || h.gender == 2))
        .collect();
    let labels: Vec<String> = styles
        .iter()
        .map(|h| format!("{},{}", h.hair_name, h.wig_name))
        .collect();
    let mut opts = vec!["Never mind"];
    opts.extend(labels.iter().map(String::as_str));
    let selected = ctx.select("Which style would you like?", "", &opts).await?;
    let Some(pick) = styles
        .get(usize::from(selected).wrapping_sub(2))
        .filter(|_| selected > 1)
    else {
        return ctx.say_npc_t(STYLIST, 131, LATER, NIBELNOTH);
    };
    // the first row with the same hair and wig names is the one applied
    let Some(hair) = styles
        .iter()
        .find(|h| h.hair_name == pick.hair_name && h.wig_name == pick.wig_name)
    else {
        return Ok(());
    };
    ctx.say(
        131,
        &format!(
            "Are you sure you want to change to this hairstyle?$R;Style: {}$R;Option: {}",
            hair.hair_name, hair.wig_name
        ),
    )?;
    match ctx.select("Change it?", "", &["Never mind", "Yes"]).await? {
        1 => ctx.say_npc_t(STYLIST, 131, LATER, NIBELNOTH),
        2 => {
            // security: the ticket is taken before the new look; a ticket dropped during the menus ends the event.
            ctx.take_item(hair.item_id, 1)?;
            ctx.say_npc_t(STYLIST, 131, "Let's get started!$R;", NIBELNOTH)?;
            ctx.show_effect(SALON_EFFECT)?;
            ctx.set_wig(if hair.hair_wig <= 0 {
                NO_WIG
            } else {
                hair.hair_wig as u16
            })?;
            ctx.set_hair_style(hair.hair_style as u16)?;
            complete(ctx)
        }
        _ => Ok(()),
    }
}

/// The plain menu for a PC without a hair ticket.
async fn basic_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select(
            "Want to change your hairstyle?",
            "",
            &["Change it", "Never mind"],
        )
        .await?
    {
        1 => {
            let (style, gender) = ctx.pc_mut(|pc| (pc.hair_style(), pc.gender))?;
            if style == 10 {
                return ctx.say_npc_t(STYLIST, 131, "Aww, what a shame!$R;$RYour hair is hidden under that hat,$R;come back when you take it off!$R;", SALON);
            }
            if gender == PcGender::Male {
                return male_menu(ctx).await;
            }
            Ok(())
        }
        2 => ctx.say_npc_t(11000411, 131, LATER, SALON),
        _ => Ok(()),
    }
}

fn complete(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        11000411,
        131,
        "All done!$R;$ROh!!$R;Looking great!! It really suits you!$R;Please come again!$R;",
        SALON,
    )
}

/// Takes `cost` gold when the PC holds it; false (nothing taken) otherwise.
fn pay(ctx: &mut ScriptCtx, cost: i64) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| {
        if pc.gold() < cost {
            return false;
        }
        pc.set_gold(pc.gold() - cost);
        true
    })
}

/// Pays `cost`, then sets the new style with no wig. A PC short of gold hears the "not enough" line instead.
fn restyle(ctx: &mut ScriptCtx, cost: i64, style: u16) -> ScriptResult {
    // security: the gold is checked and taken in one step after the last menu, so a PC who spent it meanwhile
    // gets no free restyle.
    if !pay(ctx, cost)? {
        return ctx.say_t(131, SHORT_OF_GOLD, SALON);
    }
    ctx.say_npc_t(STYLIST, 131, HERE_WE_GO, SALON)?;
    ctx.show_effect(SALON_EFFECT)?;
    ctx.set_wig(NO_WIG)?;
    ctx.set_hair_style(style)?;
    complete(ctx)
}

/// The first visit: marks it and gives a random hair colour.
fn first_visit(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Oh, hello!$R;Welcome to 'Nibelung Hair Salon'.$R;$RHere you can get your favorite hairstyle.$R;$PWell then, want to give it a try?$R;", NIBELNOTH)?;
    ctx.say_t(131, "...?$R;$PWow!!$R;$RLooks like this is your first visit, isn't it?$R;$PHere, let me give you a friendship gift,$R;it's really pretty!$R;", NIBELNOTH)?;
    let gift = ctx.random(1, 12)?;
    let (item, msg) = HAIR_COLORS[(gift - 1) as usize];
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by TalkedToHairSalon set in the same step
    ctx.give_item(item, 1, 0, 0)?;
    ctx.say_npc_t(0, 131, msg, " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToHairSalon, true))?;
    ctx.say_t(131, "That's called 'Hair Color',$R;an item that dyes your lovely hair$R;into an even more wonderful color!$R;$PIt's easy to use!$R;Just double-click the hair color.$R;$RBut once dyed, the color won't go back,$R;so be careful when you use it.$R;", NIBELNOTH)
}

/// The men's menu: cut or styling, by the current hair style.
async fn male_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    let style = ctx.pc_mut(|pc| pc.hair_style())?;
    match style {
        7 => {
            return ctx.say_npc_t(STYLIST, 131, "......$R;$POh dear!$R;$RYou don't have any hair!$R;$RCome back when it grows out!$R;", SALON);
        }
        4 => return buzz_cut_menu(ctx).await,
        11 | 12 => return stiff_hair_menu(ctx).await,
        _ => {}
    }
    ctx.say_t(
        131,
        "A cut?$R Or styling?$R;$RA cut costs 3,000 gold,$R styling$R costs 10,000 gold.$R;",
        SALON,
    )?;
    match ctx
        .select(
            "What'll it be?",
            "",
            &["Get a cut", "Get it styled", "Forget it"],
        )
        .await?
    {
        1 => cut_menu(ctx).await,
        2 => style_menu(ctx).await,
        3 => ctx.say_npc_t(STYLIST, 131, COME_AGAIN, SALON),
        _ => Ok(()),
    }
}

/// A cut: short styles become a buzz cut, longer ones a natural look.
async fn cut_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    let (gold, style) = ctx.pc_mut(|pc| (pc.gold(), pc.hair_style()))?;
    if gold < CUT_COST {
        return ctx.say_t(131, SHORT_OF_GOLD, SALON);
    }
    match style {
        0 | 2 | 5 | 8 => {
            ctx.say_npc_t(STYLIST, 131, "Going for a cut?$R;$RIt'll end up as a buzz cut,$R;$Pno other style possible.$R;Is that okay with you?$R;", SALON)?;
            match ctx
                .select("What'll it be?", "", &["Cut it", "Forget it"])
                .await?
            {
                1 => restyle(ctx, CUT_COST, 4),
                2 => {
                    ctx.say_npc_t(STYLIST, 131, "Want to get it styled instead?$R;", SALON)?;
                    match ctx
                        .select("What'll it be?", "", &["Style it", "Forget it"])
                        .await?
                    {
                        1 => style_menu(ctx).await,
                        2 => ctx.say_npc_t(STYLIST, 131, COME_AGAIN, SALON),
                        _ => Ok(()),
                    }
                }
                _ => Ok(()),
            }
        }
        1 | 3 | 6 | 13 | 14 | 15 | 16 | 20 | 21 | 22 => {
            ctx.say_npc_t(
                STYLIST,
                131,
                "Got it, a cut, right?$R;I'll give you a natural look.$R;",
                SALON,
            )?;
            match ctx
                .select("What'll it be?", "", &["Cut it", "Forget it"])
                .await?
            {
                1 => restyle(ctx, CUT_COST, 0),
                2 => ctx.say_npc_t(STYLIST, 131, COME_AGAIN, SALON),
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

/// A buzz cut can only be shaved bald with clippers.
async fn buzz_cut_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        STYLIST,
        131,
        "Your hair's too short to style.$R;$RAll I can do is cut it. Okay?$R;",
        SALON,
    )?;
    match ctx
        .select("What'll it be?", "", &["Cut it", "Forget it"])
        .await?
    {
        1 => {
            ctx.say_npc_t(STYLIST, 131, "Are you really sure?$R;", SALON)?;
            match ctx
                .select("What'll it be?", "", &["Cut it", "Forget it"])
                .await?
            {
                1 => {
                    if !pay(ctx, CUT_COST)? {
                        return ctx.say_t(131, SHORT_OF_GOLD, SALON);
                    }
                    ctx.say_npc_t(STYLIST, 131, "......$R;$P...alright then.$R;$RScissors won't work on your hair,$R;so I'll use these clippers......$R;$PHere we go~!$R;", SALON)?;
                    ctx.show_effect(SALON_EFFECT)?;
                    ctx.set_wig(NO_WIG)?;
                    ctx.set_hair_style(7)?;
                    complete(ctx)
                }
                2 => ctx.say_npc_t(STYLIST, 131, COME_AGAIN, SALON),
                _ => Ok(()),
            }
        }
        2 => ctx.say_npc_t(
            STYLIST,
            131,
            "Alright then,$R;come back when your hair grows out!$R;",
            SALON,
        ),
        _ => Ok(()),
    }
}

/// Stiff hair is shaved off for free.
async fn stiff_hair_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(STYLIST, 131, "Hmm, your hair's nice and all,$R;but it's really stiff.$R;$RWe'd have to shave it all off, that okay?$R;", SALON)?;
    if ctx
        .select("Shave it all off?", "", &["Forget it", "Go ahead"])
        .await?
        == 2
    {
        ctx.show_effect(SALON_EFFECT)?;
        ctx.set_wig(NO_WIG)?;
        ctx.set_hair_style(7)?;
        ctx.say_npc_t(STYLIST, 131, "All done!$R;", SALON)?;
    }
    Ok(())
}

/// Styling: the offered styles depend on the current one.
async fn style_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    {
        let (gold, style) = ctx.pc_mut(|pc| (pc.gold(), pc.hair_style()))?;
        if gold < STYLE_COST {
            return ctx.say_t(131, SHORT_OF_GOLD, SALON);
        }
        ctx.say_npc_t(STYLIST, 131, "Got it, you want it styled, right?$R;", SALON)?;
        let Some(&(_, opts, results)) = STYLE_MENUS.iter().find(|m| m.0.contains(&style)) else {
            return Ok(());
        };
        let n = usize::from(ctx.select("How would you like it?", "", opts).await?);
        if let Some(&to) = results.get(n.wrapping_sub(1)) {
            restyle(ctx, STYLE_COST, to)
        } else if n == opts.len() {
            ctx.say_npc_t(STYLIST, 131, COME_AGAIN, SALON)
        } else {
            Ok(())
        }
    }
}

// ---- Uptown: Bulletin Board Circuit Machine (18000151) -------------------------------------------------------------

/// Bulletin Board Circuit Machine (18000151), Uptown (map 10023000): says nothing.
pub const BULLETIN_CIRCUIT_MACHINE: EventDef = event_def(
    18000151,
    "Script.M10023000.S18000151",
    EventKind::Npc,
    nothing,
);

pub static EVENTS: &[EventDef] = &[
    BARURU_ALMA,
    BAU_ALMA,
    BERYL,
    BERYL_SUPPORTER_A,
    BERYL_SUPPORTER_B,
    BLACK_HAIN_HAIR_SALON,
    BULLETIN_CIRCUIT_MACHINE,
];
