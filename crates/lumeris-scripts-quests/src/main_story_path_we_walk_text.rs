//! The Path We Walk (Main Story navi event 1): the original dialog pages, `(speaker, text)` with `$R` line breaks
//! and `<name>` for the PC. An empty speaker is narration.

use crate::main_story::Page;

// Stage 1

pub(super) const E1_INTRO: &[Page] = &[
    ("Emil", "Hey there, hello!"),
    (
        "Emil",
        "I'm Emil.$RI'm an adventurer who lives in Acropolis Downtown.$RNice to meet you.",
    ),
    ("Emil", "And your name is..."),
    ("Emil", "<name>, huh?"),
    (
        "Emil",
        "...I see.$RSo you graduated from Miss Amis's school.$RThen you've already got the basics of adventuring down.",
    ),
    (
        "Emil",
        "Besides, I'm not much of an adventurer myself yet, but$RI feel like you've got some amazing power$Rthat other adventurers don't have!",
    ),
    (
        "Emil",
        "...Listen to me, what am I even saying.$ROh, I know!",
    ),
    ("Emil", "<name>,$Ris this your first time in Fareast City?"),
];

pub(super) const E1_FIRST: &[Page] = &[
    (
        "Emil",
        "Really!$RThen let me tell you a little about this town.",
    ),
    (
        "Emil",
        "This is the biggest city on the east side of the Acronia continent!",
    ),
    (
        "Emil",
        "The shopping street sells weapons, armor, items and more,$Rso you can get your gear in order.$RIf you're heading out on an adventure, this is a good place to prepare.",
    ),
    (
        "Emil",
        "Also, it's surrounded by farmland,$Rso for a prosperous city it has lots of nature. It's a really rich place.",
    ),
    (
        "Emil",
        "On the east side of town there's a cave called the East Dungeon.$RThe deeper you go, the stronger the monsters get.$RIt's a dangerous place.",
    ),
    (
        "Emil",
        "By the way,$Rtoday I came to Fareast City$Rto hunt monsters in the East Dungeon.",
    ),
    (
        "Emil",
        "The East Dungeon is a forest polluted by poisonous mycelium.$RThe monsters near the entrance$Rare fine to fight$Reven for a new adventurer, but",
    ),
    (
        "Emil",
        "the deeper you go into the dungeon,$Rthe more monsters there are that even veterans can't handle.",
    ),
    (
        "Emil",
        "You may take on dungeons alone from now on,$Rbut never forget to prepare before you go in.",
    ),
    (
        "Emil",
        "Oh right, speaking of preparing: before you go to the East Dungeon,$Ryou should talk to the \"Revival Warrior\" once.$RIf you ever get beaten by monsters in the dungeon,$Rhaving talked to the Revival Warrior lets you come back to where he stands,$Rso getting back into the dungeon next time$Ris really smooth.$RThe Revival Warrior is near the west gate of town, by the way.",
    ),
    (
        "Emil",
        "There are lots of other places near this town, too.",
    ),
    (
        "Emil",
        "On the north side is the \"Mystery Group Fortress\",$Rhome of a strange band called the Mystery Group,$Rbut it seems you need something to get in. They won't just let you in.",
    ),
    (
        "Emil",
        "On the south side stands \"Undead Castle\",$Rwhere some creepy monsters have settled.$RSome of them are stronger than the East Dungeon's,$Rso make sure you're well prepared when you go.",
    ),
];

pub(super) const E1_AGAIN: &[Page] = &[
    (
        "Emil",
        "Oh, really.$RFareast City is a great town, isn't it?",
    ),
    (
        "Emil",
        "The shopping street is lined with shops and always lively,$Rand the farm folks around here feel so warm.",
    ),
    (
        "Emil",
        "Oh, that reminds me, farmer Charles has lots of Piyo at his house,$Rbut they keep running away.$RAnd the water keeper!$RHe's always giving people quizzes.",
    ),
    (
        "Emil",
        "Oh yeah, do you know the East Dungeon on the east side of town?$RThere are lots of monsters and it's a bit dangerous,$Rbut you can get ready for battle here, so no worries♪",
    ),
    (
        "Emil",
        "Today I took a request$Rto hunt monsters, so I came to Fareast City♪$RIf you go into the dungeon, at least get ready to fight.$RYou've only got one body. Once you're badly hurt, it's too late.",
    ),
    (
        "Emil",
        "And do you know the \"Mystery Group Fortress\"$Rand \"Undead Castle\" near town?",
    ),
    (
        "Emil",
        "They won't easily let you into the Mystery Group Fortress.$RI wonder how you get in...",
    ),
    (
        "Emil",
        "And lots of creepy monsters$Rhave settled in Undead Castle.",
    ),
    ("Emil", "...Huh?$RWhy am I telling you all this so kindly?"),
    (
        "Emil",
        "A long time ago, a Titania girl saved my life.$RMy memory is hazy,$Rso I can't remember who she was...",
    ),
    (
        "Emil",
        "But I was so happy that she saved me,$Ra total stranger,$Rthat I wanted to be useful to people too.",
    ),
    (
        "Emil",
        "...The girl who saved me...$Rwho is she, and where is she now...",
    ),
    ("Emil", "Oh, uh, um, back to what I was saying♪"),
];

pub(super) const E1_TOUR_END: &[Page] = &[
    (
        "Emil",
        "That's about it for my tour of Fareast City.$RIf you want to know more about the town,$Rask the tourism clerk in front of the \"Fareast Town Hall\"♪",
    ),
    (
        "Emil",
        "Oh, I'm about to head to the East Dungeon$Rto hunt monsters.$R<name>,$Rwant to come to the East Dungeon with me?",
    ),
];

pub(super) const E1_GO: &[Page] = &[
    ("Emil", "Got it♪"),
    (
        "Emil",
        "Then I'll wait here,$Rso talk to me when you're ready.$RAdventurers have to help each other♪$RI get by with help from lots of people myself.",
    ),
];

// Stage 2

pub(super) const E2_ASK: &[Page] = &[("Emil", "Are you ready to go to the East Dungeon?")];

pub(super) const E2_WAIT: &[Page] = &[("Emil", "No problem♪$RTalk to me again when you're ready.")];

pub(super) const E2_PRIMULA: &[Page] = &[
    (
        "Primula",
        "Long time no see!$RWe met at Amis's place,$Rso you might remember me.$RIt's Primula!",
    ),
    (
        "Primula",
        "<name>,$Rthe place you're about to enter is called a Story Field.",
    ),
    (
        "Primula",
        "In a Story Field,$Rif you're too strong, your power is limited$Rto match the place!",
    ),
    (
        "Primula",
        "Your partners are limited too.$RYour stats change quite a bit, so be careful.$RYour skills aren't limited, so don't worry♪",
    ),
    (
        "Primula",
        "Even monsters you beat easily now$Rmight give you a hard time in there!",
    ),
    (
        "Primula",
        "There'll be more places like this from now on,$Rso, you know, never forget how you felt as a beginner♪",
    ),
    ("Primula", "Well, see you♪"),
];

pub(super) const E2_GO: &[Page] = &[("Emil", "Then let's go to the East Dungeon!!")];

pub(super) const E2_BACK: &[Page] = &[
    (
        "Emil",
        "Hey, good work♪$R<name>,$Ryou've got amazing battle sense.$RWow, I'm surprised!",
    ),
    (
        "Emil",
        "Is everyone from Miss Amis's school that strong?$ROr are you just special?",
    ),
    (
        "Emil",
        "At this rate, the depths of the East Dungeon we skipped earlier$Rwill be within your reach soon.",
    ),
    (
        "Emil",
        "But before that, it might be good to try$R\"Undead Castle\", south of Fareast City.",
    ),
    (
        "Emil",
        "Oh, I know!$RDo you know the \"Job Board\"$Ron the west side of Acropolis City Downtown?",
    ),
    (
        "Emil",
        "All sorts of people post job requests on that board.",
    ),
    (
        "Emil",
        "I think a kid called Eco-bou posted a request,$Rso if you have time, try helping out.$ROf course, you get paid when the job is done.",
    ),
    (
        "Emil",
        "I'm staying in this town a little longer.$RThere's something I want to look into$Rin the depths of the dungeon and in \"Undead Castle\".$RI think \"Undead Castle\" especially might hold a clue.",
    ),
    ("Emil", "...Ah, sorry, that's my own business. Never mind."),
];

// Stage 3

pub(super) const E3_ASK: &[Page] = &[(
    "Emil",
    "By the way,$R<name>,$Rdo you know about \"Synthesis\",$Rwhich adventurers in this world use a lot?",
)];

pub(super) const E3_KNOW: &[Page] = &[
    (
        "Emil",
        "Then that makes it easy.$RThere are all kinds of synthesis$Rand you can make lots of items, so it's really handy.",
    ),
    (
        "Emil",
        "Oh, right.$RYou'll need this for synthesis, so here.",
    ),
];

pub(super) const E3_DONT: &[Page] = &[
    (
        "Emil",
        "\"Synthesis\" means$Rusing two or more kinds of items$Rto create a new item.$RCooking is a kind of synthesis too, really.",
    ),
    (
        "Emil",
        "There's also a tricky one called \"Medicine Synthesis\",$Rwhere you mix medicinal powders and liquids$Rto make more effective medicine.",
    ),
    (
        "Emil",
        "But you can't just synthesize freely...$RThe nearest option is to ask the \"Item Refiner\"$Rin East Acronia Plains.",
    ),
    (
        "Emil",
        "If your job is in the \"Backpacker\" line,$Ryou should be able to do some synthesis yourself.$RYou'd need to learn the skills for it, though.",
    ),
    (
        "Emil",
        "There are lots of other kinds of synthesis, but even I$Rdon't know the details...$RIf you want to know more, ask the \"Item Refiner\".",
    ),
    (
        "Emil",
        "Oh, I know!$RYou probably won't know the combinations at first,$Rso here, take this.",
    ),
];

pub(super) const E3_MARSHA: &[Page] = &[
    (
        "Emil",
        "That's the \"Total Recipe Catalog\".$RYou can look up recipes for all kinds of items$Ryou can make by synthesis.$RCheck it out when you have time.",
    ),
    ("Marsha", "Heeey..."),
    ("Marsha", "Heeey! Emiiiil!"),
    ("Emil", "...Huh?"),
    ("Emil", "What? Marsha!?$RWhat are you doing here??"),
    (
        "Marsha",
        "Finally found you, Emil!$RI had business at the Mystery Group Fortress and wanted to$Rinvite you, but you always vanish right away!$RI heard you came to Fareast City,$Rso I followed you.",
    ),
    ("Marsha", "By the way, Emil.$RWho's your friend?"),
    (
        "Emil",
        "Ah, sorry.$RI haven't introduced you yet.$RThis is my adventuring partner,$R<name>.",
    ),
    (
        "Emil",
        "We went to the East Dungeon together,$Rand it turns out they have great battle sense.",
    ),
    ("Marsha", "Huh, really?$RNot bad for an adventurer, then?"),
    (
        "Marsha",
        "Hehe, I'm Marsha, nice to meet you♪$RI'm Emil's... let's say, something like a guardian? Like that.$RLet's get along as fellow adventurers.",
    ),
];

pub(super) const E3_FRIENDS: &[Page] = &[
    ("Marsha", "Yes, yes, nice to meet you♪"),
    (
        "Emil",
        "(muttering)$R(Really, she looks after me so much, I can't thank her enough.)",
    ),
    ("Marsha", "Did you say something?"),
    ("Emil", "No, nothing."),
    (
        "Emil",
        "So, what's your business at the Mystery Group Fortress?",
    ),
    ("Marsha", "Oh... right."),
    (
        "Marsha",
        "I was going to ask a person called \"Yoko\"$Rat the Mystery Group Fortress$Rto do Equipment Fusion on my weapon.",
    ),
    ("Emil", "Equipment Fusion?"),
    (
        "Marsha",
        "Equipment Fusion means$Rfusing the look and the power of two different pieces of equipment into one.",
    ),
    (
        "Marsha",
        "People use it a lot when something looks good$Rbut its performance isn't what they want.",
    ),
    (
        "Marsha",
        "If you're adventuring, you want to look good too, right?",
    ),
    (
        "Emil",
        "Yeah, that's true.$RA strong weapon that looks the way you like makes you attached to it,$Rand gets you fired up to go adventuring.",
    ),
    (
        "Emil",
        "But you're going to the Mystery Group Fortress for Equipment Fusion, right?",
    ),
    (
        "Emil",
        "I heard that at the fortress entrance$Ryou can't get in unless you show the Mystery Group something.$RAnd apparently most people don't know what to show.$RCan you get into the fortress, Marsha?",
    ),
    ("Marsha", "That's no problem♪"),
    (
        "Marsha",
        "On the way here I got info from all kinds of people$Rand got a \"Mystery Group Pass Card\"!",
    ),
    ("Emil", "Mystery Group Pass Card?"),
    (
        "Emil",
        "...If you show that, you can get into the Mystery Group Fortress?",
    ),
    ("Marsha", "Apparently so!"),
    ("Marsha", "So let's all go together now, okay?"),
];

pub(super) const E3_WANT: &[Page] = &[("Marsha", "Then everyone, to the Mystery Group Fortress!!")];

pub(super) const E3_NOT: &[Page] = &[("Marsha", "Aww, you're no fun~.$RCome on, come with us.")];

pub(super) const E3_AFTER_ALL: &[Page] =
    &[("Marsha", "Then everyone, to the Mystery Group Fortress!!")];

pub(super) const E3_STILL: &[Page] = &[
    ("Marsha", ".......$R...Phew."),
    ("Marsha", "You're... com-ing... with... us!!"),
];

pub(super) const E3_LEAVE: &[Page] = &[
    ("Emil", "...Ah!!!"),
    ("Marsha", "What is it, Emil?"),
    ("Emil", "Oh no! I totally forgot!"),
    (
        "Emil",
        "Sorry, Marsha.$RR'lyeh called for me,$Rso I have to go see her now.",
    ),
    ("Marsha", "R'lyeh!!??"),
    ("Marsha", "Did you make some promise?"),
    (
        "Emil",
        "Yeah, kind of. I think I can get a clue...$RAnd I have to hand over something she asked for.",
    ),
    ("Emil", "<name>,$Ryou don't know R'lyeh, do you."),
    (
        "Emil",
        "R'lyeh is a Dominion girl and one of my friends.$RIn return for looking something up for me,$Rshe asked me to gather synthesis materials.$RCould you two go without me?",
    ),
    (
        "Emil",
        "Of course, once I've given R'lyeh the \"Forest Crystal\",$RI'll catch up with you two.",
    ),
    ("Emil", "I'll be back as soon as I can! I'm really sorry!"),
    (
        "Marsha",
        "...Is that so.$RIf you already made plans, it can't be helped.",
    ),
    ("Marsha", "Okay, got it.$RThen let's go, just us two."),
    (
        "Marsha",
        "...Emil, it's always like this when it has to do with \"Tita\".",
    ),
    ("Marsha", "Hi there, hello~♪"),
    ("Mystery Group", "What do you want?"),
    ("Marsha", "We'd like to go inside the fortress...?"),
    (
        "Mystery Group",
        "Beyond here, only members may enter.$RIf you want in, show proof!",
    ),
    ("Marsha", "Here it is! This is the proof you want, right♪"),
    (
        "Mystery Group",
        "That's a \"Mystery Group Pass Card\"!$RVery well, go on through.",
    ),
    (
        "Marsha",
        "Yay!$RSo the info was right after all♪$RNow let's find Yoko.",
    ),
];

// Stage 4

pub(super) const E4_FORT: &[Page] = &[
    (
        "Marsha",
        "Wow, everyone in the fortress really does wear a mask.$RIt's a little creepy.$RNow that I think of it, \"Belial\" had one of those masks too...$RNo way...",
    ),
    (
        "Marsha",
        "Well, never mind that...$RI asked around the fortress where Yoko is,$Rand it's only a maybe, but$RI heard a man called \"Bull\" would know.",
    ),
    (
        "Marsha",
        "It seems this Bull lives in this house.$RLet's go in and ask him where Yoko is.",
    ),
    (
        "Bull",
        "Oh, what do I do...$RLooks like Yoko has fallen ill again!",
    ),
    (
        "Bull",
        "There's no replacement for that thing... If that thing breaks,$Rwhat on earth am I supposed to do!?",
    ),
    ("Marsha", "Um~, do you know Yoko...?"),
    ("Bull", "Hm? You know Yoko?"),
    (
        "Bull",
        "What luck!$RSorry to ask, but could you deliver this medicine$Rto Yoko, who lives on Saint's Island?",
    ),
    (
        "Bull",
        "I have reasons I just can't go outside.$RThis is the medicine I want you to give Yoko.",
    ),
];

pub(super) const E4_DELIVER: &[Page] = &[
    ("Marsha", "I knew <name>$Rwould say that."),
    ("Marsha", "Sure!$RWe'll give the medicine to Yoko."),
    ("Bull", "Oh, you'll deliver it!?"),
    (
        "Bull",
        "What good people you are!$RTo meet such good people in times like these!$RKu-ku-kuuu~~~!!!",
    ),
    ("Bull", "This is the medicine for Yoko."),
    ("Marsha", "Medicine received."),
    (
        "Bull",
        "Right, as a special favor I'll tell my men$Rthat you may come and go from the \"Mystery Group Fortress\"$Rfreely without a \"Mystery Group Passport\".",
    ),
    ("Marsha", "Huh, really?$RThank you very much."),
    (
        "Bull",
        "Thanks for delivering the medicine.$RWell then, I'm counting on you!",
    ),
];

// Stage 5

pub(super) const E5_YOKO: &[Page] = &[
    ("Marsha", "Hello, are you... Yoko?"),
    (
        "Yoko",
        "*cough, cough*... Yes, I'm Yoko...$RWhat a cute adventurer.$RI'm sorry, I'm not feeling well...$RPlease go home for today...$R*cough, cough*...",
    ),
    ("Marsha", "We brought medicine from Bull."),
    (
        "Yoko",
        "Oh, from Bull-chan. *cough, cough*...$RYou brought me medicine?",
    ),
    ("Yoko", ".........."),
    ("Yoko", "......"),
    ("Yoko", "Phew... I feel, better."),
    (
        "Yoko",
        "It's thanks to you two for bringing it.$RThank you.$RAnd I must thank Bull-chan too.",
    ),
    ("Yoko", "...Hehe."),
    (
        "Yoko",
        "That man is funny.$RHe brings medicine like this to me, someone he has no ties to.$RNow that I feel better, maybe I'll do the job$RBull-chan asked me for...",
    ),
    (
        "Yoko",
        "It's a job to put the look of the \"Mystery Group Mask\"$RBull-chan nearly broke onto an \"Armet\".",
    ),
    (
        "Yoko",
        "In the Mystery Group, they say if your mask breaks completely, you're thrown out.$RSo I peel off the look and put it on other equipment.",
    ),
    (
        "Yoko",
        "That way, to everyone else it looks like$Rhe's wearing the \"Mystery Group Mask\".$RThat's how Mystery Group people keep using the same mask.$ROh my, Bull-chan's mask is done while we were talking.",
    ),
    (
        "Yoko",
        "Um, you two.$RI have a small favor to ask.$RWould you take this mask to Bull-chan?",
    ),
    (
        "Marsha",
        "Sure, I'll take it.$RI'll be right back,$R<name>,$Rwait here.",
    ),
    ("Yoko", "Thank you.$RHere, this is the mask for Bull-chan."),
    ("Marsha", "I'm off, then."),
    ("Marsha", "I'm back."),
    ("Marsha", "Bull was really happy when I gave it to him."),
    (
        "Marsha",
        "Oh, right.$RBull gave me medicine for you, Yoko,$Rsaying he wants you to stay well forever.",
    ),
    (
        "Yoko",
        "Oh, from Bull-chan? Thank you so much.$RBy the way, what did you two come here for?",
    ),
    ("Marsha", "We came to ask you for \"Equipment Fusion\"."),
    ("Yoko", "Oh, so that's it."),
    (
        "Yoko",
        "Then since you came all this way,$RI'll gladly do \"Equipment Fusion\" for you.",
    ),
    ("Yoko", "You do know about \"Equipment Fusion\", don't you?"),
    ("Marsha", "Of course I do."),
    (
        "Marsha",
        "It's fusing the look and power$Rof two different pieces of equipment into one, right?",
    ),
    (
        "Yoko",
        "That's right.$RTo add a little,$Ronce you fuse two items into one with Equipment Fusion,$R\"you can't undo it\", so be careful.",
    ),
    (
        "Yoko",
        "The \"Bull-chan's mask\" I asked you to deliver$Ris also two items made into one by Equipment Fusion.",
    ),
    (
        "Yoko",
        "And items have compatibility;$Rif they aren't compatible, you can't fuse them.",
    ),
    ("Marsha", "Eh!? Really?$RSo you can't fuse just anything..."),
    (
        "Yoko",
        "There are many conditions, but the main one is...$Rthey must be the same type of equipment.",
    ),
    (
        "Yoko",
        "I mean, putting the look of a helmet onto armor$Ris impossible no matter how you think about it, right?",
    ),
    (
        "Yoko",
        "There are many other conditions too, like gender, race, job, affiliation and level,$Rso look for compatible items$Ryourself.",
    ),
    (
        "Yoko",
        "When Equipment Fusion succeeds, a ★ mark appears on the icon.$RIf you want to see what it looks like$Ror know more, check the item details.",
    ),
    (
        "Yoko",
        "You can repeat Equipment Fusion as many times as you like,$Rso if an item whose look you changed is about to break,$Ryou can move the look to another item.",
    ),
    ("Yoko", "That's about all I have to explain."),
    (
        "Yoko",
        "Long ago there seem to have been many craftsmen like me,$Rbut now everyone throws things away when they break and buys new ones.$RSo now there are only a handful of us in the world.",
    ),
    (
        "Yoko",
        "I suppose that's the way of the times.$RI'm sorry, I ended up grumbling at the end.",
    ),
    (
        "Marsha",
        "Not at all, I learned a lot.$RThank you very much!",
    ),
    (
        "Marsha",
        "I have two things I want fused this time...$R<name>,$Ryou'll get Equipment Fusion too, right?",
    ),
];

pub(super) const E5_TRIAL: &[Page] = &[
    (
        "Yoko",
        "So this time you came along with Marsha.$RThen for you, as a trial... I have two items$RI don't use anymore, so this time let's use those$Rand try Equipment Fusion.",
    ),
    (
        "Yoko",
        "The item I just gave you$Ris the one whose look you'll use.",
    ),
    (
        "Yoko",
        "The item I just gave you changes its look$Rand keeps only its power.",
    ),
    (
        "Yoko",
        "And$Rbecause of Bull-chan's matter, as a special favor$RI'll give you both \"Stylish Thread\".",
    ),
    (
        "Yoko",
        "If you use \"Stylish Thread\"$Rin Equipment Fusion,$Rthe success rate goes up to 100%.",
    ),
    (
        "Yoko",
        "By the way, \"Stylish Thread\"$Ris a very rare item$RI got from Bull-chan a while ago,$Rand even I don't know where you can get it.",
    ),
    (
        "Yoko",
        "Well then,$Rlet's try Equipment Fusion$Rwith the items I just gave you.",
    ),
];

pub(super) const E5_DONE: &[Page] = &[
    (
        "Marsha",
        "Really, the performance is the same but the look changed.$RNow I can use this item again, I'm so glad♪",
    ),
    ("Marsha", "Thank you, Yoko♪"),
    ("Yoko", "Thank you, too.$RFor everything."),
    (
        "Yoko",
        "If you want Equipment Fusion again, please come back.$RI'll always be waiting.",
    ),
    ("Marsha", "Well then, shall we go home?"),
    ("Marsha", "...Ah!$RJeez! Emil didn't make it in the end."),
    (
        "Marsha",
        "He might be in Fareast City,$Rso let's go back to Fareast City once.",
    ),
    ("Marsha", "Ah!! He's back!"),
    ("Marsha", "Emiiil!"),
    ("Emil", "Marsha!$R<name>!"),
    ("Emil", "Sorry, I got back here a little while ago."),
    (
        "Emil",
        "I didn't have a Mystery Group Pass Card,$Rso I couldn't get into the fortress...",
    ),
    ("Marsha", "That's why I said come with us!"),
    ("Emil", "Yeah, sorry, Marsha.$R......"),
    ("Emil", "So, did you get the Equipment Fusion done?"),
];

pub(super) const E5_END: &[Page] = &[
    (
        "Marsha",
        "Yep! Perfect!$RI got it fused,$Rand my precious old item looks brand new.",
    ),
    ("Emil", "Really!?$RThat's amazing."),
    ("Emil", "Maybe I'll go ask for Equipment Fusion now too."),
    (
        "Marsha",
        "If you're with us you get in on our faces, but what should I do~?",
    ),
    ("Emil", "Huh? On your faces? That's amazing."),
    ("Emil", "Uh, would you come with me?$RMarsha?"),
    ("Marsha", "Very well!$RThen follow me, Emil."),
    ("Emil", "Okay, thanks, Marsha.$RThen let's go."),
    ("Marsha", "Jeez, don't rush me♪"),
    (
        "Marsha",
        "Well then,$R<name>!$RWe're going back to Yoko's once more.$RSee you again♪ Next time I'll teach you lots more.",
    ),
];

// Stage 6

pub(super) const E6_FAREAST: &[Page] = &[
    ("Emil", "Hey!$R<name>."),
    (
        "Emil",
        "Listen, listen♪$RI went to the Mystery Group Fortress too$Rand got Equipment Fusion done♪",
    ),
    (
        "Emil",
        "Same performance but a different look,$Rwhat amazing craft.$RI took another monster-hunting request,$Rso I'm going to try out my fused weapon right away.",
    ),
    (
        "Marsha",
        "Eh? Emil, you're going off somewhere again?$RA monster-hunting request?$RWhere are you going?",
    ),
    (
        "Emil",
        "Hmm...$RThe request is for Undead Castle.$RI have some personal business there too, but...",
    ),
    (
        "Marsha",
        "Undead Castle...$RWhaa...!$RYou're going to that creepy place?",
    ),
    (
        "Marsha",
        "I don't think there's anything there... and you're still going?",
    ),
    ("Emil", "Undead Castle is close to here, too."),
    (
        "Emil",
        "...Come to think of it,$R<name>,$Ryou've gotten a lot stronger$Rsince we went to the East Dungeon together, haven't you?",
    ),
    (
        "Emil",
        "You could probably fight the monsters in Undead Castle just fine.",
    ),
    (
        "Emil",
        "I've been there a few times,$Rso I think I could teach you how to fight there...",
    ),
    (
        "Emil",
        "What do you say?$RWant to come to Undead Castle with me?",
    ),
];

pub(super) const E6_DECIDED: &[Page] = &[
    ("Emil", "It's decided, then♪"),
    (
        "Marsha",
        "Wait a minute!!$RI'm coming too!$RI'm worried about Emil on his own.$RI'm coming along as your senior adventurer!",
    ),
    ("Emil", "Eh! Marsha, you're coming?"),
    ("Marsha", "What, I can't?"),
    (
        "Emil",
        "No, it's not that, but$RUndead Castle has creepy monsters,$Rso I wondered if you'd be okay.",
    ),
    (
        "Marsha",
        "I'm fine!$RIt's not like I'll be cursed or anything!",
    ),
    (
        "Marsha",
        "Besides, I'm never letting Emil go somewhere dangerous alone again.",
    ),
    (
        "Emil",
        "Okay, got it. Thanks, Marsha.$RThen the three of us will go to Undead Castle.",
    ),
    ("Marsha", "I'm already ready."),
    (
        "Emil",
        "I'm ready too.$R<name>,$Rcan you go to Undead Castle?",
    ),
];

pub(super) const E6_LATER: &[Page] = &[(
    "Emil",
    "Then Marsha and I are ready,$Rso talk to us when you're ready.",
)];

pub(super) const E6_READY: &[Page] = &[("Emil", "Hey, are you ready to go to Undead Castle?")];

pub(super) const E6_WAIT: &[Page] = &[("Emil", "Talk to me again when you're ready.")];

pub(super) const E6_GO: &[Page] = &[("Emil", "Then let's go to Undead Castle.")];

// Stage 7

pub(super) const E7_CASTLE: &[Page] = &[
    ("Emil", "This is Undead Castle."),
    (
        "Emil",
        "Looking at it reminds me of a story$RI heard back when I was a new adventurer.",
    ),
    (
        "Emil",
        "A very long time ago, Fareast wasn't a big town$Rbut a kingdom.",
    ),
    ("Marsha", "Really?"),
    (
        "Marsha",
        "So this castle had royalty living in it long ago?$RI can hardly imagine a king$Rhere now.",
    ),
    (
        "Emil",
        "Yeah, me neither.$RIt's only what I heard, but the queen of Fareast fell ill with an unknown disease$Rand nobody could save her. Then a woman adventurer$Rtried to cure her with strange magic.$RBut she couldn't cure the illness.",
    ),
    (
        "Emil",
        "Then a demon possessed the weakened queen.$RThe woman adventurer used magic$Rto seal the demon in the queen and stop it from running wild,$Rbut little by little the people in the castle were possessed too,$Rthe kingdom fell, and the castle soon became a monster castle$R...no, it turned into Undead Castle.",
    ),
    (
        "Marsha",
        "...Could that sealed demon still be$Rin the castle as a monster?",
    ),
    (
        "Emil",
        "No, I don't know that.$RIt's only a story I heard, and I don't even know$Rfor sure that this was a kingdom.$RBut maybe the monster that possessed the queen$Ris still sealed somewhere in this castle.",
    ),
    ("Marsha", "It's an even creepier castle than I thought..."),
    ("Emil", "Are you okay, Marsha?"),
    ("Marsha", "I'm fine. No problem!"),
    ("Marsha", "Come on, let's go."),
    (
        "Emil",
        "Oh, right!$RLet me give you this before we go into Undead Castle.",
    ),
    (
        "Emil",
        "This item is a \"Light Attack Scroll\".$RUsing it lets you attack with the light element.",
    ),
    (
        "Emil",
        "We'll use it in Undead Castle, so don't throw it away.",
    ),
];

pub(super) const E7_PRIMULA: &[Page] = &[("Primula", "We meet again!$RIt's Primula!")];

pub(super) const E7_SYNC: &[Page] = &[
    (
        "Primula",
        "<name>,$Rthe place you're about to enter is called a Story Field.",
    ),
    (
        "Primula",
        "In a Story Field,$Rif you're too strong, your power is limited$Rto match the place!",
    ),
    (
        "Primula",
        "Your partners are limited too.$RYour stats change quite a bit, so be careful.$RYour skills aren't limited, so don't worry♪",
    ),
    (
        "Primula",
        "Even monsters you beat easily now$Rmight give you a hard time in there!",
    ),
    (
        "Primula",
        "There'll be more places like this from now on,$Rso, you know, never forget how you felt as a beginner♪",
    ),
    ("Primula", "Well, see you♪"),
];

pub(super) const E7_UNIT: &[Page] = &[
    ("Primula", "In a Story Field"),
    (
        "Primula",
        "you can bring partners$Rbesides the one you have equipped!",
    ),
    (
        "Primula",
        "Even partners you haven't raised$Rcan move pretty well inside,$Rso try using the ones that usually wait on your flying garden. It's fun♪",
    ),
    (
        "Primula",
        "Partners you bring besides your equipped one$Rcan use the skills they know,$Rbut you can't set their custom tactics.",
    ),
    (
        "Primula",
        "And some partner combinations$Rtrigger special effects,$Rso try out all sorts♪",
    ),
];

pub(super) const E7_FINE: &[Page] = &[("Primula", "Well, see you♪")];

pub(super) const E7_GO: &[Page] = &[("Emil", "Then let's go!")];

// Stage 8: the Undead Castle return talks, then Emil in Fareast City

pub(super) const E7_BACK: &[Page] = &[
    ("Emil", "Good work♪"),
    (
        "Marsha",
        "<name>,$RI'd heard from Emil, but you're pretty good.",
    ),
    (
        "Emil",
        "There are lots of monsters with elements in this world,$Rlike the ones in Undead Castle.",
    ),
    (
        "Emil",
        "Even against a monster a bit stronger than you, attacking to match its element$Rlets you fight with the advantage, so don't forget.",
    ),
    (
        "Emil",
        "Still,$R<name>,$Ryou keep getting stronger.$ROh! That reminds me...",
    ),
    ("Marsha", "What is it, Emil?$RRemembered another promise?"),
    ("Emil", "Yeah, kind of."),
    (
        "Emil",
        "I forgot my other goal.$RIt's only a rumor so I'm not sure,$Rbut there's supposed to be a kind ghost who sells items.$RWell, I'm more interested in the ghost...",
    ),
    ("Marsha", "Oh, I've heard about that too."),
    (
        "Marsha",
        "I don't know the reason,$Rbut if you bring one earring for each ear,$Rshe'll give you lots of the castle's treasures!",
    ),
    (
        "Emil",
        "You've heard it too, Marsha.$RI'm curious, so maybe I'll go now.",
    ),
    ("Emil", "<name>,$Rwhat will you do?"),
];

pub(super) const E7_PRINCESS: &[Page] = &[
    ("Marsha", "If you two are going, I'm going too."),
    ("Emil", "Then let's all go see where that ghost is."),
    ("Emil", "Ah, um...$RH-hello."),
    (
        "Princess of the Fallen Kingdom",
        "Father and Mother are both here.$RToday is... a happy day.$ROh, Mother says she$Rhas lost her earring.$RPlease, go and find it for her...",
    ),
    ("Marsha", "I don't think our voices... reach her?"),
    (
        "Emil",
        "Yeah.$RBut she just said earring,$Rso she must be the one from the rumor you heard, Marsha.",
    ),
    (
        "Marsha",
        "Then the earring in the rumor$Ris this girl's mother's earring?",
    ),
    (
        "Emil",
        "But where could the earring be?$RSearching this huge castle for it would be hard.",
    ),
    ("Marsha", "Ah... maybe the earring is this?"),
    ("Emil", "Eh!? Why do you have it?"),
    (
        "Marsha",
        "Something was shining on the road on the way here, so I picked it up.$RLet me give it to the princess.",
    ),
    (
        "",
        "Gave the earring to the Princess of the Fallen Kingdom.",
    ),
    (
        "Princess of the Fallen Kingdom",
        "Oh, you found it. Thank you.$RHere, Mother.",
    ),
    (
        "Princess of the Fallen Kingdom",
        "Hehe...$RThis earring really suits$Rthat black dress, horns and wings...$RHehe, hehehe...",
    ),
    (
        "Princess of the Fallen Kingdom",
        "You there, as thanks I shall give you treasure from my castle.$RCome, choose.",
    ),
];

pub(super) const E7_GHOST: &[Page] = &[
    ("Emil", "Who'd have thought a ghost would ask for money..."),
    (
        "Emil",
        "It costs a bit, but getting a strong weapon$Rwill make fighting easier.",
    ),
    (
        "Marsha",
        "<name>,$Ryou're really strong,$Rso with a weapon that suits you$Ryou'd be even stronger.",
    ),
    (
        "Princess of the Fallen Kingdom",
        "Father and Mother are both here.$RToday is... a happy day.$ROh, Mother says she$Rhas lost her earring.$RPlease, go and find it for her...",
    ),
    (
        "Emil",
        "......$RLooks like we can't get anything out of this ghost...$RWill she stay like this forever...",
    ),
    ("Marsha", "......"),
    ("Emil", "Shall we head back?"),
    ("Marsha", "Yes, let's."),
    (
        "Emil",
        "How long ago did that princess live there, I wonder.$RIf her mother had black horns and wings, was she a Dominion?$RBut the princess seemed to be an Emil.$RWell, anyway, giving you treasure for collecting earrings,$Rwhat a kind ghost.$RShe does take your money, though...",
    ),
    ("Marsha", "True."),
    (
        "Marsha",
        "Undead Castle still has lots of terrible monsters,$Rso a ghost who sells items that help you fight$Ris a real help.",
    ),
    (
        "Emil",
        "Speaking of terrible monsters,$Rit seems a terrible monster we can't hope to beat yet$Ris lurking in Undead Castle.",
    ),
    (
        "Marsha",
        "You mean there's something like a boss of Undead Castle.$REmil? Don't go thinking of meeting it alone, okay?$RJeez, stop doing dangerous things.",
    ),
    (
        "Emil",
        "Yeah, I know, Marsha.$R<name>,$Ryou can't win yet at your strength,$Rbut give it a try someday.",
    ),
    (
        "Emil",
        "And,$R<name>,$Rfighting the monsters around Undead Castle and the Mystery Group Fortress$Rto get stronger is a good idea too.",
    ),
    ("Marsha", "......"),
    ("Marsha", "Aaaaaaaah!!"),
    ("Emil", "You scared me!$RWhat is it, Marsha?"),
    (
        "Marsha",
        "I forgot an errand Grandma gave me!$RAn important one about Acropolis's future!$RSo I have important business in Tonka$Rand have to go right now!$RSorry.",
    ),
    (
        "Marsha",
        "I have to get ready to travel,$Rso I'll take my leave here.",
    ),
    (
        "Marsha",
        "<name>,$Rlet's go adventuring together again sometime.",
    ),
    ("Marsha", "See you, Emil."),
    ("Emil", "Oh, right!$R<name>,"),
    (
        "Emil",
        "you should make a key contract with the \"Magic Butterfly\" here.$RWith a contract, you can use a \"Warp Key E\" or \"Time-Space Key EX\"$Rto come here any time.",
    ),
];

pub(super) const E7_CONTRACT: &[Page] = &[
    ("Magic Butterfly", "(...The contract is made.)"),
    (
        "Magic Butterfly",
        "(By using a \"Warp Key E\" or \"Time-Space Key EX\",$Ryou can reach this place in an instant...)",
    ),
    (
        "Emil",
        "I've still got things to look into, so I'll stay here a while.$RI'll probably be back soon.$RFor now there are lots of monsters here,$Rso you'd better go back to Fareast City.",
    ),
    ("Emil", "Good work.$RLooks like I got back first."),
    (
        "Emil",
        "I had a great time today! Thanks.$RAt the East Dungeon and Undead Castle this time$RMarsha and I helped you out a lot,$Rbut next time it'd be good to go and fight alone.",
    ),
    (
        "Emil",
        "And,$R<name>,$Rif you get a little stronger,$RI think you could go there too...",
    ),
    (
        "Emil",
        "Well, first I'd recommend fighting enemies in the East Dungeon, Undead Castle$Ror around Fareast City$Rto gain experience.",
    ),
];

pub(super) const E8_HEY: &[Page] = &[
    ("Emil", "Hey,$R<name>."),
    (
        "Emil",
        "I have things to do back in Uptown...$RHave you decided where you're going?",
    ),
];

pub(super) const E8_TOWER: &[Page] = &[
    ("Emil", "Then let me tell you about a good place."),
    (
        "Emil",
        "I don't know if you've been there,$Rbut from a town called \"Morg City\"$Ryou can reach a dungeon called the \"Tower of Light\".$RTry going there.",
    ),
    (
        "Emil",
        "Morg City is famous for its mines.$RI heard it recently became independent$Rthanks to its rich mining resources.",
    ),
    (
        "Emil",
        "And in the land of Morg City, lots of ancient-civilization$R\"machine\" technology remains.",
    ),
    (
        "Emil",
        "As for the Tower of Light,$Rlong ago they planned to build it with ancient \"machines\",$Rbut people left the tower halfway and only the machines stayed.",
    ),
    (
        "Emil",
        "Now it's a tower of only machines and monsters,$Rwhere adventurers go to hunt monsters.$RThe monsters and machines in the Tower of Light are pretty strong,$Rso it's a good place to test yourself.",
    ),
    (
        "Emil",
        "Also, my friends$R\"R'lyeh\" and \"Belial\" should be in Morg City now.$RRemember when I had that promise with R'lyeh?$RBelial was with her then,$Rand when I told them about you, they said they wanted to meet you.",
    ),
    (
        "Emil",
        "So if you meet them, talk to them.$RI'm sure they'll help you.$RThey're Dominions, so you'll know them right away.$RBelial is a Dominion boy with blue hair,$Rand R'lyeh is a Dominion girl with red hair.",
    ),
    (
        "Emil",
        "Oh! You remember from Undead Castle that attacking a monster$Rwith an element that matches well$Rdoes big damage, right?",
    ),
    (
        "Emil",
        "The Tower of Light is a dungeon with monsters of$Rall kinds of elements, so just like Light worked$Ragainst the Dark monsters in Undead Castle,$Rif you fight in a way that works against the enemy's element, you'll do fine there too.",
    ),
    ("Emil", "What do you say? Want to go?"),
];

pub(super) const E8_GO: &[Page] = &[
    ("Emil", "I knew you'd say that,$R<name>."),
    ("Emil", "Then let's go to Battleship Island together."),
];

// Stage 9

pub(super) const E9_READY: &[Page] = &[("Emil", "Are you ready to go to Morg City?")];

pub(super) const E9_BYE: &[Page] = &[
    (
        "Emil",
        "I'm going back to Uptown,$Rso say hi to Belial and R'lyeh for me.",
    ),
    (
        "Emil",
        "Oh, and since I'm the one who suggested Morg City this time,$RI gave your Morg entry permit to the border guard$Rand finished your boarding procedure.",
    ),
    ("Emil", "Take care out there."),
];

// Stage 10

pub(super) const E10_MEET: &[Page] = &[
    ("Belial", "Hm? ...Who are you?"),
    ("R'lyeh", "Ah~! Could you be$R<name>?"),
];

pub(super) const E10_FRIENDS: &[Page] = &[
    (
        "R'lyeh",
        "I knew it~ my hunch was right♪$RI heard about you from Emil, you know?$RThat there's a really reliable adventurer.",
    ),
    ("Belial", "I see, so you're the one Emil was talking about."),
    (
        "Belial",
        "Sorry. I'm Belial.$RI'm one of Emil's friends. Good to meet you.$RRight now I'm going around all kinds of dungeons$Rto gain strength so I can fight as a warrior on my own.",
    ),
    (
        "Belial",
        "Once I'm strong enough, I plan to go back to the Dominion World.$RThe Dominion World is still being invaded by the \"DEM\"$Rand keeps falling to ruin...$RWe're told to wander the three worlds seeking the power to win,$Rbut honestly I can't take it that easy...",
    ),
    (
        "R'lyeh",
        "Hey, should you be saying that in front of this one?",
    ),
    (
        "Belial",
        "Ah! No, sorry.$RI know now there are \"DEM\"$Rlike you too.$RL-let's drop this...",
    ),
    (
        "R'lyeh",
        "I'm R'lyeh.$RI'm Emil's friend too, and Emil and I have a bit of a special relationship♪",
    ),
    (
        "R'lyeh",
        "Just kidding, nice to meet you.$RMy goal is the same as Belial's.$RBut it's such a bother~ Strength, sure, but what am I supposed to do...$RI do want to protect my own world with my own power, at least.$RWell, I just enjoy looking around at things,$Rso I'm only tagging along.$RBelial and I just can't get rid of each other.",
    ),
    (
        "Belial",
        "Come to think of it, since when$Rhave R'lyeh and I been together...?",
    ),
    (
        "R'lyeh",
        "Oh? You don't remember?$RWell, never mind something from so long ago.$RIt's no wonder you forgot.",
    ),
    ("Belial", "Hmm...$RWell, whatever."),
    ("Belial", "So, what did you come here for?"),
    (
        "R'lyeh",
        "Emil told us, remember?$RAn adventurer will go to the Tower of Light soon,$Rso help them out.",
    ),
    (
        "Belial",
        "That's right.$RBy the way,$R<name>,$Ris this your first time here in Morg City?",
    ),
];

pub(super) const E10_MORG: &[Page] = &[
    ("R'lyeh", "Oh, is that so."),
    ("R'lyeh", "Then let me explain Morg City a little."),
    (
        "R'lyeh",
        "Morg City is a town on a small island$Rin the southwest of the Acronia continent.$RWhat Morg City is famous for is the mine in the middle of town.",
    ),
    (
        "R'lyeh",
        "The mine there has coal called \"Morg Coal\".$RTo put it simply, \"Morg Coal\" is fossil fuel.$RLooks like you don't need Morg Coal yet.",
    ),
    (
        "R'lyeh",
        "I'll tell you about it when you need it.$RBy the way, you can also buy Morg Coal at the refinery.$RThe price changes by date and day of the week,$Rso keep that in mind.",
    ),
    (
        "Belial",
        "People with know-how, like Blacksmiths,$Rcan dig it up themselves, apparently.",
    ),
    (
        "R'lyeh",
        "Also, most people in this town$Rare forced to live in poverty,$Rbut only the richest man in town, Diamant, lives in luxury.",
    ),
    (
        "R'lyeh",
        "He sells the plane tickets to the Tower of Light we're heading for.$RThe price is a bit high, which bugs me,$Rbut nobody in this town can defy Diamant, it seems.",
    ),
    (
        "Belial",
        "He's definitely hiding something.$RBut for getting there, we have no choice but to rely on him...",
    ),
    (
        "R'lyeh",
        "Right, the townspeople are poor$Rand only he lives in luxury,$Rthere's got to be something behind it.",
    ),
    ("R'lyeh", "Oh, sorry.$RI got off track."),
    ("R'lyeh", "Anyway, that's about it for Morg City."),
    (
        "Belial",
        "Then shall we go to the Tower of Light?$RShow us how strong you are.$RYou're strong, right?",
    ),
];

pub(super) const E10_TICKETS: &[Page] = &[
    ("Belial", "It's decided.$RCome on, let's hurry."),
    ("R'lyeh", "Hey, you're leaving me behind?$RHow cold."),
    (
        "Belial",
        "Do what you want.$RIt annoys me, but let's go buy tickets from Diamant.",
    ),
    (
        "R'lyeh",
        "Ah, about that, I heard from Emil earlier$Rand bought them already♪$RLook, three of them♪",
    ),
    (
        "Belial",
        "You meant to come along from the start, didn't you.",
    ),
    (
        "R'lyeh",
        "Of course~.$RIt's Emil's request, after all.$RI bought them as soon as I heard.",
    ),
    ("R'lyeh", "<name>,$RI bought yours too."),
    ("Belial", "Then,$R<name>,$Rtalk to me when you're ready."),
];

pub(super) const E10_READY: &[Page] = &[("Belial", "Are you ready?")];

pub(super) const E10_WAIT: &[Page] = &[("Belial", "Talk to me when you're ready.")];

pub(super) const E10_GO: &[Page] = &[("Belial", "Then let's head to the Tower of Light.")];

// Stage 11

pub(super) const E11_TOWER: &[Page] = &[
    ("Belial", "This is the Tower of Light!"),
    ("Belial", "Oh right, let me give you items to use here."),
    ("Belial", "This scroll is..."),
    ("Belial", "What, you already got one from Emil and used it?"),
    (
        "Belial",
        "Then no need to explain.$RTry using each one on enemies that its element matches well.",
    ),
];

pub(super) const E11_GO: &[Page] = &[("Belial", "Then let's go!")];

// Stage 12: the Tower of Light return talks, then Belial in Morg City

pub(super) const E11_BACK: &[Page] = &[
    (
        "Belial",
        "<name>.$RJust like Emil said, you learn really fast.$RYou're something else.",
    ),
    (
        "R'lyeh",
        "Yes, they still lack some battle knowledge,$Rbut they're growing incredibly fast while fighting.",
    ),
    (
        "R'lyeh",
        "Oh, right.$RInside the tower live monsters far stronger$Rthan the ones we just fought.",
    ),
    (
        "R'lyeh",
        "So,$R<name>,$Rlet me tell you something really useful.",
    ),
    (
        "R'lyeh",
        "A Merchant in Tower A of the Tower of Light$Rapparently sells strong armor.",
    ),
    (
        "R'lyeh",
        "If you put that armor on,$Ryou'll fight even better, don't you think?",
    ),
    (
        "Belial",
        "Right.$R<name>$Ris already strong enough,$Rand with armor to strengthen yourself more,$Ryou could fight even stronger monsters.",
    ),
    (
        "Belial",
        "Oh yeah, there's a story about the Tower of Light.$RLong ago, to build this huge tower, the \"Tower of Light\",$Rpeople made and ran many machines.",
    ),
    (
        "Belial",
        "But a fortress the DEM rode in to invade, Machine Fortress Maimai,$Rdestroyed the Tower of Light,$Rand the people fled, so the machines left behind$Rwander the Tower of Light.",
    ),
    (
        "Belial",
        "The Tower of Light is a great building made by people long ago,$Rbut now monsters live in it$Rand it's become a dangerous tower.",
    ),
    (
        "Belial",
        "Somewhere in this Tower of Light$Ra terribly strong monster lurks.$RA friend of mine got beaten to a pulp by it before.",
    ),
    (
        "Belial",
        "You may be nowhere near strong enough yet,$Rbut when you get strong someday, give it a try.$RI plan to take it on someday too.$RBut now isn't the time.",
    ),
    (
        "R'lyeh",
        "I've heard about it too.$RIt's beaten lots of adventurers.$RBut they say you only meet it if you're lucky.",
    ),
    (
        "Belial",
        "Well,$R<name>$Rmight be able to take it on soon.$RAlright! Time to head back to Morg City.",
    ),
    (
        "R'lyeh",
        "Oh, I know!$R<name>,$Ryou should make a key contract with the \"Magic Butterfly\" here.$RWith a contract you can use a \"Warp Key E\" or \"Time-Space Key EX\"$Rto come here any time.",
    ),
    ("R'lyeh", "Let's make the contract right away."),
    ("Magic Butterfly", "(...The contract is made.)"),
    (
        "Magic Butterfly",
        "(By using a \"Warp Key E\" or \"Time-Space Key EX\",$Ryou can reach this place in an instant...)",
    ),
    ("R'lyeh", "Looks like the contract worked."),
    ("R'lyeh", "Now let's go back to Morg City."),
    (
        "Belial",
        "That was good training today.$RWith that much skill,$Reven on your own$Ryou can fight the monsters of the Tower of Light.",
    ),
    (
        "R'lyeh",
        "Yes, and with your skill now,$Rgrowing by fighting the monsters of the Tower of Light$Rmight be the shortcut to growing as an adventurer.",
    ),
    (
        "R'lyeh",
        "Today was really fun.$RLet's go adventuring together again♪$RWhere should we go next~.",
    ),
    (
        "Belial",
        "Oh yeah, have you heard?$RWhen I went to Uptown before, I heard something like an animal's cry$Rfrom a trash can in town.",
    ),
    (
        "Belial",
        "I was in a hurry then so I didn't check,$Rbut if you have time,$Rcould you look in the trash cans of Uptown?",
    ),
    (
        "Belial",
        "It might be a coincidence or I misheard,$Rbut please take a look just in case.$RI'm counting on you.",
    ),
    (
        "Belial",
        "If it really is an animal, maybe you can tame it$Rand make it a partner.",
    ),
];

pub(super) const E12_YO: &[Page] = &[
    ("Belial", "Yo,$R<name>!"),
    (
        "R'lyeh",
        "Oh, right!$R<name>,$Rhave you decided where to go next?",
    ),
    (
        "R'lyeh",
        "Belial and I are going around$Rdungeons again from now.",
    ),
    ("R'lyeh", "But... aren't you getting tired of it, Belial?"),
    (
        "Belial",
        "Don't be stupid.$RThere's no getting tired when you're building strength.",
    ),
    (
        "Belial",
        "I'll get strong... strong enough to beat$Rthose \"DEM\"... on my own... as soon as I can...!",
    ),
    (
        "R'lyeh",
        "Ah~ jeez, getting all heated.$RRushing won't make you stronger, you know?",
    ),
    ("Belial", "Tch... I know that!"),
    ("R'lyeh", "Ah~, sorry.$RSo, have you decided where to go?"),
];

pub(super) const E12_TONKA: &[Page] = &[
    (
        "R'lyeh",
        "Then I've got a place to recommend.$RIt's a small island called Tonka,$Ra fun place where they remodel flying gardens.$RLooks like you'll need that kind of thing soon, right?",
    ),
    ("R'lyeh", "......$R........."),
    ("R'lyeh", "Eh... Marsha is in Tonka right now on business?"),
    ("Belial", "Good timing.$RIt's a help if she's in Tonka."),
    (
        "Belial",
        "To get from Morg City to Tonka$Ryou have to go through Markt's Dock$Rin Iron South City.",
    ),
    (
        "Belial",
        "Iron South City, by the way,$Ris a very famous mining city on the Acronia continent.",
    ),
    (
        "Belial",
        "Backed by its rich resources,$Rit's said to have the strongest army in the world.",
    ),
    (
        "Belial",
        "Iron South City is split into an upper and a lower level,$Rand the lower level has the entrance$Rto a dungeon called the South Dungeon, for skilled adventurers.",
    ),
    (
        "Belial",
        "Go straight from the South Dungeon entrance$Rand Markt's Dock is on the way.",
    ),
    (
        "Belial",
        "You might worry that a dock inside a dungeon$Rwould get attacked by monsters,$Rbut no monsters appear around the dock, so don't worry.",
    ),
    ("Belial", "What do you say? Going to Tonka?"),
];

pub(super) const E12_PERMIT: &[Page] = &[
    ("R'lyeh", "Oh?$RYou don't have an entry permit for Tonka."),
    ("R'lyeh", "Then...$RHere!"),
    (
        "R'lyeh",
        "That's a \"Tonka Entry Permit\".$RA present from us.",
    ),
    ("R'lyeh", "Take care."),
];

// Stage 13

pub(super) const E13_MEET: &[Page] = &[
    (
        "Marsha",
        "Huh...$R<name>!?$RWhat are you doing here?$RIsn't Emil with you?",
    ),
    ("", "<name> told her what happened in Morg City."),
    ("Marsha", "I see."),
    (
        "Marsha",
        "You've become strong enough to fight in the Tower of Light.$RYou really grow fast.",
    ),
    (
        "Marsha",
        "Next time you see Emil, tell him about the Tower of Light.$RHe'll be thrilled, I promise.",
    ),
    (
        "Marsha",
        "By the way,$R<name>,$Rdo you have business in Tonka?",
    ),
];

pub(super) const E13_TONKA: &[Page] = &[
    (
        "Marsha",
        "Ah~ R'lyeh did.$RAnd a flying garden to Iron South had left,$Rso it worked out.",
    ),
    (
        "Marsha",
        "Well, my business is done,$Rand since we ran into each other like this,$Ras a special favor I'll explain Tonka and Iron South$Rto you, beginner adventurer♪",
    ),
    (
        "Marsha",
        "First Iron South.$RIron South is a region in the south of the Acronia continent,$Rfamous for Iron City.",
    ),
    (
        "Marsha",
        "Iron City is split into an upper and a lower level.$RThere's a place called the \"Great Forge\"$Rwhere they strengthen your equipment.$RGo there if you get the chance.",
    ),
    (
        "Marsha",
        "Next, Tonka here.$RTonka is an island you can reach by flying garden from Iron South.$RIts official name is \"Workshop City Tonka City\".",
    ),
    (
        "Marsha",
        "There are many workshops here that study rare marionettes$Rand remodel flying gardens.",
    ),
    (
        "Marsha",
        "And Tonka was$Roriginally an island of Iron South.$RRecently it's been trying to become independent,$Rand relations with Iron South are getting tense.$RI hope things go in a direction that makes everyone happy.",
    ),
    ("Marsha", "That's about it for Tonka and Iron South."),
    (
        "Marsha",
        "By the way,$R<name>,$Rare you interested in remodeling your flying garden?$RYou are, right!? R'lyeh recommended it too!",
    ),
];

pub(super) const E13_REGISTER: &[Page] = &[
    (
        "Marsha",
        "Hehehe, I knew it.$RIf you have a flying garden,$Rof course you're interested.",
    ),
    (
        "Marsha",
        "You can only remodel after registering your flying garden.",
    ),
    (
        "Marsha",
        "You can register at the Tonka government office,$Rbut this time I could register it for you as a special favor?",
    ),
];

pub(super) const E13_REGISTERED: &[Page] = &[("Marsha", "Oh?$RYou already registered it.")];

pub(super) const E13_REMODEL: &[Page] = &[
    ("Marsha", "Now, the main topic."),
    (
        "Marsha",
        "To put it simply,$Rremodeling your flying garden$Rlets you travel to all kinds of towns.",
    ),
    (
        "Marsha",
        "But you can't go just anywhere;$Rbasically only places with an airport.",
    ),
    (
        "Marsha",
        "Also, entering a country's territory without permission$Ris against the law, so be careful.$RIf you go to a country you aren't registered in,$Ryou must land before it and go through proper procedure.",
    ),
    (
        "Marsha",
        "Remodeling is done by \"Meister Serena\",$Rnext to me,$Rso talk to her when you want to remodel.",
    ),
    ("Marsha", "She'll teach you all sorts of things♪"),
    (
        "Marsha",
        "As for what you need for remodeling,$Rif you ask the craftsmen here$Rthey'll tell you what you need.",
    ),
    (
        "Marsha",
        "You can make the things yourself by synthesizing what you gather.$RBut the quickest way of all is to buy them!",
    ),
    (
        "Marsha",
        "I heard a rumor that someone called the \"Black Marketeer\" sells them,$Rbut it's too expensive$Rfor ordinary people... I can afford it, though.$RYou could also check the \"stalls\"$Rin big towns like Acropolis City.",
    ),
    (
        "Marsha",
        "If you're lucky, people with Merchant jobs$Rmight sell at fair prices.$RAs a new adventurer you probably don't have much money,$Rso look around there.",
    ),
    (
        "Marsha",
        "Oh, and if you make a flight sail by remodeling,$Rhere's how to set it.",
    ),
    (
        "Marsha",
        "Operate the helm of your flying garden, choose \"Remodel Flying Garden\"$Rand put the \"Flight Sail\" in to set it.",
    ),
    (
        "Marsha",
        "Easy, right?$RTry it on your flying garden after remodeling.",
    ),
    ("Marsha", "And one more important thing."),
    (
        "Marsha",
        "To travel by flying garden$Ryou need five Morg Coal, a fossil fuel.$RLoading five Morg Coal into your flying garden as fuel$Rlets you travel by flying garden.",
    ),
    (
        "Marsha",
        "Just five Morg Coal as fuel$Rand you can fly to all sorts of towns in one go.",
    ),
    (
        "Marsha",
        "It's really important for flying garden travel,$Rso remember what I just said.",
    ),
    (
        "Marsha",
        "Well then, here! Take this.$RA present from me$Rto <name>!$RTake it.",
    ),
];

pub(super) const E13_COAL: &[Page] = &[
    (
        "Marsha",
        "After you remodel your flying garden,$Ruse it to travel to other towns.",
    ),
    (
        "Marsha",
        "But the Morg Coal I gave you is only enough for one trip,$Rso check your destination before you go.",
    ),
    (
        "Marsha",
        "Also, I heard a little rumor:$Rif you wear a certain item when you remodel your flying garden,$Rsomething strange happens.",
    ),
    (
        "Marsha",
        "I don't know which item it is,$Rso if you find out, I'd love it if you told me.",
    ),
    (
        "Marsha",
        "Oh, right.$RThis is becoming a bit of a problem in many places, but$R<name>,$Rhave you heard this?",
    ),
    (
        "Marsha",
        "A cute girl called \"Princess Sen\"$Ris troubling adventurers with selfish demands.",
    ),
    (
        "Marsha",
        "Maybe if you grant her wishes$Ryou'll get some amazing treasure!",
    ),
    ("Marsha", "...Just kidding♪"),
    (
        "Marsha",
        "Well, maybe she really is in trouble,$Rso if you see her, talk to her.",
    ),
    (
        "Marsha",
        "Now, my business is done,$Rso I think I'll go back to Uptown.$RI wonder where Emil went.$RAh, but Grandma said she had something for me again...",
    ),
    ("Marsha", "<name>,$Rwhat will you do now?"),
];

pub(super) const E13_BYE: &[Page] = &[
    (
        "Marsha",
        "I see.$RWell, it's not something you have to decide right away.$RTaking your time to think it over might be good.",
    ),
    (
        "Marsha",
        "Well then, I'm getting ready to go home,$Rso see you again.",
    ),
];

pub(super) const E13_DONE: &[Page] = &[
    ("Marsha", "Phew, there... done!"),
    (
        "Marsha",
        "I'm ready to go home,$Rso I'll head back to Uptown soon.",
    ),
    (
        "Marsha",
        "Oh right,$R<name>,$Ryou haven't decided where to go next, have you?",
    ),
];

pub(super) const E13_MAIMAI: &[Page] = &[
    ("Marsha", "Then go to Maimai Island,$Rclose to here."),
    (
        "Marsha",
        "Maimai Island has a famous place called the Maimai Ruins.$RLots of people camp there to worship.",
    ),
    (
        "Marsha",
        "And I heard a rumor that someone is recruiting$Ran expedition to investigate the Maimai Ruins. If you get the chance,$Rat least hear them out.",
    ),
    (
        "Marsha",
        "Also, lots of adventurers train in the ruins$Rby hunting monsters.$RYou have to be pretty strong$Rto beat the monsters in the Maimai Ruins,$Rbut I'm sure you'll be fine.",
    ),
    (
        "Marsha",
        "And if you can easily beat the Maimai Ruins monsters,$Rthen even if the DEM from the old stories invaded again,$Ryou'd beat them for us, right?",
    ),
    (
        "Marsha",
        "Just kidding. Ever since the DEM invaded the Acronia continent long ago,$Rit's been peaceful, so that'll never happen.$RWell, if you have time, why not go?$RA flying garden to Maimai Island should fly from the airport here.",
    ),
    ("Marsha", "Will you go to the Maimai Ruins?"),
];

pub(super) const E13_GO: &[Page] = &[
    ("Marsha", "Then take care, off you go."),
    (
        "Marsha",
        "I have to attend an Acropolis City meeting$Rat Grandma's now,$Rso if you find Emil somewhere, say hi for me♪",
    ),
    (
        "Marsha",
        "Um~ also, at the Maimai Ruins there should be$Ra Titania boy called \"Titus\".",
    ),
    (
        "Marsha",
        "He contacted me before about where some key was$Rand said he'd be on Maimai Island for a while, so maybe go meet him.",
    ),
    (
        "Marsha",
        "\"Titus\" seems to be having a hard time too,$Rso if you lend him a hand, I think he'll be glad.",
    ),
];

// Stage 14

pub(super) const E14_PARTISAN: &[Page] = &[
    (
        "Titus",
        "Ugh...$RAs I thought, alone I'm no match for the \"Partisan\"...",
    ),
    (
        "Titus",
        "Damn it, without the key to the Tower to the Heavens$RI can't return to the Titania World.",
    ),
    ("Titus", "Hm... you're an adventurer... are you?"),
];

pub(super) const E14_FAVOR: &[Page] = &[
    ("Titus", "...I see. Forgive me."),
    ("Titus", "I don't recognize your face."),
    (
        "Titus",
        "Is this your first time here?$RNo, forgive me, I haven't introduced myself.",
    ),
    ("Titus", "I am Titus.$RA Titania, as you can see."),
    ("Titus", "Your name is...$R<name>, then."),
    (
        "Titus",
        "<name>,$Rdid you come to Maimai Island for some purpose?$RI see, Marsha recommended the Maimai Ruins to you...$RThen you know Marsha.",
    ),
    ("Titus", "I see... then you know Belial and R'lyeh as well."),
    (
        "Titus",
        "I see. When I met R'lyeh earlier,$Rshe said she'd made friends with an interesting, skilled adventurer.$RWas that you?",
    ),
    (
        "Titus",
        "Well, if you are a friend of theirs, I'm glad to know you.",
    ),
    (
        "Titus",
        "Now that I think of it,$R<name>,$Ryou said this is your first time on Maimai Island.",
    ),
    ("Titus", "Then let me explain this island briefly."),
    (
        "Titus",
        "Maimai Island is a small island$Rin the southeast of the Acronia continent.",
    ),
    ("Titus", "Baobab trees grow all over the island, see?"),
    (
        "Titus",
        "The flying garden you rode here$Ris made from those baobab trees.",
    ),
    (
        "Titus",
        "The part of the island where the baobabs grow thickest is the$R\"Baobab Forest\". If you rest in the forest guild's hut,$Ryou can go to the \"Baobab Forest\" at night.",
    ),
    (
        "Titus",
        "There's a rumor that from the Baobab Forest$Ryou can reach a place called the \"Oracle's Wind Cave\".",
    ),
    (
        "Titus",
        "And then the Maimai Ruins$Rthat Marsha recommended to you.",
    ),
    (
        "Titus",
        "Strong monsters do live in those ruins,$Rso many strong adventurers go there to hunt.$RBefore going into the ruins, I recommend making a key contract$Rwith the \"Magic Butterfly\" in front of them.",
    ),
    ("Titus", "That's about it for Maimai Island."),
    ("Titus", "......$R<name>,$RI have a favor to ask."),
    (
        "Titus",
        "Would you come to the Maimai Ruins with me?$RThe children of Titania are given a trial.$RThe details aren't told... or rather,$Rit's closer to not being able to remember... but I believe$Rthis trial is to return to the Titania World on our own.$RTo overcome this trial, I must go$Rto the \"Tower to the Heavens\".",
    ),
    (
        "Titus",
        "But the tower is locked.$RI came to this island looking for that key.",
    ),
    (
        "Titus",
        "The \"Key to the Tower to the Heavens\" can be obtained$Rfrom a monster in the ruins called the \"Partisan\",$Rand it opens the entrance to the \"Tower to the Heavens\",$Rwhich connects to my home, the Titania World.",
    ),
    (
        "Titus",
        "...I hate to admit it, but I can't beat the \"Partisan\" alone.$RWe've only just met, but$Rwould you defeat the \"Partisan\" of the Maimai Ruins with me?",
    ),
    (
        "Titus",
        "If I could, I'd throw the trial away;$Rthere's something I must do,$Rbut I'm not strong enough now... I need to overcome this trial$Rand gain power, no matter what.",
    ),
    ("Titus", "If only I were stronger, \"Tita\" would..."),
];

pub(super) const E14_THANKS: &[Page] = &[
    ("Titus", "Really!"),
    (
        "Titus",
        "Thank you so much.$RIf you're the skilled adventurer R'lyeh spoke of,$RI can rest easy.",
    ),
    (
        "Titus",
        "But the monsters in the ruins are truly fierce,$Rso don't neglect your preparations.",
    ),
    (
        "Titus",
        "Talk to me again when you're ready.$RThen we'll go to the Maimai Ruins together.",
    ),
];

pub(super) const E14_READY: &[Page] = &[("Titus", "Are you ready?")];

pub(super) const E14_WAIT: &[Page] = &[("Titus", "Talk to me when you're ready.")];

pub(super) const E14_GO: &[Page] = &[
    (
        "Titus",
        "Then let's go.$RBy the way, you seem very used to fighting. Did someone teach you?$R......$R...What!? Emil...? To hear that name$Rin a place like this...",
    ),
    (
        "Titus",
        "One warning: don't get involved with him.$RDon't blame me if your heart gets broken like my sister's...",
    ),
    ("Titus", "...S-sorry, I said too much.$RLet's go."),
];

// Stage 15: the Mai Mai Ruins return talks, the way to the Water Layer, then Titus there

pub(super) const E14_KEY: &[Page] = &[
    ("Titus", "Thank you, I've received it."),
    (
        "Titus",
        "But$R<name>,$Ryou were a more skilled adventurer than I imagined.",
    ),
    (
        "Titus",
        "The adventurer R'lyeh spoke of is surely you.$RYou really saved me. I won't forget this.",
    ),
    (
        "Titus",
        "This key was the only key into the Tower to the Heavens.$RNow I can safely enter the tower and return to the Titania World.",
    ),
    (
        "Titus",
        "Oh yes,$Rlet me tell$R<name>$Rsomething useful as thanks.",
    ),
    (
        "Titus",
        "In the Maimai Ruins we just went to,$Rthere still live savage monsters$Rwe can't touch with our strength.",
    ),
    (
        "Titus",
        "But$R<name>,$Rif you hone your strength further,$Rthe day you can beat them isn't far off.",
    ),
    (
        "Titus",
        "The way you are now, fighting the Maimai Ruins monsters$Rwill hone your skills and make you even stronger!!",
    ),
    (
        "Titus",
        "Also, I haven't been there myself yet, but$Rthere's said to be a dungeon called the \"Dimension Dungeon\"$Rthat suddenly appears in dungeons everywhere$Rwhen dimensions become unstable.",
    ),
    (
        "Titus",
        "The monsters inside the Dimension Dungeon$Rlook the same as in ordinary dungeons$Rbut are said to be overwhelmingly stronger.",
    ),
    (
        "Titus",
        "But you can't enter the Dimension Dungeon$Rwithout a \"Dimension Stabilizing Stone\".",
    ),
    (
        "Titus",
        "This is what I found out myself:$Rit seems the \"Dimension Stabilizing Stone\"$Rneeded to enter the Dimension Dungeon can be made.",
    ),
    (
        "Titus",
        "And a man in Uptown called \"Dr. Dim\",$Rwho studies Dimension Dungeons,$Rknows how to make the \"Dimension Stabilizing Stone\".",
    ),
    (
        "Titus",
        "Well, if$R<name>$Ror I went to a Dimension Dungeon now,$Rwe'd only be beaten back.",
    ),
    (
        "Titus",
        "When you get even stronger than now,$Rit'd be good to go to the Dimension Dungeon and hone yourself.",
    ),
    (
        "Titus",
        "Oops, forgive me,$Rthat got long.$RAs soon as I'm ready to go back, I'll climb the Tower to the Heavens$Rand return to the Titania World.",
    ),
    ("Titus", "You really saved me. I'm grateful.$RThank you."),
    (
        "Titus",
        "I'm heading to the Tower to the Heavens now.$R<name>,$Ryou have any plans to go somewhere?",
    ),
];

pub(super) const E14_VISIT: &[Page] = &[
    (
        "Titus",
        "If you like,$Rwhy not come visit the Titania World with me?",
    ),
    (
        "Titus",
        "I couldn't have gotten this key alone.$RYou have at least the right to come along.",
    ),
    (
        "Titus",
        "Well, even if we go, transport is limited,$Rso the places we can stop at are limited.$RWhat do you say?",
    ),
    (
        "Titus",
        "<name>,$Rwith your skill, if you get a little stronger$Ryou can fight the monsters of the Titania World just fine,$Rso I can introduce you without worry...",
    ),
    (
        "Titus",
        "Let me thank you for finding the key.$RI won't force you, but how about it?",
    ),
];

pub(super) const E14_NOT: &[Page] = &[
    ("Titus", "I see."),
    (
        "Titus",
        "I really want to thank you,$Rso talk to me again if you like.",
    ),
];

pub(super) const E14_TOWER: &[Page] = &[
    ("Titus", "Then first, to the Tower to the Heavens."),
    ("Titus", "This is the Tower to the Heavens."),
    (
        "Titus",
        "Here, using the key you found,$Rwe can go to the Titania World.$RThey say it connects to the Dominion World too... whether that's$Rtrue, I don't know.",
    ),
    (
        "Titus",
        "First, the place we go from the Tower to the Heavens$Ris called the \"Water Layer\".",
    ),
    (
        "Titus",
        "The Water Layer is$Ran island where mermaids live, a race that doesn't$Rlike outsiders.",
    ),
    (
        "Titus",
        "If you enter without permission you'll be thrown in jail,$Rso be careful.",
    ),
    ("Titus", "But don't worry, you're with me, so it's fine."),
    (
        "Titus",
        "Then let's go inside to head for the Titania World.",
    ),
    ("Titus", "...Ugh, damn.$R<name>,$Rcan you hear me?"),
    (
        "Titus",
        "I'm sorry.$RThe door closed by malfunction before I got in...",
    ),
    (
        "Titus",
        "<name>,$Rcan you work the device near you$Rand open the door from your side?",
    ),
    (
        "",
        "Beep...$R......$R.........$R............$RAccess successful.$RTransferring to Titania World.",
    ),
    ("Titus", "Hm! Hey, what happened! Is something wrong!?"),
    ("Titus", "..........!"),
    ("Titus", "......!"),
    ("Titus", "......"),
    ("Lookout Mermaid", "Halt!$RCome no closer!"),
    (
        "Lookout Mermaid",
        "Listen. Go back$Rto your own world as you are.",
    ),
    ("Lookout Mermaid", "Then nothing will be done to you."),
    (
        "Lookout Mermaid",
        "...You do not heed the warning.$RIt cannot be helped.$RSeize this intruder!!",
    ),
    ("Tea Tree", "Hey you, you okay?"),
    (
        "Tea Tree",
        "My, you sure got treated awful.$RAha, ahahahaha!",
    ),
    (
        "Tea Tree",
        "Now, don't make that angry face!$RI came to save you!",
    ),
    (
        "Tea Tree",
        "This cave must be hard for you land creatures, right?$RI'll let you out of the water prison,$Rso first get out of this cave!",
    ),
    (
        "Tea Tree",
        "Listen, don't let the other mermaids find you.$RIf they find you, they'll throw you back in this prison.",
    ),
    ("Tea Tree", "And drink this!$RIt's my tears!"),
    ("", "Gulp, gulp, gulp!"),
    ("Tea Tree", "You drank it!"),
    (
        "Tea Tree",
        "Drink that and for a little while you won't have trouble breathing,$Rso run while it lasts!",
    ),
    ("Tea Tree", "Now, go!"),
    ("Titus", "<name>!"),
    ("Titus", "Sorry! It took me a while to get into the tower."),
    (
        "Titus",
        "Who'd have thought they sold the \"Key to the Tower to the Heavens\" at a stall...$RI never thought of that...",
    ),
    ("Titus", "Anyway, where have you been all this time?"),
];

pub(super) const E14_PRISON: &[Page] = &[
    (
        "Titus",
        "...I see, you were in the water prison, so I couldn't find you.$RWell done getting out of it.",
    ),
    (
        "Titus",
        "But the mermaids hate outsiders$Reven more than I thought.$RIf they hadn't known me, I might have been in danger too.",
    ),
    (
        "Titus",
        "I'm sorry you came all this way, but I'd better$Radvise you to go back to the Emil World.",
    ),
    ("Titus", "But there's one problem."),
    (
        "Titus",
        "To go from the Water Layer to the Tower to the Heavens$Ryou need the mermaids' trust.$RThe perfect thing for that is \"Pearls\".",
    ),
    (
        "Titus",
        "You can't go unless you collect \"Pearls\"$Rand give them to the \"Pilot\".",
    ),
];

pub(super) const E14_PEARLS: &[Page] = &[
    (
        "Titus",
        "The pearls are in the most dangerous place in the Water Layer,$Rthe \"Undersea Cave\".",
    ),
    (
        "Titus",
        "The Undersea Cave has many monsters$Rstronger than the ones in the Maimai Ruins.",
    ),
    (
        "Titus",
        "Alone, my chances of coming back$Rwith pearls are almost zero.",
    ),
    (
        "Titus",
        "I'm sorry, but would you come to the Undersea Cave with me?",
    ),
];

pub(super) const E14_COME: &[Page] = &[
    (
        "Titus",
        "Thank you.$RI thought you'd answer that way,$R<name>.",
    ),
    (
        "Titus",
        "And with your skill now,$R<name>,$Ryou can fight the Undersea Cave monsters$Ron equal terms.",
    ),
    (
        "Titus",
        "Then I'll wait in front of the Undersea Cave.$RTalk to me when you're ready.",
    ),
];

pub(super) const E15_READY: &[Page] = &[("Titus", "Are you ready?")];

pub(super) const E15_WAIT: &[Page] = &[("Titus", "Talk to me when you're ready.")];

pub(super) const E15_GO: &[Page] = &[("Titus", "Then let's go.")];

// Stage 16

pub(super) const E16_PEARLS: &[Page] = &[
    ("Titus", "We got the pearls safely.$RWell done."),
    ("Titus", "But$R<name>,$Ryou adapt so well..."),
    ("Titus", "Quite unlike a certain Emil."),
    (
        "Titus",
        "Power isn't something you can bring out by yourself alone.$R<name>,$Rlet me teach you something a step further.",
    ),
    (
        "Titus",
        "<name>,$Rhave you ever wanted to strengthen$Rthe weapons and armor you wear?",
    ),
];

pub(super) const E16_FORGE: &[Page] = &[
    (
        "Titus",
        "In fact, you can strengthen your own weapons and armor.$RThis is called \"Equipment Reinforcement\".",
    ),
    (
        "Titus",
        "Equipment Reinforcement means$Rforging equipment such as weapons, armor and DEM parts,$Rto add all kinds of abilities, like raising attack$Ror raising the wearer's HP.",
    ),
    (
        "Titus",
        "From what I've heard,$Rseveral people can do Equipment Reinforcement,$Rand it can be done at the \"Great Forge Reception\" in Iron City.",
    ),
    (
        "Titus",
        "I also heard that there are weapons and armor$Rin this world that you can only get$Rby reinforcing them.",
    ),
    (
        "Titus",
        "But I heard the one selling those weapons and armor$Rlooks like a monster.$RA monster selling weapons and armor to adventurers?$RUnthinkable.",
    ),
    (
        "Titus",
        "From what I heard, that monster$Ris on B4F of the \"Continental Cave\".",
    ),
    (
        "Titus",
        "And there's more to this story:$Rall the weapons and armor it sells$Rare said to be cursed...",
    ),
    (
        "Titus",
        "Cursed items, of course, don't work at all$Rwhen equipped and are meaningless,$Rbut if you reinforce those cursed items,$Rthey become very powerful weapons and armor.",
    ),
    (
        "Titus",
        "That's all I know.$RIf you ever get the chance to go to the Continental Cave,$Rwould you check it out once?$RThe great city of the Titania World, \"El Ciel\",$Ralso has a place that can reinforce,$Rbut without a ship we can't go there now.$RThat got long.",
    ),
];

pub(super) const E16_PILOT: &[Page] = &[("Pilot", "Oh, pearls...!$RLucky, I want them!")];

pub(super) const E16_RIDE: &[Page] = &[
    ("Pilot", "Wow, thanks!$RYou're actually a good one!"),
    ("Pilot", "As a special favor, I'll let you on this boat!"),
    (
        "Pilot",
        "Wanna ride?$RI'll take you to Tower to the Heavens Island♪",
    ),
];

// Stage 17

pub(super) const E17_BYE: &[Page] = &[
    (
        "Titus",
        "I really caused you a lot of trouble.$RBut$R<name>,$Ryou really are strong.",
    ),
    (
        "Titus",
        "Haven't you gotten even stronger since we went to the Maimai Ruins together?",
    ),
    (
        "Titus",
        "Back then I told$R<name>$Rit was too early to go to the Dimension Dungeon,$Rbut now you might fight just fine.",
    ),
    (
        "Titus",
        "Now, you'd better go back to the Emil World.$RCome to think of it, R'lyeh said she was going to \"Uptown\"$Rwith Belial to meet him...$RIf everyone is in Uptown, give them my regards.",
    ),
    (
        "Titus",
        "It was only a short time, but I'll never forget our adventure together.$RThank you for everything. Let's adventure together again sometime.",
    ),
    (
        "Titus",
        "I have something to look into in the Titania World.$RA way to bring my sister \"Tita\" back to how she was...$RI'll find it another way than he did.",
    ),
    (
        "Titus",
        "...Once that's done, I plan to come back to the Emil World.$RUntil then.",
    ),
    (
        "Dominion Man",
        "Huff... huff...$RI-I have to tell Belial, quick...",
    ),
    ("Belial", "Hm...?$RIf it isn't <name>."),
    (
        "Belial",
        "Something terrible is happening in my homeland, I have to hurry back!$RSorry, let's talk properly another time...",
    ),
];
