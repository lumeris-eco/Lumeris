//! Agopolis Uptown: the Nibelnoth Hair Salon, the request board and idle townsfolk.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Acropolisut_01, Sinker};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Uptown: Nibelnoth Hair Salon (11000115) -----------------------------------------------------------------------

const SALON: &str = "Nibelnoth Hair Salon";
const CUT_COST: i64 = 3000;
const STYLE_COST: i64 = 10000;
const SALON_EFFECT: u32 = 4112;
/// The wig value for "no wig".
const NO_WIG: u16 = 255;
const LATER: &str = "All right,$R;if you ever want to change your hairstyle, come back any time!$R;";
const COME_AGAIN: &str = "Oh well,$R;come back any time!$R;";
const HERE_WE_GO: &str = "All right, here we go!$R;";
const SHORT_OF_GOLD: &str =
    "...$R;$PAww, what a pity~$R;Looks like you don't have enough on you, huh?$R;$RCome back another time.$R;";

/// The first-visit hair colour gift: (item id, message), drawn 1 to 12.
const HAIR_COLORS: [(u32, &str); 12] = [
    (10031301, "Got 'Hair Color: Cherry Red'!$R;"),
    (10031302, "Got 'Hair Color: Jade Purple'!$R;"),
    (10031303, "Got 'Hair Color: Blue'!$R;"),
    (10031304, "Got 'Hair Color: Ice Blue'!$R;"),
    (10031305, "Got 'Hair Color: Green'!$R;"),
    (10031306, "Got 'Hair Color: Light Green'!$R;"),
    (10031307, "Got 'Hair Color: Candy Yellow'!$R;"),
    (10031308, "Got 'Hair Color: Orange'!$R;"),
    (10031309, "Got 'Hair Color: Matte Black'!$R;"),
    (10031310, "Got 'Hair Color: Dull Gray'!$R;"),
    (10031311, "Got 'Hair Color: Silver'!$R;"),
    (10031312, "Got 'Hair Color: Moist Silver'!$R;"),
];

const LAYERED: (&str, u16) = ("Lighten it overall", 1);
const STRAIGHT: (&str, u16) = ("Straight perm", 2);
const OUTWARD: (&str, u16) = ("Outward-curl perm", 3);
const INWARD: (&str, u16) = ("Inward-curl perm", 4);
const SEMI_LONG: (&str, u16) = ("Trim it to shoulder length", 7);
const NATURAL: (&str, u16) = ("Something a bit more grown-up", 8);
const ANTIQUE: (&str, u16) = ("Bangs cut straight across", 9);

/// The women's styling menu for a current hair style: (option, resulting style); "Never mind" follows the last one.
fn style_options(style: u16) -> &'static [(&'static str, u16)] {
    match style {
        1 => &[SEMI_LONG, ANTIQUE],
        2 => &[INWARD, OUTWARD, NATURAL],
        3 => &[STRAIGHT, INWARD, NATURAL],
        4 => &[STRAIGHT, OUTWARD, NATURAL],
        7 => &[LAYERED, ANTIQUE],
        8 => &[STRAIGHT, INWARD, OUTWARD],
        9 => &[SEMI_LONG, LAYERED],
        5 | 6 | 17 | 19..=25 | 27.. => &[STRAIGHT, INWARD, OUTWARD, NATURAL],
        _ => &[],
    }
}

/// Nibelnoth Hair Salon (11000115), Uptown (map 10023000): hair ticket styling, paid cuts and styling for women,
/// and a hair colour gift on the first visit.
pub const NIBELNOTH_HAIR_SALON: EventDef = event_def(
    11000115,
    "Script.M10023000.S11000115",
    EventKind::Npc,
    nibelnoth_hair_salon,
);

fn nibelnoth_hair_salon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let tickets = ctx.get_hair_list()?;
        let (gender, marionette, talked) = ctx.pc_mut(|pc| {
            (pc.gender, pc.marionette.is_some(), pc.c_mask.test_flag(Acropolisut_01::TalkedToHairSalon))
        })?;
        if gender == PcGender::Male {
            return ctx.say_t(
                131,
                "Sorry,$R;I'm not interested in guys...$R;Please find another hair salon!",
                SALON,
            );
        }
        if !talked {
            return first_visit(ctx);
        }
        if marionette {
            return ctx.say_t(131, "Please dispel the marionette first,$R;then come find me again!$R;", SALON);
        }
        ctx.say_t(131, "Oh! Hello.$R;Welcome to the Nibelnoth Hair Salon!$R;$RHere you can$R;change to whatever hairstyle you like.$R;$PReady to change your hairstyle?$R;", SALON)?;
        if tickets.is_empty() {
            return basic_menu(ctx).await;
        }
        ticket_styling(ctx, &tickets).await
    })
}

/// Styling with a hair ticket: pick the ticket, then one of its styles; the ticket is used up.
async fn ticket_styling(ctx: &mut ScriptCtx, tickets: &[u32]) -> ScriptResult {
    ctx.say_t(131, "Oh!$R;$RYou actually brought a referral letter?$R;$PThis time...$R;we've got a real VIP visiting!$R;$PMy body is telling me$R;I really want to give you a beautiful hairstyle!$R;$PHow about it?$R;$RWill you use the referral letter$R;to change your hairstyle?$R;", SALON)?;
    let items = &gd().items.items;
    let mut names = vec!["Don't use one"];
    names.extend(tickets.iter().map(|&id| items.get(id).map_or("", |d| d.name.as_str())));
    let selected = ctx.select("Which referral letter would you like to use?", "", &names).await?;
    if selected <= 1 {
        return ctx.say_t(131, LATER, SALON);
    }
    let Some(&ticket) = tickets.get(usize::from(selected) - 2) else {
        return Ok(());
    };
    let held = ctx.count_item(ticket)? > 0;
    let styles: Vec<_> = gd()
        .items
        .hairs
        .hairs()
        .iter()
        .filter(|h| held && h.item_id == ticket && (h.gender == 1 || h.gender == 2))
        .collect();
    let labels: Vec<String> = styles.iter().map(|h| format!("{},{}", h.hair_name, h.wig_name)).collect();
    let mut opts = vec!["Never mind"];
    opts.extend(labels.iter().map(String::as_str));
    let selected = ctx.select("Which hairstyle would you like?", "", &opts).await?;
    if selected <= 1 {
        return ctx.say_t(131, LATER, SALON);
    }
    let Some(pick) = styles.get(usize::from(selected) - 2) else {
        return Ok(());
    };
    // the first row with the same hair and wig names is the one applied
    let Some(hair) = styles.iter().find(|h| h.hair_name == pick.hair_name && h.wig_name == pick.wig_name) else {
        return Ok(());
    };
    ctx.say(
        131,
        &format!("Are you sure you want this hairstyle?$R;Hairstyle: {}$R;Option: {}", hair.hair_name, hair.wig_name),
    )?;
    match ctx.select("Change it?", "", &["Never mind", "Yes"]).await? {
        1 => ctx.say_t(131, LATER, SALON),
        2 => {
            // security: the ticket is taken before the new look; a ticket dropped during the menus ends the event.
            ctx.take_item(hair.item_id, 1)?;
            ctx.say_t(131, "Let's get started!$R;", SALON)?;
            ctx.show_effect(SALON_EFFECT)?;
            ctx.set_wig(if hair.hair_wig <= 0 { NO_WIG } else { hair.hair_wig as u16 })?;
            ctx.set_hair_style(hair.hair_style as u16)?;
            complete(ctx)
        }
        _ => Ok(()),
    }
}

fn complete(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "All done!$R;$ROh!!$R;Looks great!! It really suits you!$R;Please come visit again!!$R;",
        SALON,
    )
}

/// The first visit: marks it and gives a random hair colour.
fn first_visit(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Oh, hello!$R;Welcome to the 'Nibelungen Hair Salon'.$R;$RHere you can get the hairstyle you've always wanted.$R;$PSo, want to give it a try?$R;", SALON)?;
    ctx.say_t(131, "...?$R;$PWow!!$R;$RLooks like this is your first time here, isn't it?$R;$PHere, take a little gift to mark our friendship,$R;it's really lovely!$R;", SALON)?;
    let gift = ctx.random(1, 12)?;
    let (item, msg) = HAIR_COLORS[(gift - 1) as usize];
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by TalkedToHairSalon set in the same step
    ctx.give_item(item, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToHairSalon, true))?;
    ctx.say_npc_t(0, 131, msg, " ")?;
    ctx.say_t(131, "That's called 'Hair Color',$R;an item that takes your already-lovely hair$R;and dyes it into an even more wonderful shade!$R;$PUsing it is simple!$R;Just double-click the hair color.$R;$RBut once dyed, the color won't change back,$R;so be careful when you decide to use it.$R;", SALON)
}

/// The plain menu for a PC without a hair ticket.
async fn basic_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx.select("Want to change your hairstyle?", "", &["Yes, change it", "Never mind"]).await? {
        1 => {
            let (style, gender) = ctx.pc_mut(|pc| (pc.hair_style(), pc.gender))?;
            if style == 10 {
                return ctx.say_t(131, "Aw, what a shame!$R;$RYour hair is hidden under your hat,$R;come back once you take it off!$R;", SALON);
            }
            if gender == PcGender::Female {
                return female_menu(ctx).await;
            }
            Ok(())
        }
        2 => ctx.say_t(
            131,
            "All right,$R;whenever you feel like changing your hairstyle,$R;come back to see me again!$R;",
            SALON,
        ),
        _ => Ok(()),
    }
}

/// The women's menu: a cut or styling.
async fn female_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.hair_style())? == 14 {
        return ctx.say_t(131, "...$R;$POh no!$R;$RYour hair is too short,$R;I can't make any hairstyle out of it!$R;$RCome back when it grows out!$R;", SALON);
    }
    ctx.say_t(131, "Want a cut?$ROr a styling?$R;$RA cut costs 3000 gold,$Rstyling costs$R10000 gold.$R;", SALON)?;
    match ctx.select("What'll it be?", "", &["Get a cut", "Get it styled", "Never mind"]).await? {
        1 => cut_menu(ctx).await,
        2 => style_menu(ctx).await,
        3 => ctx.say_t(131, COME_AGAIN, SALON),
        _ => Ok(()),
    }
}

/// A cut: the result depends on the current length.
async fn cut_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    let (gold, style) = ctx.pc_mut(|pc| (pc.gold(), pc.hair_style()))?;
    if gold < CUT_COST {
        return ctx.say_t(131, SHORT_OF_GOLD, SALON);
    }
    let (msg, result) = match style {
        0 | 16 | 18 => (
            "Sure, a cut you say?$R;$RIt'll get pretty short though.$R;$PAfter that$R;you won't be able to switch$R;to other hairstyles easily.$R;Is that all right?$R;",
            14,
        ),
        1 | 7 | 9 | 17 => (
            "Sure, a cut you say?$R;$RIt'll get pretty short,$R;$Pso the styles you can do later$R;will be limited.$R;Is that all right?$R;",
            0,
        ),
        2..=6 | 8 | 19..=25 => (
            "The styles you can do later$R;will be limited,$R;is that all right?$R;",
            7,
        ),
        _ => return Ok(()),
    };
    ctx.say_t(131, msg, SALON)?;
    match ctx.select("What'll it be?", "", &["Get a cut", "Never mind"]).await? {
        1 => restyle(ctx, CUT_COST, result, true),
        2 => ctx.say_t(131, COME_AGAIN, SALON),
        _ => Ok(()),
    }
}

/// Styling: short hair can only be cut, longer hair picks a look from its menu.
async fn style_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    let (gold, style) = ctx.pc_mut(|pc| (pc.gold(), pc.hair_style()))?;
    if gold < STYLE_COST {
        return ctx.say_t(131, SHORT_OF_GOLD, SALON);
    }
    if matches!(style, 0 | 16 | 18) {
        ctx.say_t(131, "Your hair is too short,$Rso a cut is the only option.$R;$RIs that all right?$R;", SALON)?;
        match ctx.select("What'll it be?", "", &["Get a cut", "Never mind"]).await? {
            1 => return restyle(ctx, CUT_COST, 14, true),
            2 => return ctx.say_t(131, COME_AGAIN, SALON),
            _ => {}
        }
    }
    ctx.say_t(131, "What kind of look would you like?$R;$RIt'll be styled to suit$R;your current hair length, OK?$R;", SALON)?;
    match ctx.select("What'll it be?", "", &["Let me think", "Never mind"]).await? {
        1 => {
            let options = style_options(style);
            if options.is_empty() {
                return Ok(());
            }
            let mut labels: Vec<&str> = options.iter().map(|o| o.0).collect();
            labels.push("Never mind");
            let selected = usize::from(ctx.select("What'll it be?", "", &labels).await?);
            match options.get(selected.wrapping_sub(1)) {
                Some(&(_, result)) => restyle(ctx, STYLE_COST, result, false),
                None if selected == labels.len() => ctx.say_t(131, COME_AGAIN, SALON),
                None => Ok(()),
            }
        }
        2 => ctx.say_t(131, COME_AGAIN, SALON),
        _ => Ok(()),
    }
}

/// Takes `cost` gold when the PC holds it; false (nothing taken) otherwise.
fn pay(ctx: &mut ScriptCtx, cost: i64) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        if pc.gold() < cost {
            return false;
        }
        pc.set_gold(pc.gold() - cost);
        true
    })
}

/// Pays `cost`, then sets the new style with no wig. A cut sets the wig first, styling sets the style first.
fn restyle(ctx: &mut ScriptCtx, cost: i64, style: u16, wig_first: bool) -> ScriptResult {
    // security: the gold is checked and taken in one step after the last menu, so a PC who spent it meanwhile
    // gets no free restyle.
    if !pay(ctx, cost)? {
        return ctx.say_t(131, SHORT_OF_GOLD, SALON);
    }
    ctx.say_t(131, HERE_WE_GO, SALON)?;
    ctx.show_effect(SALON_EFFECT)?;
    if wig_first {
        ctx.set_wig(NO_WIG)?;
        ctx.set_hair_style(style)?;
    } else {
        ctx.set_hair_style(style)?;
        ctx.set_wig(NO_WIG)?;
    }
    complete(ctx)
}

// ---- Uptown: bulletin boards and townsfolk -------------------------------------------------------------------------

/// North Bulletin Board 1 (12001040), Uptown (map 10023000): nothing to read.
pub const NORTH_BOARD_1: EventDef = event_def(12001040, "Script.M10023000.S12001040", EventKind::Npc, nothing);

/// North Bulletin Board 2 (12001041), Uptown (map 10023000): nothing to read.
pub const NORTH_BOARD_2: EventDef = event_def(12001041, "Script.M10023000.S12001041", EventKind::Npc, nothing);

/// Peddler (13000028), Uptown (map 10023000): no dialog.
pub const PEDDLER: EventDef = event_def(13000028, "Script.M10023000.S13000028", EventKind::Npc, nothing);

/// Plain Man (11000072), Uptown (map 10023000): no dialog.
pub const PLAIN_MAN: EventDef = event_def(11000072, "Script.M10023000.S11000072", EventKind::Npc, nothing);

/// Pretentious Person (11000073), Uptown (map 10023000): no dialog.
pub const PRETENTIOUS_PERSON: EventDef = event_def(11000073, "Script.M10023000.S11000073", EventKind::Npc, nothing);

const NO_COMMISSIONS: &str = "\"There are no commissions registered right now.\"$R;";

/// Request Board (12002072), Uptown (map 10023000): points spellcasters above level 34 to Faist once.
pub const REQUEST_BOARD: EventDef = event_def(12002072, "Script.M10023000.S12002072", EventKind::Npc, request_board);

fn request_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (job, level, read) = ctx.pc_mut(|pc| (pc.job, pc.level(), pc.a_mask.test_flag(Sinker::ReadNoticeBoard)))?;
        let caster = [
            PcJob::WIZARD,
            PcJob::SORCERER,
            PcJob::SAGE,
            PcJob::SHAMAN,
            PcJob::ELEMENTER,
            PcJob::ENCHANTER,
            PcJob::VATES,
            PcJob::DRUID,
            PcJob::BARD,
            PcJob::WARLOCK,
            PcJob::GAMBLER,
            PcJob::NECROMANCER,
        ]
        .contains(&job);
        if !caster || level <= 34 || read {
            return ctx.say(131, NO_COMMISSIONS);
        }
        ctx.say(131, "\"A request to all crafters\"$R;")?;
        ctx.say(131, "Want to read this commission notice first?$R;")?;
        if ctx.select("Read it?", "", &["Read", "Don't read"]).await? == 1 {
            ctx.say(131, "This is a commission for crafters like you.$R;If you see this notice, please go to Faist.$R;$RClient: Farmer Guild Field Officer$R;")?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::ReadNoticeBoard, true))?;
        }
        Ok(())
    })
}

/// Rudi (13000154), Uptown (map 10023000): no dialog.
pub const RUDY: EventDef = event_def(13000154, "Script.M10023000.S13000154", EventKind::Npc, nothing);

/// Santa's Sleigh (13000015), Uptown (map 10023000): no dialog.
pub const SANTAS_SLEIGH: EventDef = event_def(13000015, "Script.M10023000.S13000015", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    NIBELNOTH_HAIR_SALON,
    NORTH_BOARD_1,
    NORTH_BOARD_2,
    PEDDLER,
    PLAIN_MAN,
    PRETENTIOUS_PERSON,
    REQUEST_BOARD,
    RUDY,
    SANTAS_SLEIGH,
];
