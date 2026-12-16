//! World in Motion (Main Story navi events 2-5): the original dialog pages, `(speaker, text)` with `$R` line
//! breaks and `<name>` for the PC. An empty speaker is narration.

use crate::main_story::Page;

// Event 2, opening

pub(super) const PRIMULA: &[Page] = &[
    ("Primula", "Oh, <name>."),
    (
        "Primula",
        "If you're here all by yourself......$Rdon't tell me you're planning$Rto go to the Dominion World alone?",
    ),
    ("Primula", "That face...... I knew it."),
    (
        "Primula",
        "I've heard that things are bad$Rin the Dominion World too.$RWhich is all the more reason I can't let you go alone.",
    ),
    ("Primula", "At least take some capable companions with you!"),
    (
        "Primula",
        "Come on, you've got$REmil and Marsha, such reliable friends!$RI'm sure they'll be a great help♪",
    ),
    (
        "Primula",
        "Besides, I bet there are tough monsters in the Dominion World.$RFirst, get yourself some strong gear and prepare properly!",
    ),
    (
        "Primula",
        "Emil might be in Uptown.$RWhy don't you talk to him first♪",
    ),
    ("Primula", "What do you say?$RShall I take you to Uptown?"),
];

pub(super) const PRIMULA_NOT_YET: &[Page] = &[(
    "Primula",
    "Alright,$Rthen just call me when you want to go back to Uptown.",
)];

pub(super) const PRIMULA_GO: &[Page] = &[("Primula", "Alright,$Rlet me show you the way then♪")];

pub(super) const EMIL_UPTOWN: &[Page] = &[
    ("Emil", "Hey, <name>."),
    ("Emil", "What's wrong? You're in such a hurry."),
];

pub(super) const EMIL_BELIAL: &[Page] = &[
    ("Emil", "What!?$RBelial's homeland is in trouble......"),
    (
        "Emil",
        "Belial's homeland is in the Dominion World,$Rand that world has been locked in a struggle with DEM for ages.$RAnd on a global scale, at that......",
    ),
];

pub(super) const EMIL_DEM_THREE_RACES: &[Page] = &[
    (
        "Emil",
        "......Ah, sorry!$RYou wouldn't know what DEM means, would you.",
    ),
    (
        "Emil",
        "DEM is a race with mechanical bodies.$RThey're a race full of mysteries. Apart from their human form,$Rwhere they come from and why they attack the Dominions$Rhave never been figured out.",
    ),
];

pub(super) const EMIL_DEM_FOR_A_DEM: &[Page] = &[
    (
        "Emil",
        "......Ah, sorry!$RLumping all DEM together like that would be confusing, huh.",
    ),
    (
        "Emil",
        "The DEM I'm about to talk about$Rare strictly the DEM of the Dominion World,$Rso please don't take it the wrong way......",
    ),
    (
        "Emil",
        "The DEM of the Dominion World are extremely aggressive,$Rand they've been fighting the Dominion race$Rfor ages, trying to conquer them.",
    ),
    (
        "Emil",
        "I hear nobody has figured out yet$Rwhere they come from or why they attack the Dominions.",
    ),
];

pub(super) const EMIL_PREPARE: &[Page] = &[
    (
        "Emil",
        "If there's one thing we do know,$Rit's that they're incredibly strong opponents...... I guess.",
    ),
    (
        "Emil",
        "After all, they've pushed even the mighty Dominion race$Rinto a losing position.",
    ),
    (
        "Emil",
        "That's why the Dominion World is a really dangerous place.$RLet's get fully prepared before we go.",
    ),
    ("Emil", "First, I'd like to strengthen our weapons."),
    (
        "Emil",
        "Actually, I hear powerful weapons usable at Lv90 and up$Rcan be found in the ruins on Maimai Island.$RApparently they're sleeping in an armory inside the ruins......",
    ),
    (
        "Emil",
        "If you need strong weapons,$Rit might be a good idea to visit the Maimai Ruins.",
    ),
    (
        "Emil",
        "Oh, before you go to the ruins, I have to give you this!",
    ),
    (
        "Emil",
        "This is a pass card to get into the armory of the Maimai Ruins.$ROne is used up each time you enter, so be careful.",
    ),
    (
        "Emil",
        "Besides getting weapons,$Rthere are Iris Cards, equipment upgrades,$Rand lots of other ways to get stronger, but......$Rif anything's on your mind, ask me anytime.",
    ),
    (
        "Emil",
        "Oh, and by the way, don't go dropping quests you've accepted$Rand running off to the Dominion World, okay?",
    ),
    (
        "Emil",
        "Finish the jobs you've taken on properly$Rand put your clients' minds at ease soon.",
    ),
    (
        "Emil",
        "There's no telling what'll happen in the Dominion World,$Rso to be safe, make sure you undo any possession.",
    ),
    (
        "Emil",
        "I know it feels reassuring to be possessed,$Rbut if it comes to it, I'll possess you and help you out!",
    ),
    (
        "Emil",
        "Alright, as soon as you're ready, meet up at \"Sky Tower Island\"!",
    ),
];

pub(super) const TOWER: &[Page] = &[
    ("Belial", "Why are you all here......?"),
    (
        "Emil",
        "Because we heard your world is in big trouble, Belial.$RWe gathered here because we want to help somehow too.",
    ),
    (
        "Marsha",
        "Emil's right.$RWe all help each other out when times are tough♪",
    ),
    ("Belial", "You heard......?"),
    ("Belial", "<name>, did you tell them......?"),
    (
        "R'lyeh",
        "Oh, what's the harm, Belial♪$RLet's have <name> and the others$Rhelp us out~",
    ),
    ("Belial", "This isn't a game!!"),
    (
        "Belial",
        "This is our world's problem.$RI can't drag you outsiders into it.",
    ),
    (
        "R'lyeh",
        "But you came over here to train because you couldn't win alone, right?$RAre you really confident you can handle it all by yourself?",
    ),
    ("Belial", "Ngh, that's......"),
    (
        "Emil",
        "That's right!$RBesides, the enemy is DEM, isn't it?$RI think the more hands, the better.",
    ),
    (
        "Belial",
        "Argh, fine!!$RBut don't blame me no matter what happens!",
    ),
    ("Marsha", "Honestly, he just can't be straightforward......"),
    (
        "R'lyeh",
        "Hey, Belial.$RIf everyone's coming along, shouldn't we tell them$Rwhat's going on in the Dominion World right now?",
    ),
    (
        "Belial",
        "Yeah, since you're coming with us,$RI need to tell you about the Dominion World as it is now.",
    ),
    (
        "Belial",
        "Our homeland, the Dominion World, has been at war$Rwith DEM for generations.",
    ),
    (
        "Belial",
        "Every single DEM is strong, and their numbers are unknown.$RThe battlefield now spans the whole world......$RMany towns and comrades have been taken by DEM.",
    ),
    (
        "Belial",
        "We're fighting to take back the stolen towns,$Rbut the war is going...... pretty badly, it seems.",
    ),
    (
        "R'lyeh",
        "That's why we're going to the Dominion World, to see the situation for ourselves!",
    ),
    (
        "Belial",
        "As much as I hate it, R'lyeh is right.$RI can't change anything with my strength alone......",
    ),
    (
        "Belial",
        "But if we join forces with you,$Rmaybe we can turn the tide of the war.",
    ),
    (
        "Belial",
        "If you still want to help after hearing all this......$RPlease, lend us your strength.",
    ),
];

pub(super) const TOWER_GO: &[Page] = &[
    ("Marsha", "Why are you being so formal!$ROf course we will!"),
    ("Marsha", "Right, Emil?"),
    ("Emil", "Yeah, I'll help you too."),
    ("R'lyeh", "Nfufu♪$RThank you, everyone!"),
    ("Marsha", "We all help each other out when times are tough♪"),
    ("Belial", "Yeah, that's a big help......"),
    (
        "Belial",
        "In the Dominion World, you never know when a fight$Rwill break out and split us up.",
    ),
    (
        "Belial",
        "If you end up alone, head for$R\"West Fort\" in the Dominion World.",
    ),
    (
        "Belial",
        "That's where our comrades who keep fighting DEM,$Rthe \"Resistance\", have their headquarters.",
    ),
    (
        "Belial",
        "The Resistance is an organization led by my old man.$RIf it comes to it, just drop my name and they'll take care of you.",
    ),
    (
        "Emil",
        "Okay, got it.$RWe just need to go to \"West Fort\", right?",
    ),
    ("Belial", "Yeah, that's right."),
    (
        "Belial",
        "Alright, time to head for the Dominion World!$RTo get to the Dominion World, we have to go down this tower to the lower layer.$RFollow me.",
    ),
    (
        "Belial",
        "Listen up.$RIn the Dominion World,$Ra lot of Emil World common sense doesn't apply.",
    ),
    (
        "Belial",
        "For example, the Reserve Skills you learned$Rin the Emil World shouldn't work in the Dominion World.",
    ),
    (
        "R'lyeh",
        "But that's only temporary, until your body gets used to the world.$RIf you pass the trial of the Spirit of Darkness, you'll be able$Rto use Reserve Skills in the Dominion World too♪",
    ),
    (
        "Belial",
        "Anyway, you might be hampered in battle for a while.$RSorry, but bear with it until you get used to it.",
    ),
    (
        "About the Dominion World",
        "In the Dominion World,$RReserve Skills obtained in the Emil World cannot be used.",
    ),
    (
        "About the Dominion World",
        "However, by completing the quest of the Spirit of Darkness$Ron Battleship Island in the Dominion World,$RReserve Skills become usable in the Dominion World as well.",
    ),
    (
        "R'lyeh",
        "Just a little longer~,$RI'm setting it up right now.",
    ),
    ("R'lyeh", "This goes here, and this is......"),
    ("Emil", "Whoa!?"),
    ("Marsha", "What!?"),
    ("Belial", "Tch! Of all times!$RR'lyeh!"),
    ("R'lyeh", "I know!$RJust a little longer!"),
    ("Emil", "Wh-what do we do!?"),
    ("Marsha", "Isn't it obvious!$RWe fight!"),
    (
        "Belial",
        "R'lyeh, it's enough to send just one person for now!$RHurry it up!",
    ),
    (
        "R'lyeh",
        "Okay!$RIf it's a transfer for just one, we can go anytime!",
    ),
    ("Belial", "Alright......$Rwe'll handle things here!"),
    ("Belial", "<name>, at least you go on ahead!"),
    (
        "Emil",
        "Yeah,$Rit might not be smart for all of us to wear ourselves out here.",
    ),
    (
        "R'lyeh",
        "Looks like that's how it is,$Rso leave this to us.",
    ),
    ("Belial", "You guys, don't drag me down, got it?"),
    ("Emil", "Hahaha...... I'll do my best."),
    ("Marsha", "Who do you think I am!"),
    ("R'lyeh", "Well then, go on ahead♪"),
];

pub(super) const LEADER_MEET: &[Page] = &[(
    "Resistance Leader",
    "......Never seen your face before.$RJust who the hell are you!",
)];

pub(super) const LEADER_WHO: &[Page] = &[
    (
        "Resistance Leader",
        "<name>?$RHuh, so you're from the Emil World.",
    ),
    (
        "Resistance Leader",
        "Sorry for pointing a gun at you.$RI've got a lot of enemies.",
    ),
    (
        "Resistance Leader",
        "Whoa there, don't make any sudden moves, alright?$RIt's not that I don't trust you, but my body might react on its own$Rand shoot you.",
    ),
    (
        "Resistance Leader",
        "So, what business do you have with the Resistance?",
    ),
];

pub(super) const NO_BUSINESS: &[Page] = &[(
    "Resistance Leader",
    "If you've got no business here, go home.",
)];

pub(super) const RESISTANCE: &[Page] = &[
    (
        "Resistance Leader",
        "Right now, our world is at war$Rwith a race of machines called \"DEM\".$RSo the group that came together to fight DEM$Ris us, the \"Resistance\".",
    ),
    (
        "Resistance Leader",
        "By the way, how much do you know about \"DEM\"?",
    ),
];

pub(super) const DEM_INFO: &[Page] = &[
    (
        "Resistance Leader",
        "DEM are a race made of machines.$RThey say long ago they came from the DEM World,$Rwhich lies even further below the Dominion World.$RAnd I mean way back, around our grandfathers' or great-grandfathers' time.",
    ),
    (
        "Resistance Leader",
        "They're emotionless machines that just carry out orders......$RThey even raise their hands against ordinary citizens, not just fighters.$RI'll never forgive them......!",
    ),
];

pub(super) const LAST_FORT: &[Page] = &[
    (
        "Resistance Leader",
        "They're attacking every city in the Dominion World$Rand taking villages and towns one after another.",
    ),
    (
        "Resistance Leader",
        "Even bustling Acropolis City$Rhas finally fallen into their hands......",
    ),
    (
        "Resistance Leader",
        "And it's not just Acropolis City.$RNorthern, Far East,$RIron South, Morg......$Rwe can't get in touch with any of them anymore.",
    ),
    (
        "Resistance Leader",
        "Even so, somehow only the area around this fort$Rhas escaped their invasion,$Rmaking it truly the last fort standing.",
    ),
    (
        "Resistance Leader",
        "Those who survived the fight with DEM banded together,$Rwaiting for a chance to strike back. That's us, the Resistance.",
    ),
    (
        "Resistance Leader",
        "Say, if you're up for it,$Rwhy don't you join us?",
    ),
    (
        "Resistance Leader",
        "You don't seem like a bad sort, and above all you've got good eyes.$RThose are the eyes of a strong fighter who's made it through some seriously nasty battlefields.",
    ),
    (
        "Resistance Leader",
        "I'll even overlook it if your everyday conduct's a little rough, see?$RAfter all, we in the Resistance value strength above all.",
    ),
    (
        "Resistance Leader",
        "And if you join us, depending on your work and achievements,$Rwe can trade you all kinds of items.",
    ),
];

pub(super) const DEM_MEET: &[Page] = &[
    ("Resistance Leader", "Don't moooove!"),
    ("Resistance Leader", "!?$RDEM!?$RHow did you get in here!?"),
    ("Resistance Leader", "Prepare yourself!!!"),
    ("Resistance Leader", "......$R.........$R............"),
    (
        "Resistance Leader",
        "You've got no intention of fighting......?$RJust who the hell are you!",
    ),
];

pub(super) const DEM_WHO: &[Page] = &[
    (
        "Resistance Leader",
        "<name>?$RI see.$RSo you're the DEM everyone's been talking about lately, the so-called \"Practical Test Subject\"?",
    ),
    (
        "Resistance Leader",
        "Whoa there, don't make any sudden moves, alright?$RNo matter what they call you,$Ryou're still a DEM.",
    ),
    (
        "Resistance Leader",
        "My body might react on its own and shoot you.$RSo, what business do you have with the Resistance?",
    ),
];

pub(super) const DEM_JOIN: &[Page] = &[
    (
        "Resistance Leader",
        "If you made it here, that means you've been recognized$Ras someone who can help us, right?$RThen why don't you join us?",
    ),
    (
        "Resistance Leader",
        "You may be a DEM,$Rbut you've got the best eyes of anyone I've seen.",
    ),
    (
        "Resistance Leader",
        "Those are eyes only a strong fighter has,$Rone who's made it through some seriously nasty battlefields.",
    ),
    (
        "Resistance Leader",
        "Well, I'd be lying if I said$Rthe fact you're a DEM doesn't bother me,$Rbut what the Resistance values is strength.$REarn the trust of those around you with results.",
    ),
    (
        "Resistance Leader",
        "Of course,$Ryour work and achievements will be fairly rewarded.$RWe can trade you all kinds of items too.",
    ),
];

pub(super) const OATH: &[Page] = &[
    ("Resistance Leader", "Alright, welcome aboard."),
    (
        "Resistance Leader",
        "I'll have you write your name on this oath document.",
    ),
    (
        "Resistance Leader",
        "With this oath, let it be proof$Rthat we've formed a bond stronger than anything",
    ),
];

pub(super) const SWORN: &[Page] = &[
    (
        "Resistance Leader",
        "......Alright.$RNow we're as good as brothers.",
    ),
    (
        "Resistance Leader",
        "I'll protect you with my life, and I'll never betray you, no matter what.$RYou watch my back too, alright?$RIf anything happens in this town, just use my name---",
    ),
    ("Resistance Guard Outside", "Leader, we've got trouble!"),
    ("Resistance Leader", "What is it, what happened!!"),
    (
        "Resistance Guard Outside",
        "There's been an explosion of unknown cause at Silk Gate!$RWe're hurrying to find out what caused it, but......$Rit looks like we may have let them get inside!",
    ),
    (
        "Resistance Leader",
        "What did you say!?$RGot it, I'm on my way!",
    ),
    (
        "Resistance Leader",
        "Sorry, you heard him.$RAn explosion of unknown cause means it's most likely DEM.",
    ),
    (
        "Resistance Leader",
        "Sorry to ask right away, but lend me your strength.$RI'll head to Silk Gate first.$RCome along as soon as you're ready.",
    ),
    (
        "Resistance Leader",
        "Ask the guard out front and he can tell you where Silk Gate is.",
    ),
    ("Resistance Leader", "I'm counting on you!"),
];

pub(super) const GUARD: &[Page] = &[
    (
        "Resistance Guard",
        "That big building west of West Fort,$Rthat's \"Silk Gate\".",
    ),
    (
        "Resistance Guard",
        "There was a mysterious explosion there......$RThe leader is on his way to investigate now.",
    ),
    (
        "Resistance Guard",
        "We've got our hands full checking the damage right now......$RYou're the only one who can help the leader.",
    ),
    (
        "Resistance Guard",
        "Sorry, but$Rwhen you're ready, head to Silk Gate.$RPlease...... take care of the leader.",
    ),
];

pub(super) const GATE_COMMANDER: &[Page] = &[
    (
        "WF Defense Supreme Commander",
        "What was that explosion just now......",
    ),
    (
        "WF Defense Supreme Commander",
        "You there, it's dangerous here!$RGet out of here right n......",
    ),
    (
        "WF Defense Supreme Commander",
        "What, you're looking for the leader?",
    ),
    (
        "WF Defense Supreme Commander",
        "The leader went in further this way, but$Rnow that you mention it, something's off......$RAll that noisy exploding has stopped.",
    ),
    (
        "WF Defense Supreme Commander",
        "......Sorry, but could you go and check on things?$RI have to hurry and lead the evacuation from the explosion......",
    ),
];

pub(super) const GATE_ACCEPT: &[Page] = &[
    (
        "WF Defense Supreme Commander",
        "Thank you, I'm grateful.$RPlease look after the leader.",
    ),
    ("Resistance Leader", "N-no way...... dammit......"),
    ("Resistance Leader", "What strength......"),
    ("Mysterious Boy", "......Weak."),
    (
        "Mysterious Boy",
        "I heard you were the leader of the Resistance, of all things,$Rso I had expectations......$RWhat a letdown.",
    ),
    ("Mysterious Boy", "......Hm, what are you......"),
    (
        "Resistance Leader",
        "Ugh......$RHurry... and... run...$RThis guy...... isn't... human......",
    ),
    (
        "Resistance Leader",
        "Don't come......$RHurry... and... run...",
    ),
    ("Mysterious Boy", "Wait!"),
    (
        "Mysterious Boy",
        "Now that you've seen this,$RI can't let you get away either.",
    ),
];

pub(super) const GATE_FIGHT: &[Page] = &[
    (
        "Mysterious Boy",
        "Weak......$RWe were falling behind creatures like these......?",
    ),
    (
        "Mysterious Boy",
        "Consider it a final mercy.$RI'll put you out of your misery here---",
    ),
    (
        "Silk Gate Gatekeeper Outside",
        "Over here!$RThe leader went to check inside!$RWe're going in after him!!",
    ),
    ("Mysterious Nekomata", "......"),
    (
        "Mysterious Nekomata",
        "......My master.$ROur objective has been achieved.$RI doubt Mom wishes for this commotion to grow any further......",
    ),
    (
        "Mysterious Boy",
        "You're right, Kuro.$RAll according to Mother's wishes......$RLet's withdraw for now......",
    ),
    (
        "",
        "......The tension snapped,$Rand your consciousness...... faded away......",
    ),
];

pub(super) const LEADER_WOUNDED: &[Page] = &[
    (
        "Resistance Leader",
        "......Hey, you're awake?$RGlad you're alright.",
    ),
    (
        "Resistance Leader",
        "Sorry for staying seated.$RMy injuries make it hard to stand......",
    ),
    (
        "Resistance Leader",
        "They say I need to stay in bed for a while.$RWell, I'm lucky just to be alive.",
    ),
    (
        "Resistance Leader",
        "I heard from the soldiers who rushed in afterward,$Rand it seems you and I were lying there and nobody else was around......",
    ),
    (
        "Resistance Leader",
        "But what was that guy?$RHe was a DEM...... but he was talking.",
    ),
    (
        "Resistance Leader",
        "And his power and speed were nothing like any DEM before.$RTo think I couldn't lay a finger on him......",
    ),
    (
        "Resistance Leader",
        "But this is bad.$RAs you can see, I'm in this state.$RThey got my legs, so I can't even walk properly.",
    ),
    (
        "Resistance Leader",
        "At this rate I can't go to the front line and take command.$RIf only Belial were here at a time like this......",
    ),
    (
        "Resistance Leader",
        "......Ah!$RThat's right, you came from the Emil World, didn't you?",
    ),
    (
        "Resistance Leader",
        "......I have a favor to ask.$RCould you look for a man of the Dominion race$Rnamed \"Belial\" who's in the Emil World right now?",
    ),
    (
        "Resistance Leader",
        "Belial is my little brother, and he's a very capable fighter.$RBut a while back, in a fight with DEM,$Rhe got beaten without being able to do a thing......",
    ),
    (
        "Resistance Leader",
        "Ever since then, all he said was \"I'll train to defeat DEM,\"$Rand he went off to the Emil World to train.",
    ),
    (
        "Resistance Leader",
        "He's a blue-haired Dominion like me,$Ra hot-blooded guy who mostly prefers using daggers.$RA female Dominion named R'lyeh should be with him too.",
    ),
    (
        "Resistance Leader",
        "He's the only one who can take command on the front line now!$RPlease, go find Belial!",
    ),
];

pub(super) const LEADER_BELIAL: &[Page] = &[
    ("Resistance Leader", "......What, you know him......?"),
    (
        "Resistance Leader",
        "I see......$RSo that happened at that tower......",
    ),
    (
        "Resistance Leader",
        "Hey, it'll be fine.$RHe won't go down that easily.",
    ),
    (
        "Resistance Leader",
        "I'm sure he's made it to this world safely.$RGo and pick him up at \"Sky Tower Island\".",
    ),
    ("Resistance Leader", "I'm counting on you!"),
];

pub(super) const RECEPTIONIST: &[Page] = &[
    ("Resistance Receptionist", "What can I do for you?"),
    (
        "Resistance Receptionist",
        "You've come to pick up Lord Belial......?",
    ),
    (
        "Resistance Receptionist",
        "Unfortunately, he went down to Battleship Island a little while ago.$RYou probably just missed each other.",
    ),
    (
        "Resistance Receptionist",
        "However...... he seemed terribly tired,$Rso I believe he's resting in a tent on Battleship Island.",
    ),
    (
        "Resistance Receptionist",
        "I think he's still there,$Rso it might be a good idea to stop by.",
    ),
];

pub(super) const TENT: &[Page] = &[
    ("R'lyeh", "Ah, <name>!?$RYou're safe, thank goodness♪"),
    (
        "R'lyeh",
        "We only just arrived$Rin the Dominion World a moment ago.",
    ),
    (
        "Belial",
        "Guess we can breathe easy now that we've all met up safely.",
    ),
    (
        "Marsha",
        "After that, we managed to beat the monsters, but$Rwe passed right by the Dominion World$Rand ended up in a different world......",
    ),
    (
        "R'lyeh",
        "Yeah, yeah, there were lots of weird people$Rwith see-through bodies.",
    ),
    (
        "R'lyeh",
        "They kept possessing us without asking,$Rand it was so creepy!$RBrrrrr~!!!",
    ),
    (
        "Belial",
        "That's why I told you to leave the monsters to us$Rand focus on operating it......",
    ),
    ("R'lyeh", "Ah, the way you say that really hurts."),
    (
        "R'lyeh",
        "There was nothing I could do in that situation, right?$RRight, Emil?",
    ),
    ("Emil", "......"),
    ("R'lyeh", "Hey, Emil, I'm talking to you!"),
    (
        "Emil",
        "......Ah, sorry!$RI was just thinking about something.",
    ),
    (
        "R'lyeh",
        "Geez, pull yourself together.$RThis isn't the Emil World, you know?",
    ),
    ("R'lyeh", "If you space out, you'll get hurt!"),
    ("Emil", "Yeah, sorry."),
    (
        "Belial",
        "I'd like to head straight for West Fort, but$Rit might be good to hone our skills around here for a while.",
    ),
    ("Emil", "Yeah, I agree with Belial.$ROh, that reminds me,"),
    (
        "Emil",
        "<name>, why are you here?$RI was sure we'd meet up$Rat West Fort......",
    ),
];

pub(super) const TENT_NEWS: &[Page] = &[
    ("Belial", "What!?$RBig bro got badly hurt!?"),
    ("R'lyeh", "Th-that's terrible!$RLet's leave right away!"),
    ("R'lyeh", "What about you, Emil and the others?"),
    ("Emil", "Of course we're coming with you!"),
    ("Marsha", "Of course, let's hurry and go!"),
    (
        "Belial",
        "Alright, we leave right now!$RThanks for letting us know.",
    ),
    (
        "Belial",
        "Later, I want to hear about that mysterious DEM too.$RCome to West Fort as well.",
    ),
    ("R'lyeh", "Come on, Belial!$RLet's hurry!"),
    ("Belial", "Yeah, I know!"),
    (
        "Belial",
        "......We'll go on ahead.$RSee you later at West Fort!",
    ),
];

pub(super) const LEADER_PLAN: &[Page] = &[
    ("Belial", "Big bro......$RAre your injuries okay?"),
    ("Resistance Leader", "Belial, good of you to come back!"),
    (
        "Resistance Leader",
        "Well, as you can see, I'm in this state, but I ain't dead.",
    ),
    (
        "Resistance Leader",
        "<name>, you're back too.$RGood work, thank you.",
    ),
    ("Belial", "So, what happened to the old man?"),
    ("Resistance Leader", "......"),
    ("Resistance Leader", "......The old man is dead."),
    (
        "Resistance Leader",
        "When Acropolis was taken,$Rhe stayed in the city to the very end to let everyone escape......",
    ),
    ("Belial", "I see...... the old man......"),
    (
        "Resistance Leader",
        "This may sound heartless, but$Rnow isn't the time for grieving.",
    ),
    (
        "Resistance Leader",
        "Acropolis City has fallen too,$Rand we probably don't have much time left.",
    ),
    (
        "Resistance Leader",
        "But it's not all bad news.$RThanks to the time the old man bought us,$Rwe managed to find an underground passage$Rleading from Battleship Island to Acropolis City.",
    ),
    (
        "Resistance Leader",
        "It's less an underground passage$Rand more a water purification facility under Acropolis,$Rbut if we go through it, we can infiltrate Acropolis.",
    ),
    (
        "Resistance Leader",
        "It hasn't been running since an earthquake buried it long ago,$Rand luckily it doesn't look like DEM have noticed it.",
    ),
    (
        "Resistance Leader",
        "Right now they're working around the clock to clear out the rubble.",
    ),
    (
        "Resistance Leader",
        "As soon as the work is done,$Rwe'll launch an assault on DEM's base.",
    ),
    (
        "Resistance Leader",
        "......I meant to lead it from the front.$RBut as you can see, I'm in this state.$RMy legs won't move......$Rnow it's hard for me to even stand.",
    ),
    ("Belial", "Big bro......"),
    (
        "Resistance Leader",
        "Please, I want you to lead the troops in my place.",
    ),
    (
        "Resistance Leader",
        "You're the old man's...... son too,$Rthe son of the great warrior Orias.$RYou can bring everyone together.",
    ),
    ("R'lyeh", "But what about the barrier?"),
    ("Emil", "Barrier?"),
    (
        "R'lyeh",
        "It's like...... a magnetic field that strengthens the DEM's abilities?",
    ),
    (
        "R'lyeh",
        "When they invade somewhere,$Rthe first thing they do is bury a device in the ground that creates that field.",
    ),
    (
        "R'lyeh",
        "Inside the barrier that device puts out,$Rthe DEM's performance shoots up dozens of times,$Rso there's just no stopping them.",
    ),
    (
        "R'lyeh",
        "That's why once a place gets invaded,$Rit's next to impossible to take that land back.$RThe West Acronia Plains are becoming exactly like that.",
    ),
    (
        "Resistance Leader",
        "Well, all we can do is pray they don't find us.",
    ),
    (
        "R'lyeh",
        "How careless~.$RSo, do you even have a chance of winning?",
    ),
    (
        "Resistance Leader",
        "We've got nowhere left to fall back.$RNow that the old man's unit was wiped out, there's hardly anyone left who can fight.",
    ),
    (
        "Resistance Leader",
        "Besides, a DEM showed up in this very town just the other day.",
    ),
    ("Belial", "You mean the DEM that speaks human language?"),
    ("Resistance Leader", "Yeah, that's right."),
    (
        "Resistance Leader",
        "This town might become a battlefield soon too.",
    ),
    ("Resistance Leader", "If this town is destroyed......"),
    ("R'lyeh", "......"),
    ("Emil", "Um......"),
    ("Resistance Leader", "What is it?"),
    (
        "Emil",
        "If we borrow the power of the Titania,$Rwe might be able to destroy it.",
    ),
    ("Resistance Leader", "The Titania!?"),
    (
        "Resistance Leader",
        "The ones who abandoned us the moment DEM showed up$Rand shut themselves away in their own world?$RI can't see them being any help at all......",
    ),
    ("Emil", "I have Titania friends$Rnamed Titus and Tita."),
    (
        "Marsha",
        "Emil......$RYou don't have any memories from back then......!$RDon't tell me, you remembered?",
    ),
    ("Emil", "Yeah...... only a little, though......"),
    (
        "Emil",
        "But I heard it once, long ago.$RThe Titania World is a world covered by a barrier,$Rand unlike the DEM's barrier,$Rthat barrier weakens the power of enemies......",
    ),
    (
        "Emil",
        "That's why it's a really peaceful, happy world without any conflict.",
    ),
    ("Belial", "Sounds similar."),
    (
        "R'lyeh",
        "Maybe they use the same system.$RIf I can access the Akashic Record from a terminal and copy its structure,$RI might be able to build a device that simulates the dynamo and reverse the field......!",
    ),
    ("Belial", "R...... R'lyeh?"),
    (
        "R'lyeh",
        "Hehe♪ It's fine♪$RI'm not asking you guys to understand.",
    ),
    (
        "R'lyeh",
        "I'll talk to Dr. Stein.$RI'm sure he'll understand!",
    ),
    ("Resistance Leader", "......Yeah, do that."),
    (
        "Emil",
        "I'll look for Titus.$RHe should be somewhere in the Emil World.",
    ),
    (
        "R'lyeh",
        "I'll come too.$RI mean, without me there'd be no one who can talk shop with him!",
    ),
    (
        "Belial",
        "I'll stay here, help big bro, and get ready to lead the troops.",
    ),
    ("Belial", "What about you, Marsha?"),
    ("Marsha", "Me......"),
    (
        "Marsha",
        "I'll go back to the Emil World.$RBut I won't go with Emil.",
    ),
    ("Emil", "Whaaat!?"),
    (
        "Marsha",
        "I'll negotiate with the Guild Council Chair$Rand look for people in the Emil World who'll help us.",
    ),
    (
        "Resistance Leader",
        "I really didn't intend to drag so many people into this......$RBut with the Dominion World's very survival at stake,$Rthere's no time to argue......$RSorry, but I'm counting on you.",
    ),
];

pub(super) const BRANCH_ASK: &[Page] = &[("Emil", "<name>,$Rwhat will you do?")];

pub(super) const BRANCH_LATER: &[Page] = &[(
    "Emil",
    "Got it!$RI'll wait for a while.$RCome back once you've decided.",
)];

pub(super) const ROUTE_EMIL: &[Page] = &[
    (
        "Emil",
        "You'll come with us!$RHaving you along is really reassuring.",
    ),
    ("R'lyeh", "But do you even have any idea where Titus is?"),
    (
        "Emil",
        "Hmm, not really...... I guess.$RI was thinking of asking around and searching step by step......",
    ),
    ("R'lyeh", "I figured as much......"),
    ("Emil", "S-sorry......"),
    (
        "R'lyeh",
        "Ufu♪ Oh well♪$RI'll use Miss R'lyeh's connections and ask around.",
    ),
    ("R'lyeh", "But it'll take some time."),
    (
        "R'lyeh",
        "<name>, Emil,$Rgo hone your skills until you're good enough to protect me♪$RI'll contact you as soon as I find out where Titus is!",
    ),
    ("Emil", "Yeah, got it.$RSo we'll split up for a while!"),
    ("Emil", "Marsha, Belial, don't do anything reckless."),
    ("Belial", "Yeah, let's all meet again safe and sound."),
    ("Marsha", "I'll do my best too, Emil."),
    ("Emil", "You be careful too, Marsha."),
];

pub(super) const ROUTE_BELIAL: &[Page] = &[
    (
        "Belial",
        "You're coming with me?$RHaving you along is reassuring!",
    ),
    (
        "Belial",
        "I'll mostly be in this town,$Rand well, for the time being I plan to train and build up my body.",
    ),
    (
        "Belial",
        "I'll contact you once everything's ready. Until then, we go our separate ways.",
    ),
];

pub(super) const ROUTE_MARSHA: &[Page] = &[
    (
        "Marsha",
        "Huh, you're coming with me?$RWow, I'm so glad......!",
    ),
    (
        "Marsha",
        "Say what I might, I was feeling a little uneasy on my own.",
    ),
    (
        "Marsha",
        "The head of the Guild Council is actually my grandma.$RGrandma is usually kind, but......$Ras Council Chair she has a strong sense of responsibility and is really strict.",
    ),
    (
        "Marsha",
        "Just being her granddaughter$Rwon't be enough to convince her easily.$RSo I need to prepare enough bargaining chips to persuade her......",
    ),
    (
        "Marsha",
        "It's fine, I'm a Merchant after all.$RI've got to polish my negotiation skills.$ROnce I've got the bargaining chips together, I'll come pick you up in my flying garden.",
    ),
    ("Marsha", "Until then, wait for me for a while."),
];

pub(super) const SET_OFF: &[Page] = &[
    ("R'lyeh", "Well then, let's set off!"),
    (
        "R'lyeh",
        "Next time we meet up,$Rlet's all have good news to report♪",
    ),
    ("Emil", "Yeah, it's goodbye for a little while!"),
    ("Marsha", "<name>, let's$Rmeet again!"),
    ("Belial", "See ya!"),
    ("Resistance Leader", "Looks like everyone's set off."),
    (
        "Resistance Leader",
        "Come to think of it, you haven't been in the Dominion World$Rvery long, have you?",
    ),
    (
        "Resistance Leader",
        "Alright, as thanks for helping$Rsave the Dominion World, I'll teach you some important things, just this once.",
    ),
    ("Resistance Leader", "First up, \"Field Champ\"."),
    (
        "Resistance Leader",
        "A \"Field Champ\" is......$Rwell...... roughly speaking......$Ra \"Hero of the Dominion World\"...... I guess?",
    ),
    (
        "Resistance Leader",
        "By collecting \"WRP\",$Rwhich you get by defeating enemies in the Dominion World,$Ryou can become a Field Champ.",
    ),
    (
        "Resistance Leader",
        "\"WRP\" is short for$R\"War Record Point\"......$Rwell, simply put, it means your battle record.$RYou can raise it by fighting and beating enemies in the Dominion World,$Rand eventually you can become a Field Champ.",
    ),
    (
        "Resistance Leader",
        "Once you become a Field Champ,$Ryou can fight stronger enemies,$Rand you can even buy special items$Rin West Fort.$RYou get treated like a hero, it's all upside.",
    ),
    (
        "Resistance Leader",
        "But only 10 people$Rin the Dominion World can be Field Champs.$ROnly those who collect the most WRP$Rcan become Field Champs...... heroes.",
    ),
    (
        "Resistance Leader",
        "You get WRP by defeating$Rmonsters in the Dominion World.",
    ),
    (
        "Resistance Leader",
        "This time, I'll share some of my own WRP with you as a special favor.$RWhile you're at it, give it a shot yourself.",
    ),
    (
        "Resistance Leader",
        "And the second thing is \"Reserve Skills\".$RYou may have already heard this from Belial,$Rbut it's important, so listen up.",
    ),
    (
        "Resistance Leader",
        "I'll be blunt:$Rthe \"Reserve Skills\" you got in the Emil World$Rcan't be used in the Dominion World.",
    ),
    (
        "Resistance Leader",
        "That's because the Emil World and the Dominion World$Rhave different ways of using power.",
    ),
    (
        "Resistance Leader",
        "But once you learn how to use this power,$Ryou'll be able to use \"Reserve Skills\"$Rin the Dominion World too.",
    ),
    (
        "Resistance Leader",
        "The Spirit of Darkness on Battleship Island$Rwill teach you how to use the power.$RMind you, it'll put you through a trial to match.",
    ),
    (
        "Resistance Leader",
        "The Spirit of Darkness only appears at night.$RIf you want to walk Battleship Island at night,$Rjust take a nap in the tent on Battleship Island$Rand kill some time before you go.",
    ),
    (
        "Resistance Leader",
        "And the third thing is the \"City Siege Battle\".",
    ),
    (
        "Resistance Leader",
        "The \"City Siege Battle\" is where you join forces with comrades$Rto fight DEM, take DEM strongholds,",
    ),
    (
        "Resistance Leader",
        "and defend towns from DEM attacks.$RBut as you know, DEM are powerful enemies......$RWe're always recruiting comrades who can fight.",
    ),
    (
        "Resistance Leader",
        "There are siege battle receptionists at \"Silk Gate\" and \"Battleship Island Underground\".$RIf you feel like lending a hand, be sure to pay them a visit.",
    ),
    (
        "Resistance Leader",
        "Well, that about covers the explanation.",
    ),
    (
        "Resistance Leader",
        "Until you hear from the others,$Rgo and hone your own strength.",
    ),
];

// Event 3, Emil & R'lyeh route

pub(super) const RLYEH_HQ: &[Page] = &[
    ("R'lyeh", "Oh, <name>!$RYou came at just the right time!"),
    (
        "R'lyeh",
        "I've been searching for Titus this whole time, but......$R......Hey, you've got a pretty blank look on your face.$RYou do remember our mission, right?",
    ),
    (
        "R'lyeh",
        "Don't tell me you're going to say,$R\"I forgot.\" ......Right?",
    ),
];

pub(super) const RLYEH_RECAP: &[Page] = &[
    ("R'lyeh", "Whaaat! You forgot our mission!?$RHonestly~."),
    (
        "R'lyeh",
        "I'll go over our goal again,$Rso make sure you remember it this time!",
    ),
    (
        "R'lyeh",
        "First, as a way to fight back against the DEM,$Rwe need to neutralize the barrier that boosts their power.",
    ),
    (
        "R'lyeh",
        "To finish the device for that, we need the Titanias' power,$Rso the first step was to look for Titus.",
    ),
    ("R'lyeh", "That's it for the recap!"),
];

pub(super) const RLYEH_ABOUT: &[Page] = &[
    (
        "R'lyeh",
        "Does it ring a bell now?$RSo, I'd like to get right down to business, but......",
    ),
    ("R'lyeh", "Well...... you see......"),
];

pub(super) const RLYEH_FAVOR: &[Page] = &[
    ("R'lyeh", "Hmmm......"),
    (
        "R'lyeh",
        "Actually, after we split up with you, <name>,$REmil and I went to see$RDr. Stein.",
    ),
    (
        "R'lyeh",
        "We asked the doctor about a way to neutralize$Rthe DEM barrier, but......",
    ),
    (
        "R'lyeh",
        "Emil went and caught$RDr. Stein's eye there,$Rand now he's being forced to work as the doctor's assistant.",
    ),
    (
        "R'lyeh",
        "I'd love to go to the doctor's place and bring Emil back myself, but......$RI'm busy, I've got things to discuss with the Leader.",
    ),
    (
        "R'lyeh",
        "So I have a favor to ask.$RI want you to bring Emil back from Dr. Stein!",
    ),
];

pub(super) const RLYEH_LEADER: &[Page] = &[
    (
        "R'lyeh",
        "Oh, right, right!$RWith three of us, I think we need a leader to pull our opinions together!",
    ),
    ("R'lyeh", "So~,$Ryours truly, R'lyeh, will be the leader♪"),
    (
        "R'lyeh",
        "Consider this an order from your leader.$RTake good care of Emil for me~♪",
    ),
];

pub(super) const STEIN_MUTTER: &[Page] = &[("Dr. Stein", "......Mutter mutter.")];

pub(super) const STEIN_DATA: &[Page] = &[
    ("Dr. Stein", "Mutter mutter......"),
    ("Dr. Stein", "......"),
    ("Dr. Stein", "........."),
    ("Dr. Stein", "............"),
    (
        "Dr. Stein",
        "......Bah, what are you dawdling for!$RCan't you investigate a little more smartly!",
    ),
    (
        "",
        "From Dr. Stein's Nail,$Ra familiar voice could be heard.",
    ),
    (
        "Emil",
        "B-but even if you say that,$Rthe DEM in West Acronia are...... Whoa!!",
    ),
    ("Dr. Stein", "What's wrong! Emil, my boy!"),
    ("Emil", "Th-the DEM are attacking!$RWhoa, whoaaaa!!"),
    (
        "Dr. Stein",
        "Don't you run!!$RIf you retreat now, everything you and I$Rhave built up will come to nothing!",
    ),
    (
        "Dr. Stein",
        "Worse still, this Dominion World......$Rno, the whole world may meet its end!",
    ),
    (
        "Dr. Stein",
        "......True, this is not a burden$Ryou should have to carry alone, Emil.",
    ),
    (
        "Dr. Stein",
        "But even so!$RThe only one who can save the world as it is now$Ris you, Emil, my boy!!",
    ),
    ("Emil", "D-Doctor......$RI...... I......!"),
    (
        "Emil",
        "I'll do it!$RI'll stop the end of this world, I swear it!",
    ),
    (
        "Dr. Stein",
        "Ohh...... Emil, my boy!!$RHow splendid......!!$RThat's it, that's what it means$Rto be Stein's assistant......!",
    ),
    ("Emil", "Raaaaaah!!"),
    (
        "Nail",
        "(Data collection complete! Data collection complete!)",
    ),
    (
        "Dr. Stein",
        "Oops, sorry to interrupt just as$Rthings were heating up, but data collection is over.",
    ),
    ("Dr. Stein", "Emil, my boy, you may come back now."),
    ("Emil", "Wh-whaaaat~!"),
    (
        "Dr. Stein",
        "Well then, I'm cutting the link.$RMind how you go on the way back~.",
    ),
    ("Emil", "Wh-wait, hold o......"),
    ("Dr. Stein", "......Now then, time to start the analysis."),
    ("Dr. Stein", "......!!"),
    ("Dr. Stein", "......Hmm!? Who are you!"),
    (
        "Dr. Stein",
        "Aha, you must be an industrial spy$Rafter my research results!?",
    ),
    ("", "<name> explained the situation$Rto Dr. Stein!"),
    ("Dr. Stein", "What!$RYou've come to take Emil back?"),
    (
        "Dr. Stein",
        "Hmm......$RIt's true I've gathered all the data$Rneeded to neutralize the DEM barrier, but......",
    ),
    (
        "Dr. Stein",
        "......Hmmm, hmmm.$RWait right there,$RI'll go see if there's anything left to do.",
    ),
    ("Dr. Stein", "Ho ho ho~, sorry to keep you waiting!"),
    (
        "Dr. Stein",
        "There's still plenty of work left$Rto neutralize the DEM barrier.",
    ),
    (
        "Dr. Stein",
        "At this rate, Emil's work$Rwill never be finished.",
    ),
    (
        "Dr. Stein",
        "If I had more assistants, the work would go faster,$Rand maybe I could even let Emil go......",
    ),
    (
        "Dr. Stein",
        "So here's my proposal:$Rwhy don't you become my assistant too?",
    ),
    (
        "Dr. Stein",
        "If you become my assistant and the work gets lighter,$RI might just be able to let$REmil go, you know?",
    ),
];

pub(super) const STEIN_ASSISTANT: &[Page] = &[
    ("Dr. Stein", "......"),
    (
        "Dr. Stein",
        "Well? Have you made up your mind$Rto become my assistant?",
    ),
];

pub(super) const STEIN_THINK: &[Page] = &[
    (
        "Dr. Stein",
        "......Hmmmm!$RThen I suppose Emil will just have to$Rkeep on being my assistant a while longer, eh?",
    ),
    (
        "Dr. Stein",
        "Right now, the only one who can save Emil$Ris you, you know?$RHo ho ho.",
    ),
];

pub(super) const STEIN_HIRED: &[Page] = &[
    (
        "Dr. Stein",
        "Mm, very good!$RI, Stein, am moved by how much$Ryou care for your friend!",
    ),
    (
        "Dr. Stein",
        "Well then, let me give you a job right away.$RNow now, it's a simple job, no need to be so tense.",
    ),
];

pub(super) const STEIN_JOB: &[Page] = &[
    (
        "Dr. Stein",
        "I've already told Emil$Rall the details of the work.",
    ),
    ("Dr. Stein", "When you get there, go see Emil first."),
    ("Dr. Stein", "I'm counting on you!"),
    ("Emil", "Hey!$R<name>!"),
    (
        "Emil",
        "The job I need you for is$Rto get rid of the monsters that show up in this room,$Rand to protect the red and black mushrooms growing wild here.",
    ),
    (
        "Emil",
        "There are mushrooms growing in each room,$Rso I want you to protect them from the monsters.",
    ),
    (
        "Emil",
        "They're apparently very delicate mushrooms,$Rso be careful with them.",
    ),
    ("Emil", "Anything you want to ask?"),
    (
        "Emil",
        "......These mushrooms...$RThey're Dr. Stein's favorite food.",
    ),
    (
        "Emil",
        "Apparently they just happened to sprout in his room,$Rbut I don't know the details.",
    ),
    (
        "Emil",
        "......And the monsters that are$Rdevouring the mushrooms in this room right now...$RThey weren't here originally.",
    ),
    (
        "Emil",
        "The other day, the doctor botched some weird experiment......",
    ),
    (
        "Emil",
        "When that happened, this room got connected to some other dimension,$Rand it looks like the monsters coming out of it are$Rdevouring the doctor's precious mushrooms.",
    ),
    (
        "Emil",
        "Because of that, the doctor's in a bad mood,$Rand it's been rough~.",
    ),
    ("Emil", "......$RAnything else you want to ask?"),
    (
        "Emil",
        "......This Nail...$RI can't take it off myself......",
    ),
    ("Emil", "The doctor forced it$Ron me......"),
    ("Dr. Stein's Voice", "......Ho ho ho!"),
    (
        "",
        "From the Nail on Emil's head,$RDr. Stein's voice could be heard.",
    ),
    ("Dr. Stein's Voice", "Well?$RIs the work going smoothly?"),
    (
        "Dr. Stein's Voice",
        "......Hurry up and get rid of those monsters$Rdevouring my precious mushrooms!",
    ),
    (
        "Dr. Stein's Voice",
        "A drop in my motivation$Rmeans a crisis for the Dominion World too, you see.",
    ),
    (
        "Dr. Stein's Voice",
        "This is all for world peace!$RI'm counting on you!",
    ),
    ("Emil", "......"),
    ("Emil", "......$RAnything else you want to ask?"),
    ("Emil", "You're the only one I can count on!"),
    ("Emil", "I'm counting on you~!"),
    ("Emil", "......"),
    ("Emil", "........."),
    ("Emil", "............"),
    (
        "Emil",
        "......Okay, looks like the monsters have stopped appearing for now.$RNow the doctor's mood should improve...... I hope.",
    ),
    ("Emil", "Well then, let's go back to the doctor!"),
    ("Dr. Stein's Voice", "......Ho ho."),
    (
        "",
        "From the Nail on Emil's head,$RDr. Stein's voice could be heard.",
    ),
    ("Dr. Stein's Voice", "Good work, both of you!"),
    (
        "Dr. Stein's Voice",
        "But Emil, my boy, you still have cleanup to do,$Rso you can't come back yet.",
    ),
    ("Emil", "N-no way~!"),
    ("Dr. Stein's Voice", "......Ho ho."),
    ("Emil", "Ugh......$RWhy only me......"),
];

pub(super) const STEIN_REPORT: &[Page] = &[
    ("Dr. Stein", "Ho ho ho.$RGood work."),
    (
        "Dr. Stein",
        "I was so worried about those mushrooms$Rthat I couldn't bring myself to work.",
    ),
    (
        "Dr. Stein",
        "Now at last I can settle down and get some work done.",
    ),
    (
        "Dr. Stein",
        "Mind you, those mushrooms are delicious~.$RFlame-grilled......$RCooked into rice......$RAnd they're superb in soup too!",
    ),
    (
        "Dr. Stein",
        "......Oops, I nearly forgot!$RAbout Emil: there's still work left$Rthat only he can do......",
    ),
    (
        "Dr. Stein",
        "I can't send him back to you just yet!$RYou may not think it to look at him, but Emil is quite the cook......$RMushroom dishes......$R......Mutter mutter.$ROops, sorry, sorry.$RWell, that's how it is! Tell your friends too$Rthat I can't give Emil back for a while!",
    ),
];

pub(super) const STEIN_ROUTE_END: &[Page] = &[
    (
        "Resistance Leader",
        "Hey! <name>!$RR'lyeh told me everything. Did you manage to bring Emil back?",
    ),
    ("Resistance Leader", "......"),
    ("Resistance Leader", "Judging by your face, no luck, huh."),
    (
        "Resistance Leader",
        "Still, what did you think of Dr. Stein when you met him?",
    ),
    (
        "Resistance Leader",
        "You probably thought he's a weirdo, but believe it or not, he's incredibly capable.$RThough, well, his motivation is hit-or-miss, and that's the problem......",
    ),
    (
        "Resistance Leader",
        "But when the doctor's motivated, he's amazing.$RHe'll probably whip up that device R'lyeh was talking about in no time.",
    ),
    (
        "Resistance Leader",
        "You managed to keep the doctor's motivation up,$Rso you can call that a big win.",
    ),
    ("Resistance Leader", "Anyway, good work out there."),
];

// Event 4, Belial route

pub(super) const SCOUT_ORDERS: &[Page] = &[
    (
        "Belial",
        "By the way, bro,$Ryou say you want me to lead the Resistance,$Rbut honestly, what am I supposed to do?",
    ),
    (
        "Resistance Leader",
        "Nah, you just need to stand tall.$RI'll handle the hard stuff.",
    ),
    ("Belial", "Wha!?"),
    (
        "Belial",
        "D-Don't make fun of me!$REven I could stand in for you at least......",
    ),
    (
        "Resistance Leader",
        "Well, when the time comes, I'll drill it all into you.",
    ),
    (
        "Resistance Leader",
        "You two go help guard the town.$RWhile you're at it, pick up some info on those guys outside the walls.",
    ),
    ("Belial", "He's full of energy after all......"),
    (
        "Belial",
        "Well, there's no point sticking around here,$Rso let's quietly focus on guard duty.",
    ),
    (
        "Resistance Leader",
        "Info on the town's defenses goes to Gunbal and Ada first.$RTry asking those two.$RThey should be training the other recruits right about now.",
    ),
    (
        "Belial",
        "Those two, huh......$RThey should be somewhere in West Fort.$RLet's go, <name>.",
    ),
];

pub(super) const ADA: &[Page] = &[
    ("Ada", "......You need something from me?"),
    (
        "Ada",
        "Oh, you're......$RThe young master's little brother, right?",
    ),
    (
        "Belial",
        "Yeah, that's right.$RMore importantly, how's the fighting been going lately?",
    ),
    (
        "Ada",
        "I can't speak for anywhere else,$Rbut since the attack on Silk Gate, things around here have been quiet.",
    ),
    ("Ada", "As long as I'm in this town, it will never fall."),
    ("Belial", "I'm counting on you."),
    ("Ada", "Leave it to me."),
    ("Resistance", "Opening!!"),
    ("Ada", "Eek!"),
    ("Ada", "......Hey! Read the room, will you!"),
    (
        "Ada",
        "Coming at me right now of all times!$RNext time...... I won't forgive you.",
    ),
    ("Resistance", "Y-Yes ma'am!"),
    (
        "Ada",
        "Lately there seems to be a lot of movement outside the town.$RI think our comrades out there will have better info than we do here.",
    ),
    (
        "Ada",
        "Come to think of it, there's a Resistance Intelligence Agent$Rbased at the \"Refugee Tent\" in Hell Desert.$RHe might have some information.",
    ),
];

pub(super) const GUNBAL: &[Page] = &[
    ("Instructor Gunbal", "What do you want with me......!?"),
    (
        "Instructor Gunbal",
        "Oh! Young master!$RSo you've returned!",
    ),
    ("Belial", "Yeah, recently."),
    ("Belial", "So, how are things? Anything new?"),
    (
        "Instructor Gunbal",
        "Sir! Nothing out of the ordinary, sir!",
    ),
    (
        "Instructor Gunbal",
        "However, lately those bastards keep$Rattacking the town and then pulling back, over and over.$RWho knows what they're scheming......",
    ),
    ("Belial", "I see......$RI hope it's nothing."),
    (
        "Trainee Dominus",
        "Hey, look, Sergeant Gunbal's bowing and scraping.",
    ),
    (
        "Trainee Morg",
        "Hey, don't you know?$RThat's the Leader's little brother.",
    ),
    (
        "Trainee Mercury",
        "I had no idea......$RH-He's surprisingly ordinary.",
    ),
    (
        "Instructor Gunbal",
        "You maggots! What are you gawking at!$RFocus on your training!",
    ),
    ("All Trainees", "Waaaaaah!$REeeeeek!$RGuhaaaaah!"),
    ("Instructor Gunbal", "Work harder!"),
    ("All Trainees", "S-Sir, yes, sir~."),
    ("Belial", "......"),
    (
        "Belial",
        "Let's go get info from that \"Resistance Intelligence Agent\"$RAda mentioned, the one operating outside the town!",
    ),
    (
        "Belial",
        "She said he's at the \"Refugee Tent\" in \"Hell Desert\", right?",
    ),
];

pub(super) const AGENT: &[Page] = &[
    (
        "Resistance Intelligence Agent",
        "Oh, if it isn't young master Belial.$RPardon me for lying like this, but it's been a while.",
    ),
    ("Belial", "No, it's fine."),
    ("Belial", "Got any new info on the DEM?"),
    (
        "Resistance Intelligence Agent",
        "Recently I heard from another agent that he saw$Rsomething that looked like a new type of DEM.",
    ),
    (
        "Resistance Intelligence Agent",
        "Going on that, I staked out the West Acronia Plains,$Rbut I couldn't confirm it......",
    ),
    (
        "Resistance Intelligence Agent",
        "I kept watch all night, and this is what's left of me......$RSo please let me sleep a little.$ROh, come to think of it, I think our comrade in front of$Rthe tunnel on Battleship Island had some info on them too......",
    ),
    ("Resistance Intelligence Agent", "......"),
    ("Resistance Intelligence Agent", "Zzz......"),
    ("Belial", "H-He fell asleep......"),
    ("Belial", "He must've been exhausted. Thanks for the info."),
    (
        "Belial",
        "Still, a new type of DEM......$R......That's bugging me.",
    ),
    (
        "Belial",
        "In front of the tunnel on Battleship Island...... huh.$RCome to think of it, I wonder if the work inside the tunnel is going well......",
    ),
    (
        "Belial",
        "Hm, sorry.$RJust talking to myself. We're heading to Battleship Island.",
    ),
    ("Resistance Intelligence Agent", "Zzz......"),
];

pub(super) const BATTLESHIP: &[Page] = &[
    ("Resistance", "Hm? Haven't seen your face around here."),
    (
        "Resistance",
        "Wh-Hey! What are you saying!!$RThis is Mr. Belial, the Leader's little brother!",
    ),
    ("Resistance", "Wha...... seriously?"),
    ("Belial", "Seriously."),
    ("Two Resistance Members", "W-We're very sorry!"),
    ("Belial", "Don't worry about it."),
    (
        "Two Resistance Members",
        "Is there something we can do for you!?",
    ),
    ("Belial", "So, how are things going inside?"),
    (
        "Resistance",
        "Yes, the work has made good progress.$RIf nothing goes wrong, it should finish on schedule.",
    ),
    ("Belial", "I see. Anything else?"),
    (
        "Resistance",
        "Now that you mention it......$RI've heard a rumor that DEM often show up$Rin front of the grave at the edge of the island.",
    ),
    ("Resistance", "I've heard that one too."),
    (
        "Resistance",
        "There are weird fairies around there too,$Rso I'd rather not go near it.",
    ),
    (
        "Belial",
        "Could it have something to do with that new DEM......?",
    ),
    (
        "Belial",
        "For now, let's go back to HQ and report to my brother.",
    ),
    ("Belial", "Thanks, you two."),
];

pub(super) const NIGHT_ORDERS: &[Page] = &[
    (
        "Resistance Leader",
        "Hey, you're back.$RAny new info on those guys?",
    ),
    (
        "Belial",
        "The town seems fine for now.$RBut someone said he saw a new type of DEM outside the town.",
    ),
    (
        "Belial",
        "There's also talk that DEM have shown up as far as Battleship Island.",
    ),
    ("Belial", "Both were seen at night, apparently."),
    (
        "Resistance Leader",
        "......$RA new type of DEM, and DEM showing up on Battleship Island......",
    ),
    (
        "Resistance Leader",
        "Between that and the recent attack, looks like they're$Rfinally getting serious about crushing us......",
    ),
    (
        "Belial",
        "Wouldn't it be bad if they found out what's under Battleship Island, bro......?",
    ),
    ("Resistance Leader", "Yeah, I know."),
    (
        "Resistance Leader",
        "But that's exactly why I've got you two, right?",
    ),
    ("Belial", "......Huh?$RWhat do you mean, bro?"),
    (
        "Resistance Leader",
        "We know they show up at night,$Rso we've got no choice but to investigate at night, right?",
    ),
    (
        "Belial",
        "Hey......!$RDon't tell me you're sending us again.",
    ),
    (
        "Resistance Leader",
        "I can't move,$Rso who's gonna do the legwork if not you two?",
    ),
    (
        "Resistance Leader",
        "Go on, quit complaining and get going.",
    ),
    ("Belial", "Sigh......$RLet's go, <name>"),
];

pub(super) const REST: &[Page] = &[
    (
        "Belial",
        "Alright, you made it.$RBut we got here sooner than I expected......",
    ),
    (
        "Belial",
        "There's still plenty of time till nightfall,$Rand we've been working nonstop gathering info lately,$Rso why don't you rest in this tent?",
    ),
    (
        "Belial",
        "If you want to rest until night,$Rtalk to the innkeeper inside the tent.",
    ),
    (
        "Belial",
        "Me? I'll keep watch out here.$RThose guys might be somewhere nearby.$RMake sure you wake up when night comes, alright?",
    ),
];

pub(super) const NIGHT: &[Page] = &[
    (
        "Belial",
        "Hey, looks like you're awake.$RPerfect timing. Let's go look for the DEM.",
    ),
    (
        "Belial",
        "If I remember what the Resistance guys said,$Rthe new DEM shows up in front of the grave on the island.",
    ),
    ("Belial", "Let's head to the grave for now."),
];

pub(super) const GRAVE: &[Page] = &[
    ("Belial", "Nothing here......"),
    ("Belial", "!?$RIs that...... the new type......!?"),
    ("Mysterious Boy", "Satisfied, Black?$RWe can't stay long."),
    ("Nekomata (Black)", "......$RYes, that's enough.$RLet's go."),
    (
        "Mysterious Boy",
        "Stop dwelling on those who are gone, Black.",
    ),
    (
        "Nekomata (Black)",
        "......$R(I can't sense that child's presence......)",
    ),
    ("DEM", "I... understand......$RBlack is... lonely."),
    ("Mysterious Girl", "Lone...ly......?$RWhat is lonely?"),
    ("Mysterious Boy", "You don't need to know that."),
    (
        "Mysterious Boy",
        "And you, don't fill her head with strange ideas.",
    ),
    (
        "DEM",
        "Black...... the child you're looking for$Ris surely...... alright.",
    ),
    ("Nekomata (Black)", "!?$RIs that true?"),
    (
        "DEM",
        "Someone with a child... like you, Black...... said it will be saved.",
    ),
    ("Nekomata (Black)", "Phew......"),
    (
        "Mysterious Boy",
        "You...... made contact with a human?$RHow many times have I told you to avoid acting alone?",
    ),
    (
        "Mysterious Boy",
        "I'm reporting this to Mother when we get back.",
    ),
    (
        "Mysterious Girl",
        "I don't...... I don't follow what you're talking about.",
    ),
    (
        "Mysterious Boy",
        "Of course you don't!$RYou were only just born,$Rso you have no memory of that time.",
    ),
    (
        "Mysterious Girl",
        "Why...... do I have$Rno memory of that time?",
    ),
    (
        "Mysterious Boy",
        "......What a pain.$RDo I have to explain it from there......?",
    ),
    (
        "Nekomata (Black)",
        "Master, she still lacks experience.$RIt can't be helped......",
    ),
    ("DEM", "Um......"),
    ("Mysterious Boy", "What?"),
    (
        "DEM",
        "About what... I did.$RPlease keep it...... secret...... from Mama.",
    ),
    ("Mysterious Boy", "You spineless thing......"),
    (
        "Mysterious Boy",
        "Damn it, why did Mother$Rleave me to babysit these two......?",
    ),
    (
        "Mysterious Boy",
        "Kuh...... I'd like to dispose of$Rall of you... de...stroy...... you......",
    ),
    (
        "Nekomata (Black)",
        "Master, please calm down.$RMom's orders are absolute. She is never wrong, not once in ten thousand.",
    ),
    (
        "Mysterious Boy",
        "Nngh......$RRight, you're right, Black.$RMother is never wrong.",
    ),
    ("Mysterious Girl", "(What's so great about Mother anyway?)"),
    ("DEM", "(Black's gotten... good at handling him)"),
    (
        "Mysterious Boy",
        "......$RI'm returning to Mother.$RI'll give you two a mission.",
    ),
    ("Mysterious Boy", "First, clean up the rats."),
    (
        "Mysterious Girl",
        "Okay, you mean the ones right over there, right?",
    ),
    ("DEM", "Clean up...... clean up......"),
    (
        "Belial",
        "Tch...... They should've just kept on talking.$RLet's go! <name>!",
    ),
    (
        "Mysterious Boy",
        "I knew you were there,$Rbut small fry like you can be disposed of any time.",
    ),
    (
        "Mysterious Boy",
        "Hey, I'll leave the rest to you.$RLet's go, Black.",
    ),
    ("Nekomata (Black)", "Yes."),
    (
        "Mysterious Girl",
        "......I don't like following that one's orders, but......",
    ),
    ("Mysterious Girl", "Do we really have to defeat these?"),
    ("DEM", "......I don't know."),
    ("DEM", "Should we...... run away?"),
    (
        "Belial",
        "What's with these two?$RAre they even trying......!?",
    ),
    ("Mysterious Girl", "I have no grudge against you......"),
    ("Mysterious Girl", "Goodbye......"),
    ("Belial", "Wha!?"),
    ("Belial", "Damn! They got away."),
    (
        "Belial",
        "Let's head back to HQ for now and report to my brother......",
    ),
];

pub(super) const GRAVE_REPORT: &[Page] = &[
    ("Resistance Leader", "Hey, you're back.$RSo, find anything?"),
    (
        "Belial",
        "Yeah, I saw what looks like the new DEM$Rwith my own eyes, but......",
    ),
    (
        "Resistance Leader",
        "What's wrong?$RAre they that dangerous?",
    ),
    (
        "Belial",
        "There was a DEM I'd seen before,$Rbut the other two looked just like Emil......",
    ),
    ("Belial", "And they talked......$RThey spoke words."),
    (
        "Resistance Leader",
        "DEM that can talk......$ROne of them is definitely the one that attacked me.",
    ),
    (
        "Resistance Leader",
        "But another one like that has shown up......$RThis is real bad.",
    ),
    ("Belial", "......"),
    ("Yorn", "Leader!$RWe're back!"),
    ("Thor", "We're back."),
    ("Resistance Leader", "Hey, you're back.$RHow's it going?"),
    ("Thor", "No problems at all."),
    (
        "Yorn",
        "We couldn't confirm anything$Rabout this new type of DEM on our end.",
    ),
    ("Resistance Leader", "Mm, got it.$RGood work."),
    (
        "Belial",
        "An Emil...... and a Titania......?$RBro, who the hell are these guys......?",
    ),
    (
        "Resistance Leader",
        "Oh, sorry, I should've introduced them.$RThese two are reinforcements from other worlds.$RThey volunteered to join our Resistance.",
    ),
    (
        "Yorn",
        "Hi, I'm Yorn.$RI heard the world was in danger, so here I am!$RBy the way, I don't like fighting.",
    ),
    (
        "Belial",
        "Then what'd you come here for......$RWe're at war with the DEM, in case you forgot......",
    ),
    (
        "Thor",
        "I'm Thor.$RYorn and I go way back, so we came here together.",
    ),
    ("Thor", "By the way, I'm an armor maniac."),
    ("Belial", "That last part really didn't matter......"),
    (
        "Resistance Leader",
        "So that's that.$RTry to get along with our new comrades.",
    ),
    ("Yorn", "Leader, we're off to scout West Acronia next!"),
    ("Yorn", "See ya!"),
    ("Thor", "Excuse us."),
    ("Belial", "Are those two gonna be okay......?"),
    (
        "Resistance Leader",
        "Hahaha, they're fun guys, right?$RThey're actually pretty capable.",
    ),
    ("Belial", "Sigh......"),
    ("Belial", "Let's get going too,$R<name>."),
    ("Resistance Leader", "Whoa, hold on a sec, Belial."),
    (
        "Resistance Leader",
        "I'm giving you a radio so we can always stay in touch.$RYou're an important asset to the Resistance.",
    ),
    (
        "Resistance Leader",
        "Also, Yorn and Thor...... I meant to$Rgive them one too, but it totally slipped my mind......",
    ),
    ("Resistance Leader", "Sorry, but could you deliver them?"),
    (
        "Belial",
        "Yeah, got it. I'll take them over.$RThey said they were going to West Acronia, right?",
    ),
    ("Resistance Leader", "Yeah, I'm counting on you."),
];

pub(super) const YORN_THOR: &[Page] = &[
    (
        "Yorn",
        "Hmm, I had a feeling if we came here,$Rwe'd find some clue about the new type.",
    ),
    (
        "Thor",
        "Hmm, no matter how you look at it, this place seems bad.",
    ),
    ("Thor", "But with me and you!"),
    ("Yorn", "With you and me!"),
    ("Yorn & Thor", "We can do it!"),
    (
        "Belial",
        "Sorry to interrupt while you're all fired up......$RMy brother asked me to give you these.$RHere, take them.",
    ),
    ("Yorn", "Oh, thanks for coming all this way."),
    ("Yorn", "Still, this world is amazing."),
    ("Thor", "It's full of things we've never seen."),
    (
        "Yorn",
        "Well, now that we've got the radios,$Rwe're going to charge straight on ahead!",
    ),
    (
        "Thor",
        "Don't worry.$RWe'll definitely bring back some kind of information.",
    ),
    ("Yorn & Thor", "Chaaarge!"),
    ("Yorn & Thor", "Aaaaaaaaaaaaah----!!!!"),
    ("Yorn", "Thor! This is seriously bad!"),
    ("Thor", "This is all part of the plan! Yorn!"),
    ("Yorn", "......Whaaat!?$RThey're still chasing us!"),
    (
        "Thor",
        "When it comes to running away, this Thor never loses!",
    ),
    ("Yorn", "Oh, the radio's ringing."),
    (
        "Yorn",
        "......Hello, oh! Leader!$RHuh? What?$RDEM have appeared at Silk Gate!?",
    ),
    (
        "Yorn",
        "Understood!$RWe'll head over somehow! If we're still alive!",
    ),
    (
        "Thor",
        "Uh-oh, this is bad, Yorn.$RI'm at my limit...... my stamina's giving out.",
    ),
    (
        "Yorn",
        "Didn't you just say$R\"When it comes to running away, I never lose!\"!?",
    ),
    ("Yorn & Thor", "Ah!?"),
    ("Yorn & Thor", "Aaaaaaaaaah!!!"),
    ("Belial", "Well, they've sure got guts......"),
    (
        "Belial",
        "Wait, this is no time to stand around watching!$RThey said enemies showed up at Silk Gate?",
    ),
    ("Belial", "We're heading to Silk Gate too!!"),
];

pub(super) const GATE_AGAIN: &[Page] = &[
    (
        "WF Defense Supreme Commander",
        "Damn it, to let the enemy get past the gate......!",
    ),
    (
        "WF Defense Supreme Commander",
        "There may be other enemies lurking,$Rso I can't leave this spot......!$RI'm sorry, but could you go on ahead and take a look?",
    ),
];

pub(super) const GATE_AGAIN_GO: &[Page] = &[(
    "WF Defense Supreme Commander",
    "Really!?$RI'm sorry, but I'm counting on you!",
)];

pub(super) const GIRL: &[Page] = &[
    ("Belial", "Wha!?$RWhen did those two get here?"),
    ("DEM", "F...Failed......$RWe were so...... close......"),
    (
        "Yorn",
        "Phew, we got lost on the way, but we somehow made it in time.",
    ),
    ("Thor", "Mm, things work out somehow."),
    (
        "Yorn",
        "In all my life,$RI've never felt such a sense of accomplishment.",
    ),
    ("Thor", "What a coincidence, neither have I."),
    ("Belial", "Hey! Watch out!"),
    ("Yorn", "Wha!?"),
    ("Thor", "From where!?"),
    ("Belial", "You! Why are you doing this!"),
    (
        "Mysterious Girl",
        "Why?$RDo you need a reason to defeat an enemy......?",
    ),
    (
        "Mysterious Girl",
        "More importantly, I want to ask you something.$RWhy do these ones try to help those of a different race?",
    ),
    ("Belial", "Wh-Why, you ask......!?"),
    (
        "Mysterious Girl",
        "Hmm, so you don't know...... you're the same as me.",
    ),
    (
        "Mysterious Girl",
        "Incomprehensible, this helping one another.$RSo much that is incomprehensible, it makes my head hurt......",
    ),
    ("Belial", "Tch!?$RLet's go! <name>!"),
];

pub(super) const GIRL_YORN: &[Page] = &[("Yorn", "Ugh, I let my guard down......")];

pub(super) const GIRL_FIGHT: &[Page] = &[
    (
        "Mysterious Girl",
        "Kuh......$RWhy...... why do you go so far$Rto fight for others......",
    ),
    ("Yorn", "Why, you ask?"),
    (
        "Yorn",
        "How could we live in peace by ourselves$Rwhen this world is in danger!",
    ),
    ("Thor", "Yeah, there's no way we could stand for that."),
    (
        "Thor",
        "Besides, race has nothing to do with helping people!$RWhen times are hard, that's exactly when you work together!",
    ),
    (
        "Yorn",
        "Living by helping each other......$RThat's what being \"human\" is all about!",
    ),
    ("Mysterious Girl", "......Human!?$RUgh......"),
    (
        "Belial",
        "It's because we want to protect something that we can grow strong......$RAs if people would ever lose to puppets like you!",
    ),
    ("Mysterious Girl", "!?$RUgh...... uaaah."),
    (
        "Mysterious Girl",
        "I-I don't understand!$RIncomprehensible! Incomprehensible!",
    ),
    ("Mysterious Girl", "Y-You dull my functions......!"),
    ("Mysterious Girl", "Ugh...... aaaAaAh!!!"),
    ("Belial", "Wh-What the!?"),
    ("DEM", "......Th-This is bad."),
    ("DEM", "Reboot...... forced boost."),
    ("Yorn", "Whoa!?"),
    ("Thor", "What!? Waaaaaah!!!"),
    ("DEM", "For now... we retreat......$ROkay?"),
    ("Mysterious Girl", "Ugh......"),
    ("Belial", "W-Wait!"),
    (
        "Mysterious Girl",
        "You...... what is your unit number......?",
    ),
    (
        "Belial",
        "Number......?$RDon't call me by some number!$RI'm \"Belial\"!",
    ),
    (
        "Mysterious Girl",
        "Beli...al......$RThat name, I've stored it in memory......",
    ),
    ("Belial", "......!?"),
    ("DEM", "Hurry......$RLet's go."),
    ("", "......$R............$R$RMy body won't move......"),
    ("", "...I hear someone's voice from far away."),
    (
        "Belial",
        "......Hey!$R......<name>!......<name>!$RDid that last attack take you down......!?",
    ),
    (
        "Belial",
        "......$RThor, Yorn...... I'm going after them.$RYou two let <name> rest.",
    ),
];

pub(super) const SCOUT_ROUTE_END: &[Page] = &[
    ("Resistance Leader", "Oh, you're awake."),
    (
        "Resistance Leader",
        "I heard the story from those two as well.$RSounds like you had a rough time of it......",
    ),
    (
        "Resistance Leader",
        "Thanks for protecting the town in my place.",
    ),
    (
        "Resistance Leader",
        "Belial said he was going after them,$Rran off, and hasn't come back since......",
    ),
    (
        "Resistance Leader",
        "Oh, so you're back.$RWell? Did you find them?",
    ),
    ("Belial", "No good......$RI lost them along the way."),
    (
        "Resistance Leader",
        "Eh, don't worry about it.$RMore importantly, there's no telling whether$Rmore like them will show up from here on......",
    ),
    (
        "Resistance Leader",
        "It's about time we got serious$Rand planned an attack on their home base.",
    ),
    (
        "Belial",
        "Finally, huh...... I'm itching for it.$RThen I'll take charge of the work on Battleship Island.$RAnd I'll look into where those two went while I'm at it!",
    ),
    (
        "Belial",
        "I'm counting on you to handle things in town, bro!$RYou too, of course,$R<name>",
    ),
    ("Belial", "See ya!"),
    (
        "Resistance Leader",
        "Impatient as ever, honestly.$RWell, I'm counting on you from here on too.",
    ),
    (
        "Resistance Leader",
        "If anything comes up, don't hesitate$Rto drop by. I'll at least hear you out, okay?",
    ),
];

// Event 5, Marsha route

pub(super) const ENVOY_ORDERS: &[Page] = &[
    ("Resistance Leader", "Oh, glad you came."),
    (
        "Resistance Leader",
        "What? ......You haven't heard from Marsha?",
    ),
    (
        "Resistance Leader",
        "Come to think of it, she seemed to be having$Ra hard time gathering bargaining chips......",
    ),
    ("Resistance Leader", "Why don't you go help her out?"),
    (
        "Resistance Leader",
        "If you ask someone around the \"Sky Tower\" in the Emil World,$Ryou might at least find out where she went.",
    ),
];

pub(super) const ERIC: &[Page] = &[
    (
        "Eric",
        "A girl with a big chest just walked by a moment ago.",
    ),
    (
        "Eric",
        "I tried talking to her, and$R\"I have to go see the Guild Council Chairman!\"$Rshe said, and brushed me right off!",
    ),
    (
        "Eric",
        "Meeting the Chairman means she's attending the Council, I guess?$RA young girl like that, that's amazing.",
    ),
    (
        "Eric",
        "But if it's the Guild Council,$Rdoes that mean she went to Acropolis City?$RThat's way too far to chase after her......",
    ),
    ("Eric", "Aww, she was totally my type, too."),
];

pub(super) const GRANDMA: &[Page] = &[
    (
        "Marsha",
        "Hm? Huh? <name>?$RWhat are you doing in a place like this!?",
    ),
    (
        "Marsha",
        "Me? ......Well, how do I put it, I've hit a bit of a snag......",
    ),
    ("Marsha", "So I'm still stuck here."),
    (
        "Elegant Downtown Lady",
        "My, my, what brings the two of you here together?",
    ),
    ("Marsha", "Well, I came to ask you a favor, Grandma......"),
    (
        "Elegant Downtown Lady",
        "Oh my, that's unusual.$RWhatever is it?",
    ),
    (
        "Marsha",
        "You see, the Dominion World is in serious trouble right now......",
    ),
    (
        "Elegant Downtown Lady",
        "I've heard the stories.$RMachines attacking, and even the last place left is in danger......",
    ),
    ("Marsha", "Yes! That's right!"),
    (
        "Marsha",
        "At this rate, the Dominion World will fall into the hands of the machines!",
    ),
    (
        "Marsha",
        "...The last stronghold, West Fort, is full of wounded people.$RMy friends are...... suffering too.",
    ),
    ("Marsha", "......So$RI want to help them somehow, but......"),
    (
        "Elegant Downtown Lady",
        "......I see. I understand the situation.",
    ),
    (
        "Elegant Downtown Lady",
        "But Marsha, the people of this world$Rhave their hands full just protecting themselves.",
    ),
    (
        "Elegant Downtown Lady",
        "I'd like to help as much as I can, but......$RI don't have the power to move the Acropolis army.",
    ),
    (
        "Marsha",
        "R-right, of course......$RUgh, I really feel how powerless I am......",
    ),
    (
        "Elegant Downtown Lady",
        "Isn't it a bit early to be thinking that?",
    ),
    ("Marsha", "Huh......?"),
    (
        "Elegant Downtown Lady",
        "Why, you haven't done anything yet.",
    ),
    (
        "Elegant Downtown Lady",
        "If you give up so easily just because I said no,$Rthe Dominion World won't be saved, you know?",
    ),
    ("Marsha", "That's...... true, but......"),
    (
        "Marsha",
        "Honestly, out of all my connections,$Ryou're the best one, Grandma...... you know.",
    ),
    (
        "Elegant Downtown Lady",
        "Oh, I'm just an old granny.$RAll old folks can do is watch over things.",
    ),
    (
        "Elegant Downtown Lady",
        "You're all still young,$Rso why not try doing a little more yourselves?",
    ),
    ("Marsha", "Grandma......"),
    ("Marsha", "......"),
    (
        "Marsha",
        "......Okay, got it!$RIn that case, I'll go negotiate with them directly!",
    ),
    (
        "Marsha",
        "I'll get the armies moving and save the Dominion World!",
    ),
    ("Elegant Downtown Lady", "My, my, how reliable."),
    ("Marsha", "Hmph, you just watch, Grandma!"),
    (
        "Marsha",
        "Now then, the places I need to visit are...$RAcropolis City, Iron City,$RTonka City and Far East City, more or less.",
    ),
    ("Marsha", "Northern is... probably a bit too much to ask."),
    (
        "Marsha",
        "Since you're here anyway,$Ryou decide where we go, <name>!",
    ),
];

pub(super) const GRANDMA_GO: &[Page] = &[
    ("Marsha", "Got it, Iron City!"),
    (
        "Marsha",
        "There's a big mercenary corps there,$Rso we should go talk to the Mercenary Army Commander.",
    ),
    ("Marsha", "I'll go on ahead, so let's meet there!"),
];

pub(super) const IRON: &[Page] = &[
    ("Mercenary Army Commander", "Go home......"),
    ("Marsha", "I haven't even said anything yet!"),
    ("Mercenary Army Commander", "I don't need you to say it."),
    (
        "Mercenary Army Commander",
        "This is no place for a kid like you, is what I'm saying.",
    ),
    (
        "Marsha",
        "A-a kid!?$RWhat chest are you looking at to say something like that!?",
    ),
    ("Mercenary Army Commander", "......Hm, you have a point!"),
    ("Mercenary Army Commander", "N-no, that's not what I meant."),
    (
        "Mercenary Army Commander",
        "Well, if it's just bodyguard work, I might take it on, depending on the price.",
    ),
    ("Marsha", "Hmph! You said it!$RThen I guess I'll hire you."),
    ("Marsha", "My request is to rescue the Dominion World!"),
    (
        "Mercenary Army Commander",
        "......What are you talking about?",
    ),
    (
        "Mercenary Army Commander",
        "I don't have time to play along with a kid's dreams.$RGo on, off you go.",
    ),
    ("Marsha", "It's not a dream or a fantasy!"),
    (
        "Marsha",
        "You at least know the Dominion World is in big trouble right now, don't you!?",
    ),
    (
        "Mercenary Army Commander",
        "Well, sure, I know that much...... yeah.",
    ),
    (
        "Mercenary Army Commander",
        "But even the Dominions themselves$Rare just standing by helpless, aren't they?$REven to send help from the Emil World, you'd need army-sized numbers at the very least.",
    ),
    (
        "Marsha",
        "That's~ what~ I'm~ saying!$RI'm telling you to send an army-sized mercenary force!",
    ),
    ("Mercenary Army Commander", "Wh-whaaat!?"),
    ("Mercenary Army Commander", "Wahahahaha!!"),
    (
        "Mercenary Army Commander",
        "What nonsense are you sleep-talking!?$RTo hire mercenaries on that scale,$Ryou'd need the wealth of an entire nation!?",
    ),
    ("Marsha", "Quit your griping!"),
    ("Marsha", "I'm the customer!"),
    ("Mercenary Army Commander", "Well, that's true, but......"),
    (
        "Mercenary Army Commander",
        "Even at a rough estimate,$Ryou'd need 1,000,000,000,000 gold, you know?$RThere's no way you could manage that alone!",
    ),
    ("Marsha", "......"),
    (
        "Mercenary Army Commander",
        "That's how it is.$RIt's not a problem one person like you can do anything about.",
    ),
    ("Marsha", "......Fine."),
    ("Mercenary Army Commander", "Good, so you understand."),
    ("Mercenary Army Commander", "Then hurry on home."),
    ("Marsha", "I'll pay."),
    ("Mercenary Army Commander", "I see, you'll pay."),
    ("Mercenary Army Commander", "......"),
    ("Mercenary Army Commander", "......Come again?"),
    ("Marsha", "1,000,000,000,000 gold, right?$RI'll pay it."),
    (
        "Mercenary Army Commander",
        "W-wait a second!?$RThere's no way a little girl like you has that kind of money!?",
    ),
    ("Marsha", "I do!$RI'm a merchant!$RDon't underestimate me!"),
    (
        "Marsha",
        "And another thing, \"kid\" this, \"little girl\" that,$Ryou're so annoying!",
    ),
    (
        "Marsha",
        "I'm saying I'll hand over every bit of my savings,$Rso bow your head and get hired already!$RYou little toothbrush mustache!!",
    ),
    ("Mercenary Army Commander", "T-toothbrush mustache!?"),
    (
        "Marsha",
        "So that's settled, nice doing business!$RI've bought you all!",
    ),
    (
        "Mercenary Army Commander",
        "W-wait a second!$RDo you really have that much money!?",
    ),
    (
        "Marsha",
        "I do!$RThe 1,000,000,000,000 gold$RI've saved up until this very moment!!",
    ),
    (
        "Marsha",
        "I said I'll pay,$Rso hurry up and make up your mind!",
    ),
    (
        "Marsha",
        "You're just scared to fight$Rin the Dominion World anyway, aren't you!?",
    ),
    ("Mercenary Army Commander", "Well, uh......"),
    (
        "Mercenary Army Commander",
        "Th-that's right! An advance!$RI need an advance payment!",
    ),
    ("Marsha", "An advance?"),
    (
        "Mercenary Army Commander",
        "Yes! An advance!$R100,000,000 gold!",
    ),
    ("Marsha", "H-hey, nobody told me about that!?"),
    (
        "Mercenary Army Commander",
        "One or two bodyguards is one thing,$Rbut a contract for a large force requires an advance!$RRight here! Right now!",
    ),
    (
        "Mercenary Army Commander",
        "Look, the mercenary corps is busy too. If you don't pay now,$Reveryone might be off on other jobs, you know?",
    ),
    ("Marsha", "......"),
    ("Marsha", "<name>, do you have 1 gold?"),
];

pub(super) const IRON_GOLD: &[Page] = &[
    (
        "Marsha",
        "It's 1 gold, you know?$RYou really don't have it?$R......Hey, try jumping over there.",
    ),
    ("Marsha", "Go on, jump right there."),
    ("Marsha", "......"),
    ("Marsha", "........."),
    ("Marsha", "Just jump already! Come on!"),
    ("Marsha", "Oh my~, I wonder what that sound was just now?"),
    (
        "Marsha",
        "Huh~, didn't you say you didn't have even 1 gold~?",
    ),
    ("Marsha", "Hmm~?"),
    ("Marsha", "Hehe, thanks♪"),
    ("Mercenary Army Commander", "H-hey, what are you doing?"),
    (
        "Marsha",
        "The 99,999,999 gold I had, plus$Rthe 1 gold <name>$Rgave me...",
    ),
    ("Marsha", "There, 100,000,000 gold."),
    ("Mercenary Army Commander", "Whoa!?"),
    (
        "Marsha",
        "I've paid, haven't I?$RNo complaints now, right...!",
    ),
    (
        "Mercenary Army Commander",
        "......Hm,$Rthat's 100,000,000 gold all right......",
    ),
    ("Mercenary Army Commander", "......Wahahaha, you got me!"),
    (
        "Mercenary Army Commander",
        "Very well!$RWe of the mercenary army promise to come to the Dominion World's aid!",
    ),
    ("Marsha", "R-really!?"),
    (
        "Mercenary Army Commander",
        "Mm, you're quite something.$RWith this much money on the table, I can't back down.",
    ),
    (
        "Mercenary Army Commander",
        "Leave it to us! We mercenaries will even$Rlay our lives on the line for our employer.",
    ),
    ("Marsha", "Yay, yay!$RThat's one down!"),
    ("Marsha", "The power of money really is something else~♪"),
    (
        "Marsha",
        "Oh, and all of this is$Rthanks to you, <name>!$RBecause you chipped in that 1 gold.",
    ),
    ("Marsha", "Thanks♪"),
    (
        "Marsha",
        "......Huh? Do I really have$R1,000,000,000,000 gold?",
    ),
    (
        "Marsha",
        "I can pay it.$RMy savings will be gone, so I'll be flat broke, though.",
    ),
    (
        "Marsha",
        "But times like these are exactly what money is for!",
    ),
    (
        "Marsha",
        "Mr. Toothbrush Mustache, I'll pay you the rest later.",
    ),
    (
        "Mercenary Army Commander",
        "R-right.$R(So \"toothbrush mustache\" is sticking, huh......)",
    ),
    ("Marsha", "Now, where to next?"),
];

pub(super) const IRON_GO: &[Page] = &[
    ("Marsha", "Got it, Acropolis City!"),
    (
        "Marsha",
        "In that case, we should go talk to the Southern Army Knight Commander.",
    ),
    ("Marsha", "I'll go on ahead, so let's meet there!"),
];

pub(super) const ACROPOLIS: &[Page] = &[
    (
        "Southern Army Knight Commander",
        "Hmm~, ......I don't know how it came about, but$Rthe Iron City mercenary army has started moving......",
    ),
    (
        "Southern Army Knight Commander",
        "Apparently they were hired by some girl$Rand are going to rescue the Dominion World.",
    ),
    (
        "Southern Army Knight Commander",
        "The Dominion World is none of my concern, but$Rif Iron City is sending aid,$Rwe can't very well sit still!",
    ),
    ("Marsha", "Oh, you took your time."),
    (
        "Marsha",
        "Since the Iron City mercenary army moved,$Rthe Southern Army, which has ties to them, decided to help the Dominion World too.",
    ),
    (
        "Marsha",
        "And when the townspeople heard that,$Rthey started treating the Southern Army like heroes......",
    ),
    (
        "Marsha",
        "So the Eastern, Western and Northern Armies, refusing to lose to the Southern Army,$Rall decided to send aid to the Dominion World too!",
    ),
    (
        "Marsha",
        "That clears Acropolis too!$RLet's go to the next one!",
    ),
    ("Marsha", "Now, where to?"),
];

pub(super) const ACROPOLIS_GO: &[Page] = &[
    ("Marsha", "Got it, Far East City!"),
    (
        "Marsha",
        "In that case, we should go talk to the Neighborhood Association Chairman.",
    ),
    ("Marsha", "I'll go on ahead, so let's meet there!"),
];

pub(super) const FAR_EAST: &[Page] = &[
    (
        "Neighborhood Association Chairman",
        "This is terrible! Just terrible!!",
    ),
    (
        "Neighborhood Association Chairman",
        "Oh, you there, have you heard!",
    ),
    (
        "Neighborhood Association Chairman",
        "The Dominion World is in terrible trouble right now!$RThey're under attack by the enemy, it's just terrible!",
    ),
    ("Marsha", "S-sir, please calm down......"),
    (
        "Neighborhood Association Chairman",
        "How can I calm down at a time like this!$RWe have to go help them, quickly, quickly!",
    ),
    ("Marsha", "Huh?$RFar East is going to support them too?"),
    (
        "Neighborhood Association Chairman",
        "Of course!$ROur comrades are in danger!",
    ),
    (
        "Neighborhood Association Chairman",
        "Now that Acropolis has started moving, we'll band together and defeat the enemy!",
    ),
    (
        "Marsha",
        "......That's a little scary, but anyway, this one's cleared too.",
    ),
    (
        "Marsha",
        "Now, all that's left is Tonka.$RFor Tonka, let's go see the Mayor!",
    ),
    ("Marsha", "I'll go on ahead, so let's meet there again!"),
];

pub(super) const TONKA: &[Page] = &[
    ("Tonka Mayor", "Can I help you?"),
    (
        "Marsha",
        "You know the Dominion World is in serious trouble, right?",
    ),
    ("Tonka Mayor", "I do.$RIt is a lamentable thing......"),
    ("Marsha", "Then this'll be quick!"),
    (
        "Marsha",
        "Please!$RLend us your strength to save the Dominion World!",
    ),
    (
        "Tonka Mayor",
        "...If it were something I could do personally, that would be one thing, but$RI cannot simply nod my head so easily.",
    ),
    ("Tonka Mayor", "I have a duty to protect this town."),
    ("Marsha", "...That's a problem."),
    ("Marsha", "<name>, got anything good to persuade him with?"),
];

pub(super) const TONKA_YES: &[Page] = &[
    ("Tonka Mayor", "What!"),
    (
        "Tonka Mayor",
        "Every city, you say, so even the East is cooperating!",
    ),
    ("Tonka Mayor", "That backwater......"),
    ("Tonka Mayor", "Oh, pardon me."),
    (
        "Tonka Mayor",
        "For a place with so little military power$Rto approve sending troops to the Dominion World......",
    ),
    (
        "Tonka Mayor",
        "......Hm, very well.$RTonka will cooperate as well, in some small measure.",
    ),
    ("Marsha", "Huh, really!?"),
    ("Tonka Mayor", "Yes.$RIt seems we must join forces."),
    (
        "Tonka Mayor",
        "When everyone else is working toward one goal,$RTonka alone can hardly sit back and watch from the sidelines.",
    ),
    (
        "Marsha",
        "(mutters)$R(......Not that we even asked Northern, though.)",
    ),
    ("Tonka Mayor", "Did you say something?"),
    ("Marsha", "N-no, nothing...... ahaha."),
    (
        "Tonka Mayor",
        "Well, that being the case, we of Tonka will lend our aid.",
    ),
    ("Marsha", "Yay!"),
    ("Marsha", "Thank you very much!"),
    (
        "Marsha",
        "......Okay, so this is the same as saying$Rthe Emil World is cooperating with the Dominion World!",
    ),
    ("Marsha", "I've done my part and accomplished my goal."),
    (
        "Marsha",
        "I'll have to thank Grandma.$RIf I'd given up back there, I'd never have gotten this far.",
    ),
    ("Marsha", "Oh, and thank you too, <name>!"),
    (
        "Marsha",
        "......To be honest, I felt pretty uneasy on my own.$RBut the reason I could feel so safe and hold my head high$Rwas probably because <name>$Rwas with me...... I guess?",
    ),
    ("Marsha", "Ehehe."),
    (
        "Marsha",
        "......Okay, then!$RI want to see everyone again soon!",
    ),
    (
        "Marsha",
        "I'm going to get ready to go to Dominion now.$RI have to contact the mercenaries and all the armies too......",
    ),
    ("Marsha", "Let's meet again in the Dominion World."),
];

pub(super) const ENVOY_ROUTE_END: &[Page] = &[
    (
        "Resistance Leader",
        "What!?$RThe armies and mercenaries of the Emil World's cities are going to help us!?",
    ),
    (
        "Resistance Leader",
        "Now that's reassuring!$RWho'd have thought people from the Emil World would actually help us......!",
    ),
    (
        "Resistance Leader",
        "Once this battle is over,$RI'll properly thank you all!",
    ),
];

// Common tail of events 3, 4 and 5

pub(super) const RLYEH_MESSAGE: &[Page] = &[
    (
        "Resistance Leader",
        "Oh, right......$RThere was something I forgot to tell you.",
    ),
    (
        "Resistance Leader",
        "R'lyeh wanted a hand looking for Titus,$Rso she was waiting here for you......",
    ),
    (
        "Resistance Leader",
        "But you were taking so long$Rthat she couldn't wait and went on ahead.",
    ),
    (
        "Resistance Leader",
        "So I'm holding a message from R'lyeh for you.",
    ),
    (
        "Resistance Leader",
        "\"If I go to El Ciel in the Titania World,$RI might learn something about the barrier.$R<name>, find out how to get to El Ciel$Rbefore I get back!\"$R......That's what she said.",
    ),
    (
        "Resistance Leader",
        "Still, being told out of nowhere to find the way to El Ciel$Ris a tough thing to ask, huh.",
    ),
    (
        "Resistance Leader",
        "I'd like to give you some advice, but even I$Rdon't know how to get to El Ciel.",
    ),
    ("Resistance Leader", "......."),
    (
        "Resistance Leader",
        ".......$R......Now that I think of it!$RMarsha told R'lyeh a story like this.",
    ),
    ("Resistance Leader", "Er...... let's see......"),
    (
        "Resistance Leader",
        "\"It's from a lullaby I heard when I was little.$RIn Acropolis there's a strange talking doll, a 'Tiny',$Rthat takes you to the dream land where the Tinies live.$RA beautiful rainbow hangs over the Tinies' dream land,$Rand if you follow the rainbow, there's a paradise where angels live......\"",
    ),
    ("Resistance Leader", "That's what she told R'lyeh."),
    (
        "Resistance Leader",
        "Well, I can't say whether Marsha's old tale$Rhas anything to do with the way to El Ciel,$Rbut it's better than nothing.",
    ),
    (
        "Resistance Leader",
        "We've got no other leads anyway.$RFirst, go to Acropolis and gather information.",
    ),
    (
        "Resistance Leader",
        "Anyway, I've told you, all right?$RI'm counting on you.",
    ),
];

pub(super) const BEACH: &[Page] = &[
    ("Herschel", "......A fine breeze."),
    (
        "Herschel",
        "But this wind, this sea, this sun......$RPerhaps it's all just an illusion.",
    ),
];

pub(super) const BEACH_FEMALE: &[Page] = &[
    (
        "Herschel",
        "Yes...... even the lovely young lady$Rstanding beside me is an illusion......",
    ),
    ("Herschel", ".........."),
    ("Herschel", "............?"),
    (
        "Herschel",
        "......Whoa!!$RYou're not an illusion!?$RYours is such an unfamiliar face, I took you for one......",
    ),
    (
        "Herschel",
        "......By the way, young lady, how did you get here?$RLately I've been seeing a great many people like you,$Rpeople who are not from this world......$RYou don't seem to live in Whale Rock either. Would you mind telling me?",
    ),
    ("", "<name> explained crossing a rainbow$Rto get here."),
    (
        "Herschel",
        "......What?$RYou rode a rainbow here from Tiny Island?",
    ),
];

pub(super) const BEACH_MALE: &[Page] = &[
    ("Herschel", "......"),
    ("Herschel", ".........."),
    ("Herschel", "............"),
    (
        "Herschel",
        "......Whoa!!$RBoy! How long have you been standing there!",
    ),
    (
        "Herschel",
        "Ahh...... What a corny thing$RI just said to a man.",
    ),
    (
        "Herschel",
        "......By the way, boy...... I don't recognise your face.$RLately I've been seeing an awful lot of folks like you......",
    ),
    (
        "Herschel",
        "How did you get here?$RSurely you don't live in Whale Rock......",
    ),
    ("", "<name> explained crossing a rainbow$Rto get here."),
    (
        "Herschel",
        "......Wha~t?$RYou rode a rainbow here$Rfrom Tiny Island?",
    ),
];

pub(super) const BEACH_END: &[Page] = &[
    (
        "Herschel",
        "......Hah hah hah!$RWhat an amusing thing to say.",
    ),
    (
        "Herschel",
        "But if you value your life, you'd best hurry back to your own world.",
    ),
    (
        "Herschel",
        "This place is full of mysteries......$RI don't mean to scare you, but if you don't get out of here quick,$Ryou'll end up like me, unable to go back to the Titania World, you know?",
    ),
    (
        "Herschel",
        "Well, I think I'll head back to ECO Town now.$RSee you.",
    ),
];

pub(super) const SHOP_FEMALE: &[Page] = &[
    (
        "Herschel",
        "Oh? Young lady,$Rwhat a coincidence to meet you again.",
    ),
    (
        "Herschel",
        "......Ah, come to think of it, I haven't told you my name yet.",
    ),
    ("Herschel", "My name is Herschel.$RI live in this world."),
    (
        "Herschel",
        "Young lady, if you don't mind,$Rmight I ask your name?",
    ),
    ("Herschel", "......"),
    ("Herschel", "<name>...... a beautiful name......"),
    (
        "Herschel",
        "Well, take my advice:$Rgo back to your own world as soon as you can.",
    ),
    (
        "Herschel",
        "There's no telling when you'll be unable to return.",
    ),
    (
        "Herschel",
        "......Now, I'd love to chat longer,$Rbut I have a little errand to run......",
    ),
    (
        "Herschel",
        "......Ah, that's right!$RDid you know this town has a hot spring?",
    ),
    (
        "Herschel",
        "They say the waters here do wonders for one's beauty.$RYou should certainly enjoy the hot spring while you're here, young lady.",
    ),
    ("Herschel", "Now, if you'll excuse me."),
];

pub(super) const SHOP_MALE: &[Page] = &[
    (
        "Herschel",
        "......Hm?$RWhat, boy, you're still in this town?",
    ),
    (
        "Herschel",
        "Ah, come to think of it, I haven't introduced myself yet.",
    ),
    ("Herschel", "My name is Herschel.$RI live in this world."),
    ("Herschel", "And what's your name, boy?"),
    ("Herschel", "......"),
    ("Herschel", "<name>...... that's a good name."),
    (
        "Herschel",
        "Well, take my advice: go back to your own world quickly.",
    ),
    (
        "Herschel",
        "There's no telling when you'll be unable to return.",
    ),
    (
        "Herschel",
        "......Oops. It's about time.$RI've got a little errand: I must go to the hot spring.",
    ),
    ("Herschel", "Sorry, but I'll be off now."),
];

pub(super) const SPRING_MALE: &[Page] = &[("Herschel", "(D-Disgraceful!$RGirls these days......)")];

pub(super) const SPRING_MALE_WAIT: &[Page] = &[(
    "Herschel",
    "(......Mmmm.$R......So the paradise I sought$Rwas right here all along!!)",
)];

pub(super) const SPRING_MALE_TALK: &[Page] = &[(
    "Herschel",
    "(Bah! Quiet!!$RIt's just getting to the good part!$RDon't get in my way!!)",
)];

pub(super) const SPRING_MALE_STAY: &[Page] = &[(
    "Herschel",
    "(......Yes, that's right.$RI'll forgive no one who gets in my wa... Ohh!!$RTruly, truly disgraceful!!)",
)];

pub(super) const SPRING_MALE_INTERFERE: &[Page] = &[(
    "Herschel",
    "(I show no mercy, even to children... H-hey! W-wait!$RNo need to rush, I'll let you have a look later!)",
)];

pub(super) const SPRING_MALE_CAUGHT: &[Page] = &[
    ("Herschel", "Tch."),
    (
        "Herschel",
        "Stop interfering!$RIt's at the very best part right now!!",
    ),
    ("Woman's Voice", "(Kyaa~!! A peeper!)"),
    (
        "Herschel",
        "D-Drat!!$RI got carried away and raised my voice!",
    ),
    ("Herschel", "Ngh!! I'm leaving this to you!!"),
];

pub(super) const SPRING_FEMALE: &[Page] = &[
    (
        "Perceptive Woman",
        "I feel like someone's watching,$Rso I can't get changed......",
    ),
    ("", "(......Somehow you feel eyes on you.)"),
];

pub(super) const SPRING_FEMALE_LOOK: &[Page] = &[
    (
        "",
        "(......There's a hole in the wall.$RFrom the other side of the wall comes$Ra voice you've heard before.)",
    ),
    (
        "Mysterious Voice",
        "(Woo-hooooooo!$RDisgraceful, truly disgraceful......$RThe view from here is the very paradise I've been seeking......!)",
    ),
    (
        "",
        "(......The other side is the men's changing room!$RSomeone seems to be peeping in here!)",
    ),
];

pub(super) const SPRING_FEMALE_PEEK: &[Page] = &[
    ("Mysterious Voice", "(......!!)"),
    ("", "(......Someone is peeping!!)"),
];

pub(super) const SPRING_FEMALE_JAB: &[Page] = &[
    ("Mysterious Voice", "(......!!)"),
    ("Mysterious Voice", "(Gwaaahh!!)"),
    ("", "(The peeping Tom ran away!!)"),
];

pub(super) const WHALE_FEMALE: &[Page] = &[
    ("Herschel", "Hey there, young lady!"),
    ("", "(......His eyes are red.)"),
    ("Herschel", "......"),
    ("Herschel", ".........."),
    ("Herschel", "............"),
    (
        "Herschel",
        "......B-By the way, young lady.$RThis is sudden, but...... who exactly are you?",
    ),
];

pub(super) const WHALE_MALE: &[Page] = &[
    ("Herschel", "Yo, boy.$RGlad you made it out in one piece!"),
    (
        "Herschel",
        "Don't go blabbing about that place too much......",
    ),
    (
        "Herschel",
        "If that hole gets plugged up,$Rit would be a loss for me...... and for you too, surely.",
    ),
    ("Herschel", "Don't you think so, boy?"),
    ("Herschel", "By the way, boy!$R......Who exactly are you?"),
];

pub(super) const WHALE_TITANIA: &[Page] = &[
    (
        "Herschel",
        "I know you're not one of the$RTitania who live in this world.",
    ),
    (
        "Herschel",
        "With what purpose have you come to this world... no...... to this isolated dimension?",
    ),
];

pub(super) const WHALE_DOMINION: &[Page] = &[(
    "Herschel",
    "This is a world where the Titania live.$RSome Dominions live here too, but only a handful......$RWhat purpose would bring a Dominion like you$Rto a place like this?",
)];

pub(super) const WHALE_DEM_FEMALE: &[Page] = &[(
    "Herschel",
    "This is a world where the Titania live.$ROther races live here too, but only a handful......$RWhat purpose would bring a DEM young lady like you$Rto a place like this?",
)];

pub(super) const WHALE_TRUTH: &[Page] = &[
    ("", "<name>$Rexplained everything that had happened so far."),
    ("Herschel", "......I see."),
    (
        "Herschel",
        "......Then let me tell you the truth$Rabout the Titania...... no, about this town.",
    ),
    (
        "Herschel",
        "First, about the Titania World, where El Ciel stands,$Rthe place you said you were headed for......",
    ),
    (
        "Herschel",
        "......Unfortunately, this is not the Titania World;$Rit is a world that \"used to be the Titania World.\"",
    ),
    (
        "Herschel",
        "I have a fair guess as to the cause, but$Rit seems that only ECO Town was cut off from the Titania World$Rand cast out into this isolated dimension.",
    ),
    (
        "Herschel",
        "And we residents of ECO Town ourselves are bound$Rto this land by some mysterious power, unable to escape.",
    ),
    (
        "Herschel",
        "So it would be difficult for us$Rto intervene in your world......",
    ),
    (
        "Herschel",
        "Well, even if we were freed from this land,$Ronly a handful of the strife-hating Titania would lend you their strength.",
    ),
    (
        "Herschel",
        "......And then there's this Whale Rock.$RThis thing never existed in the Titania World to begin with.",
    ),
    (
        "Herschel",
        "My bet is that this whale is what$Rcreated the current situation......",
    ),
    (
        "Herschel",
        "But the inside of this thing is complicated in many ways,$Rso I can't quite get proof that the whale is the cause.",
    ),
    (
        "Herschel",
        "......That's everything my investigation has turned up,$Rfrom the day I was isolated in this world until today.",
    ),
    (
        "Herschel",
        "......If you seek further truth,$Rgo see this whale with your own eyes.",
    ),
    (
        "Herschel",
        "You should be able to learn what this world has become......",
    ),
    (
        "Herschel",
        "If there's anything you don't understand about this whale,$RI'll tell you whatever I know.",
    ),
    (
        "Herschel",
        "But there's no telling what might happen, or when......$RTry to get back to your own world as soon as you can.",
    ),
];

pub(super) const TEAM: &[Page] = &[
    ("R'lyeh", "Ah, welcome back~!$RAs for me, I found Titus♪"),
    (
        "Titus",
        "<name>, it's been a while since our adventure together at the Water Layer.$RI'll lend a hand to save the Dominion World too.",
    ),
    (
        "R'lyeh",
        "Oh, that's right!$RYou two went on an adventure together once, didn't you?",
    ),
    (
        "R'lyeh",
        "So, how did it go on your end?$RDid you find any good info on how to get to El Ciel?",
    ),
    ("", "<name>$Rtold everyone what had happened so far."),
    ("Marsha", "......I see."),
    (
        "Marsha",
        "Wait, so the lullaby I was told as a kid was actually true!?$RYou went from Uptown to an island full of Tinies,$Rcrossed that island's rainbow and got to ECO Town!?",
    ),
    (
        "Marsha",
        "But that place is the Titania World,$Rand yet a world that isn't the Titania World......",
    ),
    ("Marsha", "Titus, do you know anything about ECO Town?"),
    (
        "Titus",
        "Yes.$RThere certainly was a town called ECO Town in the Titania World.",
    ),
    (
        "Titus",
        "ECO Town was built as a place of entertainment for the Titania,$Rand it was very lively, they say......",
    ),
    (
        "Titus",
        "But one day, that town suddenly vanished without a trace......",
    ),
    (
        "Resistance Leader",
        "A town just suddenly vanished...?$RCan that really happen?",
    ),
    ("Titus", "Yes, it's the truth."),
    (
        "Titus",
        "But to the Titania, who cling to peace,$Rit was nothing more than an abhorrent incident.",
    ),
    (
        "Titus",
        "In the end, no investigation at all was made$Rinto ECO Town's disappearance, and on top of that,$Reven setting foot in that land was made taboo.",
    ),
    (
        "Resistance Leader",
        "That's awful......$RThey're supposed to be fellow members of the same race......",
    ),
    ("Titus", "......"),
    (
        "Emil",
        "......$R(Somehow, I feel like I've forgotten something really important......)",
    ),
    ("Marsha", "What's wrong, Emil?$RYou look pale."),
    ("Emil", "I-I'm fine.$RIt's nothing."),
    (
        "Titus",
        "......However.$RI've never heard of anything called Whale Rock.",
    ),
    ("Titus", "<name>, could you tell me$Rmore about Whale Rock?"),
    (
        "",
        "<name> told them in detail about Whale Rock$Rand about the man investigating it alone,$R\"Herschel.\"",
    ),
    ("Titus", "......What?$R......Herschel, you say!?"),
    ("Marsha", "Wh-What's wrong, Titus?"),
    (
        "Titus",
        "What's wrong? What isn't......$RThat's the name of my...... my missing father!",
    ),
    ("Marsha", "Your father went missing, Titus!?"),
    (
        "Titus",
        "......Yes.$RThe day ECO Town vanished,$Rmy father vanished too......",
    ),
    ("Titus", "......To think he was still alive........."),
    (
        "Resistance Leader",
        "Hmm......$RHe's family of one of our allies. I'd really like to save him, but......",
    ),
    (
        "Resistance Leader",
        "......Hey, Dr. Stein, can you do something?",
    ),
    ("Dr. Stein", "......Very well."),
    (
        "Dr. Stein",
        "Leave it to me!!$RNothing is impossible for Stein!!$RNothing!! No-thing!!",
    ),
    (
        "Resistance Leader",
        "Sorry to pile this on when you're building the device too.$RI owe you one, Doc!",
    ),
    (
        "Dr. Stein",
        "Ahh~, of course, of course!$RA hot spring! Riches galore!!$RLovely, simply irresistible......",
    ),
    (
        "R'lyeh",
        "......W-Well,$Rhis goal's a little off, but he seems motivated......$RLet's leave this to the Doctor.",
    ),
    ("R'lyeh", "And to his assistant Emil, too!"),
    ("Emil", "Whaaat!!"),
    (
        "Dr. Stein",
        "Ho ho.$RNow then, Emil, my boy!$RA bit of sweat before the hot spring!!",
    ),
    ("Emil", "N-No way~......"),
    (
        "Emil",
        "Come on, take this nail$Rout of my head already, Doctor~.",
    ),
    (
        "R'lyeh",
        "So, the Doctor, Emil and I will develop$Ra device to break the DEM barrier!$RAnd we'll also investigate ECO Town!",
    ),
    ("Titus", "......I'll look into Whale Rock......"),
    (
        "R'lyeh",
        "<name>, I guess you're$Rfree to do as you like for a while?$RYou've been on the move nonstop lately,$Rso rest, train, spend your time$Rhowever you want, okay?$ROnce you're done, come back here to the Resistance HQ.",
    ),
    (
        "R'lyeh",
        "Well then, for a while,$RTeam R'lyeh is disbanded!$RSee you again, everyone!",
    ),
];
