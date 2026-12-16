//! The dialog of Operation Land of War Songs, one constant per scene (`$R` = line break, `<name>` = the PC).

use crate::main_story::Page;

/// Step #1: the leader asks for help, up to the menu.
pub const LEADER_CALL: &[Page] = &[
    ("Resistance Leader", "Oh, there you are, brother!"),
    (
        "Resistance Leader",
        "I figured you'd be showing up about now.",
    ),
    (
        "Resistance Leader",
        "Listen up. Don't be shocked, okay?$RThe tunnel under Battleship Island......$RYes, the tunnel to the enemy base is finally open!",
    ),
    (
        "Resistance Leader",
        "Until now, their powerful defense network$Rand that strange barrier have crushed$Revery counteroffensive the Resistance tried......",
    ),
    ("Resistance Leader", "――But!"),
    (
        "Resistance Leader",
        "Now that the tunnel under Battleship Island is open,$Rour chance to strike back has finally come!",
    ),
    (
        "Resistance Leader",
        "――So, I want the ones here,$RTitus and R'lyeh,$Rand――",
    ),
    (
        "Resistance Leader",
        "<name>!$RI'd really like your help too.",
    ),
];

/// Step #1, after the menu: round up Belial, Marsha and Emil.
pub const LEADER_ROUNDUP: &[Page] = &[
    ("Resistance Leader", "Alright!$RI knew you'd say that!"),
    (
        "Resistance Leader",
        "I'd like to get right into$Rour plans from here on, but......$RAs you can see, the usual faces aren't here.",
    ),
    (
        "Resistance Leader",
        "Sorry to ask, but I want you to tell Belial, Marsha$Rand Emil to come back here.",
    ),
    (
        "Resistance Leader",
        "Belial should be in command under Battleship Island right now.",
    ),
    ("Resistance Leader", "And then......"),
    (
        "R'lyeh",
        "Marsha seems to be with the Acronia mercenaries and the knights.",
    ),
    (
        "R'lyeh",
        "She's probably on the West Acronia Plains in the Dominion World,$Rhelping gather the troops.",
    ),
    (
        "R'lyeh",
        "And Emil......$RLooks like he was still being made to work$Ras Dr. Stein's assistant, but......",
    ),
    ("R'lyeh", "......"),
    ("R'lyeh", "......Hey, Titus, did Emil$Rtell you anything?"),
    ("Titus", "......"),
    ("Titus", "You think I'd know anything about that guy?"),
    ("R'lyeh", "......U-um."),
    ("R'lyeh", "......"),
    (
        "R'lyeh",
        "......W-well! Anyway, about Emil,$RI'm sure Dr. Stein knows something.",
    ),
    (
        "Resistance Leader",
        "Sorry, but I'm counting on you$Rto round them up!",
    ),
];

/// Step #2: Dr. Stein mistakes the PC for Emil, up to the menu.
pub const STEIN_LATE: &[Page] = &[
    ("Dr. Stein", "......Hmmm."),
    ("Dr. Stein", "Late!$RYou're late, Emil, my boy!"),
];

/// Step #2, after the Emil & R'lyeh route.
pub const STEIN_ASSISTANT: &[Page] = &[(
    "Dr. Stein",
    "Oho, if it isn't my former assistant from the other day!$R......What business do you have with the genius Stein?",
)];

/// Step #2, after any other route.
pub const STEIN_STRANGER: &[Page] = &[(
    "Dr. Stein",
    "......What is it?$RWhat business do you have with the genius Stein?",
)];

/// Step #2, every route: Emil is out shopping.
pub const STEIN_AGREE: &[Page] = &[
    ("Dr. Stein", "......Right, I understand."),
    (
        "Dr. Stein",
        "If that's how it is, I suppose$RI can give Emil back to you.",
    ),
    (
        "Dr. Stein",
        "Only, I've sent Emil$Rout to buy ingredients$Rfor tonight's supper......",
    ),
    ("Dr. Stein", "He ought to be back$Rany time now......"),
    (
        "Dr. Stein",
        "......At this rate he won't make it back in time for dinner!",
    ),
    ("Dr. Stein", "Hnnngh......"),
    (
        "Dr. Stein",
        "I'll pass the word on to Emil myself,$Rso you go on and take care of your other business first.",
    ),
    (
        "Dr. Stein",
        "I'm sure by the time you come back here,$REmil will have returned too.",
    ),
];

/// Step #3, after the Belial route.
pub const BELIAL_OWN_ROUTE: &[Page] = &[
    ("Belial", "Hey, <name>!$RLong time no see!"),
    (
        "Belial",
        "Take a look at this underground passage!$RThe passage leading all the way to$Rthose DEM bastards' home base is finally connected!",
    ),
    (
        "Belial",
        "This is where we, the Resistance, launch our counterattack.$RNow, now we can finally hit them directly......!$RFor our fallen brethren, and to repay what they did to my big brother......",
    ),
    (
        "Belial",
        "......By the way, since then I've been$Rtracking that new-model DEM,$Rbut it hasn't shown itself at all since that day.",
    ),
    (
        "Belial",
        "There's no telling when they'll attack again.$RI'll keep investigating on my end, but you stay on guard too.",
    ),
    (
        "Belial",
        "......And if you came here,$Ryou must have some business with me, right? Let's hear i――",
    ),
];

/// Step #3, after any other route.
pub const BELIAL_OTHER_ROUTE: &[Page] = &[
    ("Belial", "Hey, <name>!"),
    ("Belial", "Take a look at this underground passage!"),
    (
        "Belial",
        "The passage leading all the way to$Rthose DEM bastards' home base is finally connected!",
    ),
    (
        "Belial",
        "This is where we, the Resistance, launch our counterattack.$RNow we can finally hit them directly......!$RFor our fallen brethren, and to repay what they did to my big brother......",
    ),
    (
        "Belial",
        "......And if you came here,$Ryou must have some business with me, right? Let's hear i――",
    ),
];

/// Step #3, every route: the interruptions, then the message.
pub const BELIAL_INTERRUPTED: &[Page] = &[
    ("Erst", "Mr. Belia~l!!"),
    ("Erst", "Mr. Belial."),
    (
        "Erst",
        "......This, um, this luggage...$Rshould I put it over there~?",
    ),
    ("Belial", "Yeah, there's fine."),
    ("Erst", "Got it~!"),
    ("Belial", "......"),
    ("Belial", "Sorry, we got interrupted.$RNow, your busine――"),
    ("Zweit", "Mr. Belia~l!!"),
    ("Zweit", "Mr. Belial"),
    ("Zweit", "......Um, could you sign this for me?"),
    ("Belial", "Yeah, sure."),
    ("Belial", "This good?"),
    ("Zweit", "Yes! Thank you very much!"),
    ("Belial", "......Sorry for all the interruptions."),
    ("Belial", "Now, your business――"),
    ("Dritt", "――Mr. Belial!!"),
    ("Belial", "......Tch.$RWhat is it this time!"),
    ("Dritt", "*pant, pant*......"),
    ("Dritt", "Th-th-this is bad!!"),
    ("Dritt", "I-i-i-inside, th-there's$Ra m-m-m-m-m......!!"),
    (
        "Belial",
        "Hey, calm down!$RI can't understand a word you're saying!",
    ),
    (
        "Belial",
        "That's it, take a deep breath.$RTry taking a deep breath!",
    ),
    ("Dritt", "R-r-r-roger thaaat!!!"),
    ("Dritt", "(Inhale, exhale.)"),
    ("Dritt", "(Inhale......, exhale......)"),
    ("Dritt", "Phew."),
    ("Belial", "......Calmed down?"),
    ("Dritt", "Yes, thanks to you......$R......"),
    ("Dritt", "......"),
    ("Dritt", "――Wait,"),
    ("Dritt", "This is no time to be calm!"),
    (
        "Dritt",
        "M-monsters are rampaging inside,$Rand we can't handle them...... so......!",
    ),
    ("Belial", "What!?"),
    ("Belial", "Say that sooner!!"),
    ("Belial", "......Lead the way!"),
    ("Dritt", "Y-yes siiiir!!"),
    ("Belial", "......Sorry for the wait."),
    ("Belial", "Now――"),
    ("Belial", "......"),
    ("Belial", "............"),
    ("Belial", ".................."),
    ("Belial", "Let's hear your busine――"),
    ("???", "――Mr. Be~lial~♪"),
    ("Belial", "......Dammit, what the hell is going on!"),
    ("Belial", "――!?"),
    ("???", "......"),
    ("Belial", "......Wh-what are you?"),
    ("???", "......"),
    ("Belial", "......"),
    ("???", "......"),
    ("Belial", "......"),
    ("???", "......"),
    ("Belial", "――!?"),
    ("Belial", "You suspicious creep!!"),
    ("???", "――!?"),
    ("Belial", "You're not getting away!"),
    ("Belial", "......"),
    ("Belial", "Go ahead, talk."),
    ("Belial", "......So that's what this is about. Got it."),
    (
        "Belial",
        "Once I've wrapped things up here,$RI'll head to Resistance HQ too.",
    ),
];

/// Step #5: Emil is still not back.
pub const STEIN_HUNGRY: &[Page] = &[
    ("Dr. Stein", "......Oho, so you've finally come back!"),
    ("Dr. Stein", "――Wait, what......$RIt's only you......"),
    (
        "Dr. Stein",
        "Emil hasn't come back from shopping yet!$RHonestly, and tonight is sukiyaki full of mushrooms......",
    ),
    (
        "Dr. Stein",
        "......Sigh, can't be helped.$RI'll tell Emil myself......",
    ),
    (
        "Dr. Stein",
        "Instead of dawdling around here,$Rshouldn't you be heading back to Resistance HQ?",
    ),
    (
        "Dr. Stein",
        "A good long while has passed since you left this town, you know.",
    ),
    ("Dr. Stein", "......Hmph."),
    ("Dr. Stein", "My stomach's growling......"),
    (
        "Dr. Stein",
        "......Sigh, never mind worrying about you, my supper......",
    ),
    ("Dr. Stein", "It's my own belly I'm worried about......"),
    ("Dr. Stein", "......I wish he'd hurry back."),
    ("Dr. Stein", "I'm starving already......"),
];

/// Step #6: the strategy meeting, up to the menu.
pub const MEETING: &[Page] = &[
    (
        "Resistance Leader",
        "Oh, you're back!$RGood work, you've been a big help.",
    ),
    ("Resistance Leader", "Hm?$R......Emil's not with you?"),
    (
        "Resistance Leader",
        "......I see.$RYou couldn't bring Emil......",
    ),
    ("Titus", "......"),
    ("Resistance Leader", "......"),
    (
        "Resistance Leader",
        "Well, if that's how it is, it can't be helped.$RLet's start the strategy meeting with just those of us here.",
    ),
    ("Resistance Leader", "Now then――"),
    (
        "R'lyeh",
        "Okay, from here on, I, the chief strategist,$Rwill explain the details of the operation♪",
    ),
    ("Resistance Leader", "――Ch-chief strategist!?"),
    ("Resistance Leader", "W......well, fine.$RIt's all yours."),
    ("R'lyeh", "Ahem, ahem."),
    (
        "R'lyeh",
        "――As you all know,$Runtil now the DEM home base was protected by a strange barrier,$Rand we in the Resistance couldn't lay a finger on it.",
    ),
    (
        "R'lyeh",
        "But things are different from back then.$RWe have the underground tunnel to the DEM base that the Resistance dug.",
    ),
    (
        "R'lyeh",
        "And, a joint creation of the genius R'lyeh-chan and Dr. Stein,$Rthe \"DEM Barrier Neutralizer\".",
    ),
    (
        "R'lyeh",
        "......It's already up and running,$Rand its effect has been proven on the DEM on the West Acronia Plains!$RAll that's left is the cooperation of the people of the Emil World.",
    ),
    ("R'lyeh", "......So here's the plan we came up with."),
    (
        "R'lyeh",
        "We activate the \"DEM Barrier Neutralizers\" that the Resistance covert unit$Rplanted in the DEM base in advance,$Rand weaken them all at once.",
    ),
    (
        "R'lyeh",
        "Next, the knights and mercenaries deployed on the West Acronia Plains,$Ralong with the Resistance, lure the enemy out with an all-out attack.",
    ),
    (
        "R'lyeh",
        "After that, we sneak into the now poorly defended base$Rthrough the underground passage.",
    ),
    ("R'lyeh", "And then we strike the DEM boss directly!"),
    ("R'lyeh", "I call it!"),
    ("R'lyeh", "――\"Operation Surprise Skink\"!!"),
    ("Belial", "......What a lame name."),
    ("Titus", "......"),
    (
        "Resistance Leader",
        "W......well, it's that kind of diversion operation.",
    ),
    (
        "Resistance Leader",
        "I'm thinking of having you all handle the most important part of it.$RAny objections?",
    ),
    (
        "Resistance Leader",
        "If there are too many people on this operation,$Rwe'll stand out too much and put them on guard instead.$RSo this big task needs a small, elite team.",
    ),
    (
        "Resistance Leader",
        "And the ones we picked for it$Rare you all――is how it is, but......",
    ),
    (
        "Resistance Leader",
        "......If you can't, you're free to sit this one out.$RYour own lives are on the line.",
    ),
    (
        "R'lyeh",
        "Of course I'm in.$RAfter all, I'm the one who came up with it.",
    ),
    ("Titus", "I have no objection either."),
    (
        "Marsha",
        "I'm going too.$RThis isn't just a problem for the Dominion race anymore.",
    ),
    ("Marsha", "......<name>,$Rwhat about you?"),
];

/// Step #6, after the menu: Emil arrives late, then the night falls.
pub const MEETING_END: &[Page] = &[
    ("Resistance Leader", "I knew you'd say that!"),
    (
        "Resistance Leader",
        "Then it's decided, we carry out the operation tomorrow――",
    ),
    (
        "Emil",
        "S...sorry!$RI'm late because of an errand for Dr. Stein!",
    ),
    (
        "Resistance Leader",
        "Ah, you're late.$RI'll explain the operation to Emil myself.",
    ),
    ("Resistance Leader", "For now, dismissed!"),
    ("Titus", "......Could you get out of my way?"),
    ("Emil", "S-......sorry."),
    ("Titus", "......$R............"),
    (
        "Titus",
        "For the sake of someone like this, my sister......",
    ),
    ("Emil", "Ah......"),
    ("Marsha", "Emil......"),
    (
        "",
        "――And that night.$R$RA time so peaceful it was hard to believe$Rthe final battle was near flowed by......",
    ),
];

/// Step #7.
pub const MARSHA_NIGHT: &[Page] = &[
    (
        "Marsha",
        "Tomorrow's finally the day......$RSomehow I'm too excited to fall asleep.",
    ),
    (
        "Marsha",
        "I just went with the flow and ended up here,$Rbut there's no turning back now!$RAnyway, this is no time to be going on$Rabout this race or that race!",
    ),
    (
        "Marsha",
        "Just you watch!$RI'll round them all up with the mercenary army I hired!",
    ),
    ("Marsha", "......"),
];

/// Step #8.
pub const RLYEH_NIGHT: &[Page] = &[
    ("R'lyeh", "The moon...... the moon is beautiful, isn't it."),
    (
        "R'lyeh",
        "If all goes well, everything will be over tomorrow.$RWho knows what's waiting for us......",
    ),
    ("R'lyeh", "Well, there's no use thinking about it."),
    (
        "R'lyeh",
        "Anyway, let's just think about both of us surviving♪",
    ),
    ("R'lyeh", "Haa.$RWhat a beautiful moon......"),
];

/// Step #9.
pub const BELIAL_NIGHT: &[Page] = &[
    ("Belial", "<name>, huh."),
    ("Belial", "......"),
    ("Belial", "It's finally here......"),
    (
        "Belial",
        "......$RWhen I think about tomorrow's battle, I just can't sleep......",
    ),
    (
        "Belial",
        "......I'm uneasy.$RThe old man's gone......$RAnd my big brother ended up like that.",
    ),
    (
        "Belial",
        "......$RCan someone like me really hold everyone together......$RThe more I think about it, the more uneasy I get......",
    ),
    (
        "Belial",
        "Ah...... sorry.$RI showed you a pretty weak side of me there.",
    ),
    (
        "Belial",
        "Strangely enough, having you listen to me,$R<name>, made me feel a lot lighter.$RI think I can sleep now.",
    ),
    (
        "Belial",
        "......Sorry.$RI made you listen to me talk about myself the whole time.$RI'm going to enjoy the night breeze here a little longer before I sleep.",
    ),
    ("Belial", "......"),
];

/// Step #10: Titus, then Emil.
pub const TITUS_NIGHT: &[Page] = &[
    ("Titus", "I can't forgive him...... Emil."),
    (
        "Titus",
        "I know he himself isn't to blame.$R......I know my sister, Tita, did it of her own free will.",
    ),
    (
        "Titus",
        "But holding on to these personal feelings,$Rgetting through the battles ahead will be hard.",
    ),
    (
        "Titus",
        "So I'll......$Rjust for now...... leave my feelings \"here\".",
    ),
    ("Emil", "Titus...... I......"),
    ("Titus", "Emil!"),
    ("Titus", "Sorry, ......don't say anything right now."),
    ("Titus", "Just think...... about what you can do now."),
    ("Emil", "Titus......"),
    ("Emil", "......"),
];

/// Step #11, up to the menu.
pub const TITUS_LATE: &[Page] = &[
    ("Titus", "......Oh, it's this late already?"),
    ("Titus", "<name>, Emil, you two$Rshould get some rest soon."),
];

/// Step #11, "Take a little more of a walk".
pub const TITUS_WALK: &[Page] = &[
    ("Titus", "......Don't overdo it."),
    ("Titus", "......The night breeze feels nice."),
];

/// Step #11, "Sleep".
pub const TITUS_SLEEP: &[Page] = &[(
    "Titus",
    "......Oh yes, I forgot to mention.$RTomorrow morning, first we gather$Rat Resistance HQ.$RDon't oversleep, okay?",
)];

/// Step #12: the morning send-off, up to the menu.
pub const MORNING: &[Page] = &[
    ("Resistance Leader", "Hey there, sleepyhead."),
    (
        "Resistance Leader",
        "......Looks like you slept like a log.$RHa ha, in that shape, this operation should be fine.",
    ),
    (
        "Belial",
        "You're something else,$Rwith a battle against the DEM waiting for us......",
    ),
    (
        "Belial",
        "But it's funny how, right now,$Rthat makes you feel so reliable......",
    ),
    ("Belial", "......I'm counting on you!"),
    ("Resistance Leader", "......"),
    (
        "Resistance Leader",
        "......Listen up, all of you!$RThis will be our final battle.$RLeave the fort to us, and go wreak havoc$Rin the DEM base to your hearts' content!",
    ),
    (
        "Resistance Leader",
        "But...... I want you to promise me just one thing.",
    ),
    (
        "Resistance Leader",
        "\"Come back here alive, no matter what!\"",
    ),
    ("Belial", "......Yeah!"),
    ("R'lyeh", "Leave it to R'lyeh-san♪"),
    ("Titus", "Of course."),
    ("Marsha", "Of course!"),
    ("Marsha", "Right, Emil!"),
    ("Emil", "Yeah.$RLet's win this for sure!"),
    ("Resistance Leader", "Alright, now go!!"),
    ("Belial", "First, we head under Battleship Island!"),
    ("Belial", "<name>, are you ready?"),
];

/// Step #12, "No".
pub const MORNING_NO: &[Page] = &[(
    "Belial",
    "Got it.$RIt's bound to be a tough fight.$RLet me know when you're ready!",
)];

/// Step #12, "Yes".
pub const MORNING_YES: &[Page] = &[("Belial", "Alright, let's go!")];

/// Step #13: the leader's radio speech under Battleship Island.
pub const UNDERGROUND: &[Page] = &[
    ("Belial", "Right, looks like everyone's here!"),
    (
        "Belial",
        "From here, under Battleship Island,$Rwe're storming their...... DEM's home base!",
    ),
    (
        "Belial",
        "No doubt about it, this'll be the final battle.$RSo everyone, get fired up!",
    ),
    ("R'lyeh", "Yeah!$RLet's all do our best!"),
    ("Marsha", "......So it's finally time."),
    ("Emil", "Y-Yeah......"),
    ("R'lyeh", "What's wrong, Emil? You're stiff as a board."),
    (
        "R'lyeh",
        "If you're like that, your body won't$Rmove the way you want it to, you know♪",
    ),
    ("R'lyeh", "Relax, relax~♪$R......You too, Belial~."),
    ("Belial", "Hm, hmph.$RM...Mine's different!"),
    (
        "Belial",
        "It's, uh, you know...... the shakes before battle! Warrior's excitement!",
    ),
    ("R'lyeh", "Hmhm♪$RI wonder about that~."),
    (
        "Titus",
        "R'lyeh, you on the other hand should be a little more tense.$RJust the right amount of tension is what gives you good focus.",
    ),
    ("R'lyeh", "Yes, yes~.$RThen I'll try being a little tense♪"),
    (
        "Titus",
        "......And,$REmil, you're far too tense.$RJust stand firm like <name> does.",
    ),
    ("Titus", "......"),
    (
        "Titus",
        "......Emil, I won't forgive you if you kick the bucket in a place like this.",
    ),
    ("Marsha", "Titus......"),
    ("Emil", "Yeah, I know."),
    ("Emil", "I can't afford to lose in a place like this."),
    ("Emil", "Not in a place like this--"),
    (
        "R'lyeh",
        "......Hm?$RBelial, something's making a noise, you know?",
    ),
    (
        "Belial",
        "Oh!$RRight, before we came here, my bro gave me a radio to hold onto.$REveryone, quiet down for a sec!",
    ),
    ("Resistance Leader", "(......Belial!)"),
    ("Resistance Leader", "(Can you he...... me......!?)"),
    ("Belial", "Yeah, I hear you, bro!"),
    (
        "Resistance Leader",
        "(You can hear me!$RI'm about to send my hot, red-hot message to every radio.)",
    ),
    ("Resistance Leader", "(......)"),
    (
        "Resistance Leader",
        "(First, to our brothers of the proud Emil and Titania races,$Rallow me, as representative of this Dominion World, to offer my thanks.)",
    ),
    (
        "Resistance Leader",
        "(We Dominions alone would have had a hard time$Reven getting an operation this large off the ground.$R......Thank you. I'm grateful from the bottom of my heart.)",
    ),
    (
        "Resistance Leader",
        "(That we could greet this day at all$Ris only thanks to the help of you, our brothers.)",
    ),
    ("Voices of the Resistance", "(Wooooh--!!!)"),
    ("Resistance Leader", "(......)"),
    (
        "Resistance Leader",
        "(......Now then, my fellow Dominions.$R......It's been a long, long fight.)",
    ),
    (
        "Resistance Leader",
        "(Our fathers, grandfathers, great-grandfathers--$Rthe history of this war, going back even before them, at long last$Rhas an end in sight.)",
    ),
    (
        "Resistance Leader",
        "(Looking back, the history of us Dominions has been soaked in blood.$RThose robbed of their wealth, those robbed of their land,$Rthose robbed of their lives, and--)",
    ),
    (
        "Resistance Leader",
        "(--those robbed of the ones they held dear.$RToday, that bloody history comes to an end, once and for all.)",
    ),
    (
        "Resistance Leader",
        "(--Because we're going to win!$RThis war song that began in ancient times...$Rwe're going to end it with our own hands!!)",
    ),
    (
        "Resistance Leader",
        "(--As of now,$Rwe begin Operation \"Land of the War Song\"!!)",
    ),
    ("Resistance Leader", "(--Alright, you lot! Let's go!!)"),
    ("Voices of the Resistance", "(Ooooh--!!!)"),
    ("Belial", "Ooooh--!!!"),
    ("R'lyeh", "Ooooh--!!!"),
    ("Marsha", "......Belial's big brother is pretty cool, huh."),
    ("Emil", "Yeah."),
    ("R'lyeh", "......More importantly."),
    (
        "R'lyeh",
        "I'm pretty sure we decided to call it$ROperation \"Surprise Skink\"?",
    ),
    ("Titus", "......D-Don't sweat the details!"),
    ("R'lyeh", "Hmm~.$RSomehow I'm not convinced, but......"),
    ("R'lyeh", "......Oh well, whatever!"),
    (
        "Belial",
        "Enough chit-chat.$RMy bro just got our morale sky-high!$RLet's go!!",
    ),
];

/// Step #14: two squads, up to the menu.
pub const COMMAND_ROOM: &[Page] = &[
    ("Belial", "Looks like everyone's made it this far safe."),
    (
        "Marsha",
        "Yeah.$RLooks like the real thing finally starts here.",
    ),
    (
        "R'lyeh",
        "Hmm~, DEM's home base or not,$Rit's not as big a deal as I thought.$RTo think we haven't run into a single DEM all the way here......",
    ),
    (
        "Titus",
        "Don't let your guard down, R'lyeh.$RIf anything, I think this is what they call the calm before the storm......",
    ),
    (
        "Belial",
        "Then we'll make our move before that storm hits!$RFrom here we split into two squads.",
    ),
    (
        "Belial",
        "First, me, R'lyeh, Marsha$Rand Titus form one squad.",
    ),
    (
        "Belial",
        "And Emil and$R<name> form the other,$Rand we advance as two groups.",
    ),
    (
        "Belial",
        "Our squad will follow behind Emil$Rand <name>.$REven I don't know what lies ahead......$RSince my job is to protect everyone's lives, I can't lead the charge.",
    ),
    ("Belial", "With Emil and <name>,$RI can leave it to you."),
    ("Belial", "Well, will you do it?"),
    ("Emil", "Yeah, I'm fine with it!$RWhat about you, <name>?"),
];

/// Step #14, "Leave it to me".
pub const COMMAND_POSSESS: &[Page] = &[("Belial", "Alright, first, Emil,$Rpossess <name>.")];

/// Step #15, before the story field.
pub const CHARGE: &[Page] = &[(
    "Belial",
    "I'll leave the timing of the charge to you two up front.$RNow then, everyone, let's get fired up and go!",
)];

/// Step #16: back at the Resistance HQ after the Mother Room.
pub const VICTORY: &[Page] = &[
    ("Resistance Leader", "Oh, you're back, brother!"),
    (
        "Resistance Leader",
        "I already told Belial and the others,$Rbut--thank you, truly.",
    ),
    (
        "Resistance Leader",
        "With this victory, the comrades we lost can rest easy.$RThe folks in West Fort are overjoyed at this great victory too.",
    ),
    (
        "Belial",
        "Yeah, it's a victory we won by all joining forces,$Rso of course we're happy!",
    ),
    (
        "Belial",
        "<name>, thanks for$Rlending us your strength too.$RI'm really grateful.",
    ),
    ("Resistance Leader", "......$R......To change the subject,"),
    (
        "Resistance Leader",
        "What the Dominion Dragon said,$R\"What you seek lies in a world that shines brilliant white,\"$RI think that means the Titania World.",
    ),
    (
        "Titus",
        "......I see, the Titania World certainly is a world full of light.$REven to gather information, it seems our only choice is to head$Rto the Titania World's central city, \"El Ciel.\"",
    ),
    (
        "Resistance Leader",
        "I'd like to lend a hand on your adventure too, but......$RI can't leave this world yet......",
    ),
    (
        "Resistance Leader",
        "So...... Belial, you lend these guys$Ra hand on their adventure in my place.",
    ),
    (
        "Belial",
        "B-But bro...... the DEM are still out there......!",
    ),
    (
        "Resistance Leader",
        "No need to worry,$Rwe've got dependable brothers here!",
    ),
    ("Resistance Leader", "Leave this world to us and get going."),
    ("Belial", "Ngh......!"),
    ("Belial", "......Alright, I got it!"),
    (
        "Belial",
        "Bro, I'm counting on you to take care of this world!",
    ),
    (
        "R'lyeh",
        "I'm going too.$RI'd be worried with Belial on his own!",
    ),
    ("Belial", "......Wha!?"),
    ("Titus", "I'll go too."),
    ("Belial", "......You too!?"),
    (
        "Titus",
        "......Got a problem?$RI'd think it's handy to have someone who knows the geography.",
    ),
    ("Belial", "Y-Yeah, you're right.$RLet's go together."),
    ("Marsha", "Of course, I'm going too♪"),
    ("Emil", "M-Me too!!"),
    ("Belial", "......"),
    (
        "Belial",
        "Emil, don't you have to be Dr. Stein's assistant?",
    ),
    ("Emil", "......!"),
    ("Emil", "Th-That's..."),
    ("Emil", "Hasn't everyone been treating me awfully lately?"),
    (
        "Belial",
        "Hey, I'm kidding, kidding!$RGlad to have you, Emil.",
    ),
    (
        "R'lyeh",
        "But first, we need to figure out a way to get to El Ciel.$RThis looks like it might take a while.",
    ),
    (
        "Resistance Leader",
        "I'll have Dr. Stein look into it on our end too, but......$RWhether he'll actually find a way......",
    ),
    (
        "Resistance Leader",
        "Well, if there's any progress, I'll let you know myself.$RAlright, things are about to get busy!",
    ),
    (
        "Belial",
        "Still, our next destination, El Ciel,$Ris a place even we haven't reached yet.$RCan't hurt to be prepared.",
    ),
    (
        "Belial",
        "Until then, let's take on$Rthe Dimension Dungeon and hone our skills.",
    ),
    (
        "Belial",
        "Once each of us finds out how to get to El Ciel,$Rlet's meet up at Resistance HQ.$RUntil then, we split up for now.",
    ),
    ("Belial", "Well then, see you."),
    ("R'lyeh", "Yeah, see you♪"),
    ("Titus", "Yeah, let's meet again!"),
    ("Marsha", "Let's meet again!"),
    ("Emil", "See you!"),
];
