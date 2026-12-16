//! The dialog of Shared Feelings, one constant per scene (`$R` = line break, `<name>` = the PC).

use super::Beat::{self, Ask, Say};
use crate::main_story::Page;

/// Step #1: Emil and Marsha are worried about R'lyeh, up to the menu.
pub const EMIL_WORRY: &[Page] = &[
    ("Emil", "Ah, <name>!"),
    (
        "Marsha",
        "You came at just the right time.$RI was just about to go$Rlooking for you, <name>.",
    ),
    (
        "Emil",
        "Actually...... there's something I wanted to talk to you about.",
    ),
    ("Emil", "It's about R'lyeh...... you see."),
];

/// Step #1, "I'll hear you out later".
pub const EMIL_BUSY: &[Page] = &[
    (
        "Emil",
        "Ah, sorry...... looks like you're busy......$RSorry for holding you up.",
    ),
    (
        "Emil",
        "I'd be glad if you could hear me out when you have time.",
    ),
];

/// Step #1, "Is something wrong with R'lyeh?": Emil asks the PC to cheer R'lyeh up.
pub const EMIL_REQUEST: &[Beat] = &[
    Say(&[
        (
            "Emil",
            "Um...... do you remember the earlier fight with Hastur?$RHow in that fight Belial and Lily...... well...... fell into Cthulhu's great hole$Rand went missing......",
        ),
        (
            "Marsha",
            "Since then the Titania Dragon has been searching for$RBelial and Lily...... but it seems he hasn't found them.",
        ),
        (
            "Marsha",
            "That's probably why R'lyeh has been so down......",
        ),
        (
            "Emil",
            "Yeah...... in front of us she puts on a brave face and acts cheerful,$Rbut it feels forced.",
        ),
        (
            "Marsha",
            "Honestly...... does she think Emil and I, who've known her$Rthis long, wouldn't notice?!",
        ),
        (
            "Emil",
            "Well, in the end R'lyeh always worries about$Rthe mood in the party.",
        ),
        (
            "Emil",
            "Back when Lily was carried off by the Titania Dragon, too,$Rshe tried so hard to cheer the party up......$RMaybe she acts bright without even realizing it, even when it's hard......",
        ),
        (
            "Marsha",
            "If it's hard on her, I wish she'd just tell us......$RMaybe knowing each other this long makes it harder to be honest......",
        ),
        ("Emil", "......Maybe so."),
        (
            "Emil",
            "......So, here's my request to you:$Rcould you go see R'lyeh and cheer her up?",
        ),
        (
            "Emil",
            "R'lyeh will probably act tough in front of Marsha and me......$Rbut I think she'll be honest with you.",
        ),
        ("Emil", "So...... can I leave R'lyeh to you?"),
    ]),
    Ask("About R'lyeh......", "Leave it to me!"),
    Say(&[
        ("Emil", "Thanks, that helps a lot!"),
        (
            "Marsha",
            "Lately R'lyeh seems to go off to the east of the Emil world a lot.$RShe's probably out east right now, too.",
        ),
        ("Emil", "I'm counting on you...... with R'lyeh."),
    ]),
];

/// Step #2: R'lyeh on the Eastern Acronia Terrace.
pub const RLYEH_TERRACE: &[Beat] = &[
    Say(&[
        (
            "R'lyeh",
            "Oh, if it isn't <name>!$RWhat's up, coming all the way out here alone......--",
        ),
        (
            "R'lyeh",
            "Ah, I get it!$RYou wanted to go adventuring with me, right?",
        ),
        ("R'lyeh", "Oh, I get it, I totally get it!"),
        (
            "R'lyeh",
            "Maybe because I got so strong training with the Titania Dragon,$RI just can't hold back the urge to cut loose!",
        ),
        (
            "R'lyeh",
            "Oh yeah, listen to this!$RA wild boar was causing trouble and the people of Fareast were at their wits' end,$Rso they asked me, the hero, to get rid of it!",
        ),
        (
            "R'lyeh",
            "Of course, I took care of that troublemaking boar!",
        ),
        (
            "R'lyeh",
            "And then all sorts of people thanked me!$RThey even gave me vegetables from their fields, I'm so proud♪",
        ),
        (
            "R'lyeh",
            "Looks like we've gotten famous already,$Rso I'll have to hide my face when I go out.",
        ),
        (
            "R'lyeh",
            "After all, I'm the great hero who saved$Rboth the Emil world and the Dominion world♪",
        ),
        (
            "R'lyeh",
            "What'll I do if a Lady R'lyeh fan club starts up?!$RHoo boy, I just can't handle it, really♪$RAhahaha!",
        ),
    ]),
    Ask("R'lyeh......", "Aren't you pushing yourself?"),
    Say(&[
        (
            "R'lyeh",
            "Huh......---- What? Pushing myself? What are you talking about?$RI-I'm not pushing myself or anything......",
        ),
        (
            "R'lyeh",
            "Honestly, I don't get what you're saying.$RMe! Pushing myself! Over what, exactly?!",
        ),
    ]),
    Ask("That's......", "Point out the missing Belial and Lily"),
    Say(&[
        ("R'lyeh", "I-I'm not worried about those two or anything!"),
        (
            "R'lyeh",
            "They're strong...... I know that better than anyone!$REven if they got thrown into another world, they're definitely alive!",
        ),
        (
            "R'lyeh",
            "Even the Titania Dragon said so!$R\"That great hole may connect to another dimension,$Rand Belial and Lily may simply have moved to another dimension\"!",
        ),
        (
            "R'lyeh",
            "If the guardian of the world says so, it can't be a lie......$RSo that means they're alive, right?!",
        ),
        (
            "R'lyeh",
            "They won't die...... right, there's no way those two would die......!!$RThey'll be...... they'll be back soon......!!!",
        ),
    ]),
    Ask("No......", "I never said Belial and Lily were dead"),
    Say(&[
        ("R'lyeh", "Ah.........------"),
        (
            "R'lyeh",
            "..............................Sorry.........$RI just...... lost my temper......",
        ),
        (
            "R'lyeh",
            "Ahh...... at this rate I can't even blame Titus...... haha......",
        ),
        ("R'lyeh", "............"),
        (
            "R'lyeh",
            "When Belial and Lily disappeared...... at first it was a shock.",
        ),
        (
            "R'lyeh",
            "But when the Titania Dragon told me Belial and Lily$Rmight still be alive, I had hope,$Rand I was truly saved......---at the time.",
        ),
        (
            "R'lyeh",
            "We got stronger through training, Hastur joined us thanks to the power of feelings......$REverything was going so smoothly that it felt like$R\"Belial and Lily must be alive too.\"",
        ),
        (
            "R'lyeh",
            "But once the heat of training cooled and time passed...... still$Rno word at all from the Titania Dragon......$Rand bad thoughts kept growing and growing......",
        ),
        ("R'lyeh", "That maybe the two of them were already......"),
        (
            "R'lyeh",
            "Before I knew it I couldn't sit still, and without waiting for word$Rfrom the Titania Dragon, I started searching for Belial and Lily myself.",
        ),
        (
            "R'lyeh",
            "That's why I came here, too: to look for Belial and Lily.",
        ),
        (
            "R'lyeh",
            "I looked into it a lot, and the place where Cthulhu's great hole is,$Rin the Emil world, is right here...... the \"Eastern Acronia Terrace\".",
        ),
        (
            "R'lyeh",
            "If the far side of the great hole was the Emil world,$Rthe two of them might be somewhere around here......----$RThat's what I thought, so I searched every corner of this area......",
        ),
        ("R'lyeh", "But I can't find them............"),
        ("R'lyeh", "They're...... nowhere......"),
        (
            "R'lyeh",
            "If I'd been stronger...... maybe this wouldn't have happened......",
        ),
        (
            "R'lyeh",
            "If I'd had more power...... I could have stopped Hastur,$Rand Belial and Lily might never have gone missing......!",
        ),
        (
            "R'lyeh",
            "What do I do, <name>......!$RWhat if...... what if they're dead......!",
        ),
        ("R'lyeh", "I...... I...... uuu......!"),
    ]),
    Ask("Then", "Let's go see the Titania Dragon"),
    Say(&[
        (
            " ",
            "Belial and Lily are surely alive.$RYou suggested going to ask the Titania Dragon$Ryourselves instead of waiting for word.",
        ),
        ("R'lyeh", "S...... sor...... I did it again.........!"),
        (
            "R'lyeh",
            "Right...... that's right...... if no word comes,$Rwe can just go and ask ourselves......!",
        ),
        (
            "R'lyeh",
            "Yes, that's it......!$RWhy should I, of all people, wait on pins and needles$Rfor word from that little-squirt guardian!$RGoing to ask directly is way faster!!",
        ),
        (
            "R'lyeh",
            "Now that it's decided, let's call Emil and Marsha$Rand set off for El Ciel right away!$RI'd like to see Titus and Tita too♪",
        ),
        (
            "R'lyeh",
            "......Hehe♪$RThanks, <name>!$RGetting what was bottled up off my chest feels so much better.",
        ),
        (
            "R'lyeh",
            "I wonder if Emil and the others are in Acropolis City......$RLet's go there for now♪",
        ),
    ]),
];

/// Step #3: Titus and Tita bring the Titania Dragon's message.
pub const EMIL_MESSAGE: &[Page] = &[
    ("Emil", "Ah, <name>!$RAnd R'lyeh too!"),
    (
        "R'lyeh",
        "Huh, Titus and Tita......?$RWeren't you two in the Titania world?",
    ),
    (
        "Titus",
        "About that: Tita and I came to deliver$Ra message from the Titania Dragon.",
    ),
    ("R'lyeh", "A message?"),
    (
        "R'lyeh",
        "......D-don't tell me, you found out something about Belial and Lily?!",
    ),
    ("Titus", "No...... unfortunately it isn't about them......"),
    ("R'lyeh", "O-oh......"),
    ("Tita", "I-I'm so sorry......!"),
    ("R'lyeh", "N-no, I'm sorry!"),
    (
        "R'lyeh",
        "It's not your fault, Tita, Titus!$RDon't worry about it♪",
    ),
    ("R'lyeh", "So, what does that little squirt want?"),
    (
        "Titus",
        "Calling the guardian of the world a little squirt......----",
    ),
    ("Titus", "No, never mind that for now......"),
    (
        "Tita",
        "Actually, it seems Hastur and the Titania Dragon worked together$Rand made a device that purifies the miasma!",
    ),
    (
        "Titus",
        "Apparently it's a device that can purify Cthulhu's miasma$Rjust by putting the power of feelings into it...... it does what its name says.",
    ),
    (
        "Titus",
        "Anyway, he says he'll explain the details once everyone is together.",
    ),
    (
        "R'lyeh",
        "I see...... well, I had business with the Titania Dragon anyway......",
    ),
    (
        "R'lyeh",
        "Perfect timing.$RBut you said once everyone's together: where's Marsha?",
    ),
    (
        "Emil",
        "Before you and <name> arrived,$RMarsha and I heard the story from Titus.",
    ),
    (
        "Emil",
        "So Marsha went ahead to the Titania world$Rand is getting the ship ready.",
    ),
    ("R'lyeh", "Ahh...... so we kept you all waiting......"),
    ("R'lyeh", "Then we'd better catch up with Marsha quickly!"),
    (
        "Emil",
        "Right, I'll bring out my flying garden, so let's all go to Sky Tower Island together.",
    ),
    ("Tita", "Off we go to the Titania world!"),
];

/// Step #4: Marsha at the ship, up to the menu.
pub const MARSHA_SHIP: &[Page] = &[
    ("Marsha", "Ah, everyone's here!"),
    ("R'lyeh", "Sorry, Marsha! Looks like we kept you waiting!"),
    ("Marsha", "Oh, no. I haven't been waiting that long."),
    (
        "R'lyeh",
        "Come on, come on, let's hurry to the Titania Dragon!",
    ),
    ("Emil", "Whoa, wait! It's dangerous to rush aboard!"),
    ("Marsha", "........."),
    (
        "Marsha",
        "(whisper)$R(R'lyeh seems to have cheered up a little.$RThanks, <name>♪)",
    ),
];

/// Step #4, after boarding: the two Hasturs meet in Fareast.
pub const TWO_HASTURS: &[Page] = &[
    (
        "Hastur",
        "So this is it...... the place where the Titania Dragon sensed the miasma.........",
    ),
    (
        "Hastur",
        "And I can feel it, that monster's...... Hastur's presence......!",
    ),
    (
        "Hastur",
        "I'll stop him...... I won't let him lay a hand on the people of this world.",
    ),
    ("Hastur", "Even if...... it costs me my entire existence."),
    ("Hastur", "What is that......---"),
    (
        "Hastur",
        "This strange feeling...... the same power as mine...... the same existence......?",
    ),
    (
        "Hastur",
        "I see, I thought the will that resisted inside me had vanished......$Rso that man over there is that will given form......?",
    ),
    ("Hastur", "If so, his existence is dangerous......"),
    (
        "Hastur",
        "Since he has the same power as me, there's no telling what effect$Rhe could have on Cthulhu's revival......",
    ),
    (
        "Hastur",
        "......Then I'll nip it in the bud...... right here and now---------!",
    ),
];

/// Step #5: the Titania Dragon's room in the El Ciel tower.
pub const TITANIA_DRAGON: &[Page] = &[
    ("Titus", "Titania Dragon, I've brought everyone."),
    ("Titania Dragon", "Ah, <name>!$RAnd everyone else too!!"),
    ("Tita", "Oh, where is Hastur?"),
    ("Titania Dragon", "W-we've got big trouble!!"),
    (
        "Emil",
        "I-it's rare to see the Titania Dragon this flustered......$RDid something happen?",
    ),
    (
        "Titania Dragon",
        "I've been tracking the whale's miasma that clings to Hastur for a while......$Rand I finally sensed its presence in the Emil world!",
    ),
    ("Titus", "You mean you know where Hastur is?!"),
    ("Titania Dragon", "Yes, yes, but......"),
    (
        "Titania Dragon",
        "When I told Hastur, he said \"I'll stop him\"$Rand rushed out of here!",
    ),
    (
        "Titania Dragon",
        "He said he'd only keep watch on Hastur$Runtil <name> and the others arrived......",
    ),
    (
        "Titania Dragon",
        "But in his eyes I saw a firm resolve to stop Hastur$Reven if it meant they'd both go down......",
    ),
    ("Marsha", "Wh-what did you say......?!"),
    (
        "Emil",
        "Hastur...... could it be he didn't want to cause us trouble......?",
    ),
    ("R'lyeh", "Honestly, didn't we say we're a party......!"),
    (
        "Titania Dragon",
        "I sensed the miasma in the east of the Emil world......$RI'm sure Hastur is heading there too.$RYou all hurry there too!$RIf something happens to him, we won't be able to find Hastur!",
    ),
    (
        "Titus",
        "That's right...... all the Titania Dragon can sense is$Rthe Cthulhu miasma that the enemy Hastur gives off......",
    ),
    (
        "Titus",
        "If the enemy Hastur possesses someone and hides in their body,$Ronly he can see through it......$RTo keep Hastur from escaping, we must protect him no matter what.",
    ),
    (
        "Marsha",
        "The east of the Emil world...... that's the direction of Fareast!",
    ),
    ("Emil", "Right, let's hurry to Fareast!"),
    (
        "R'lyeh",
        "Honestly, why do the guys in our party$Rnever take care of themselves!",
    ),
    (
        "Titania Dragon",
        "Ah, wait a moment!$RIf you're going to the Emil world, I want you to take this!",
    ),
    ("Emil", "Ah, could this be......!"),
    (
        "Titania Dragon",
        "Yes, I think you heard from big sister Tita and Titus,$Rbut this is the device that purifies Cthulhu's miasma.$RHastur and I simply call it the \"Miasma Purifier\".",
    ),
    ("R'lyeh", "Amazing! How do you use it?"),
    (
        "Titania Dragon",
        "When you put the power of feelings into this device, it can purify$Rthe miasma around it.$RThe more power of feelings you put into it,$Rthe wider the area it can purify.",
    ),
    (
        "Emil",
        "So what we did before, purifying the miasma in the Emil world,$Rcan now be done with a machine.",
    ),
    (
        "Titania Dragon",
        "Yes, from what Hastur told me, every time the miasma was purified$Rit put a heavy burden$Ron <name>.$RWith this device that burden should be greatly reduced.",
    ),
    (
        "Tita",
        "Amazing! To make a device like this,$Ras expected of the Titania Dragon!",
    ),
    ("Titania Dragon", "Ehehe, you're making me blush♪"),
    (
        "Titania Dragon",
        "Oh, right, there's still more that's great about this device!$RI raised its conversion efficiency for the power of feelings,$Rso it can purify the miasma with less$Rpower of feelings than you used to use.",
    ),
    (
        "Titania Dragon",
        "While Belial and Lily have been gone,$Ryou haven't had enough power of feelings to purify the miasma, right?$RWith this device, I think it can make up for$Rabout two people's worth of the power of feelings.",
    ),
    (
        "R'lyeh",
        "By the way, Titania Dragon.$RHave you found out anything about where Belial and Lily are?",
    ),
    (
        "Titania Dragon",
        "Mmm...... sorry, actually I still don't know.",
    ),
    (
        "Titania Dragon",
        "A lot of time has passed since then, so I know you're$Rworried, but......$RAs long as my thread of thought is connected to them, they're all right! There's hope!",
    ),
    ("Titania Dragon", "S-so, um...... uhh......"),
    (
        "R'lyeh",
        "......Hah, a little squirt shouldn't try so hard to be considerate!",
    ),
    (
        "R'lyeh",
        "If you say they're all right, that's good enough for me.",
    ),
    ("Tita", "R'lyeh, are you all right............?"),
    (
        "R'lyeh",
        "Totally fine! Sorry for making you worry about me♪",
    ),
    (
        "R'lyeh",
        "Now, Hastur's in the Emil world, right?$RHe's probably spreading miasma too, so it's time for the heroes to step in!!",
    ),
    ("Titus", "Y-yes, that's right!"),
    (
        "Titus",
        "A meek R'lyeh is just creepy.$RI'd be troubled if she weren't at least this lively.",
    ),
    (
        "R'lyeh",
        "Wh-what's that supposed to mean!!$RI'm a lovely, graceful maiden too, you know!!",
    ),
    (
        "Titus",
        "Hmph, use words like that once you've become a goddess like Tita.",
    ),
    (
        "R'lyeh",
        "Don't mess with me, you sis-con!!$RNo, you're a Tita-con now!!!",
    ),
    ("Tita", "What is a Tita-con?"),
    (
        "Marsha",
        "Okay, okay, that's enough joking...... let's get going!",
    ),
    ("Emil", "Right, off to Fareast!"),
];

/// Step #6: Emil on Sky Tower Island, up to the menu.
pub const EMIL_SKY_TOWER: &[Page] = &[
    ("Emil", "Ah, <name>!"),
    (
        "Emil",
        "I'm worried about Hastur......$RLet's hurry to Fareast on my flying garden!",
    ),
];

/// Step #6, "Go get ready".
pub const EMIL_GET_READY: &[Page] = &[("Emil", "Got it!$RGet ready as fast as you can!")];

/// Step #6, "Go to Fareast together".
pub const EMIL_TO_FAREAST: &[Page] = &[(
    "Emil",
    "Got it!$RThen get on the flying garden! We'll leave right away!!",
)];

/// Step #7: the suffering residents, Titus stays behind, Hastur meets Dionis.
pub const FAREAST: &[Beat] = &[
    Say(&[
        ("Suffering Resident", "Guuuh, uuuuuh!!"),
        (
            "Suffering Resident",
            "It hurts, I don't know why, but my body...... uuugh!",
        ),
        (
            "Suffering Resident",
            "The pain is driving me out of my head......!",
        ),
        ("Tita", "Th-this is terrible, everyone is suffering!"),
        (
            "Titus",
            "Ngh, my skin stings......... it's like being inside the whale......!",
        ),
        ("R'lyeh", "That's how thick the miasma has gotten!"),
        ("Emil", "That means Hastur must be here......!"),
        (
            "Marsha",
            "Hastur should be here too!$RLet's hurry and find him!",
        ),
        (
            "Tita",
            "Before that, let's get the suffering people out of Fareast!",
        ),
        ("Emil", "Ah, Tita!!"),
        (
            "Tita",
            "U-um! Are you all right?$RYou'll surely feel better once you leave here.$RLet's get out of town and go to Acropolis City!",
        ),
        ("Suffering Resident", "M-my heaaad...... uuuuuuugh!!!"),
        ("Tita", "U-um---------"),
        ("Suffering Resident", "Waaaaaaaaaaaaaaah!!"),
        ("Tita", "Eek.........!"),
        ("Transformed Resident", "WOOOOOOOH!"),
        ("Titus", "Tita, look out!!"),
        ("Tita", "B-brother......!"),
        ("Titus", "Are you all right, Tita?!"),
        (
            "Suffering Resident",
            "H-hey...... what, a person just...... turned into a monster?!",
        ),
        ("Transformed Resident", "WOOOOOOOH!"),
        ("Suffering Resident", "Waaaaah, ruuuun!!"),
        ("Marsha", "Th-the townspeople are fleeing outside!"),
        (
            "Titus",
            "But that's fine...... if they leave this miasma-filled town,$Rat least they won't turn into monsters......!",
        ),
        (
            "Titus",
            "<name>!$RI'll deal with this one.$RYou all go on ahead and find Hastur.",
        ),
        (
            "Titus",
            "If anything happens to him, we won't be able$Rto detect the enemy Hastur!",
        ),
        (
            "Titus",
            "If that happens, we'll be left watching Cthulhu revive,$Rliterally sucking our thumbs!",
        ),
        ("Emil", "B-but Titus......!"),
        ("Emil", "-----------Waaah!"),
        (
            "R'lyeh",
            "That tremor and blast just now...... that must be a magic explosion!",
        ),
        (
            "Titus",
            "Ngh...... there's no time to hesitate!$RGo, <name>!",
        ),
        ("Tita", "Brother, I'll stay and fight too!"),
        (
            "Titus",
            "Tita...... I'll accept just your words and your kindness.$RWith those alone, I can fight any enemy.",
        ),
        ("Titus", "So for now, go with <name>$Rand stop Hastur."),
        (
            "Titus",
            "Hastur has grown stronger by gaining the power of feelings.$RTo stand up to him, you'll surely need your power, Tita.",
        ),
        ("Tita", "Brother......!"),
        ("Tita", "......I understand.$RI'll go with <name>!"),
        (
            "R'lyeh",
            "Titus, if you disappear on us too...... I won't forgive you!",
        ),
        (
            "Marsha",
            "As soon as we find Hastur, we'll come back to help you too!",
        ),
    ]),
    Ask("Got it", "Don't push yourself"),
    Say(&[
        ("Titus", "Yes, leave this to me."),
        ("Emil", "Let's go, everyone!"),
        ("Titus", "......They're gone."),
        (
            "Titus",
            "Now then, your opponent is me.$RStill, how do I fight a foe that magic doesn't work on......",
        ),
        ("Girl's Voice", "In a pinch, Mister Titania?"),
        ("Titus", "Hm? You're---------------!"),
        ("Dionis", "Kukuku...... so you can hold your own a little."),
        (
            "Hastur",
            "Hmph, a sneak attack, how petty.$RBut a trick like that won't work on me in a million years, you know?",
        ),
        (
            "Dionis",
            "I see...... that exchange just answered my question.",
        ),
        (
            "Dionis",
            "You can sense exactly the presence I've hidden completely by possession, can't you?",
        ),
        (
            "Dionis",
            "And a power wave identical to mine...... going by that......",
        ),
        ("Dionis", "You're another me, born for some reason."),
        ("Hastur", "Exactly...... right!!!"),
        ("Dionis", "Whoa, close one."),
        (
            "Dionis",
            "Just as my sneak attacks don't work on you,$Ryour sneak attacks don't work on me either...... kukuku.",
        ),
        (
            "Hastur",
            "So you can see the flow of my power too......$RHa, we've become quite a nuisance to each other, haven't we?",
        ),
        ("Emil", "Hastur!!!"),
        ("Hastur", "<name>!$REmil, R'lyeh, Marsha, Tita!"),
        ("Tita", "Thank goodness, you're safe!"),
        (
            "R'lyeh",
            "Geez! Don't go running off on your own!$RIf you're gone, we can't tell where$Rthe enemy Hastur is!!",
        ),
        ("Hastur", "S-sorry......"),
        ("Marsha", "Save the lecture for later, Hastur!"),
        (
            "Emil",
            "Right, if you came here, the enemy Hastur is here, isn't he?",
        ),
        (
            "Emil",
            "The miasma in town is getting terrible right now.$RWe have to stop Hastur fast......!",
        ),
        ("Hastur", "Yes, he's right in front of us."),
        (
            "Emil",
            "Wha......!$RYou're the adventurer who was hurt at Cape Easto......!",
        ),
        (
            "Marsha",
            "Just like you controlled <name> by possession,$Ryou're controlling that adventurer's body by possession this time too......!",
        ),
        ("Dionis", "Ku.........-----"),
        ("Dionis", "Kukukukuku, exactly."),
        (
            "Dionis",
            "As expected, the second time around even a dim-witted lot can figure it out.",
        ),
        ("R'lyeh", "Making fun of us......!"),
        ("Emil", "Hastur! Stop spreading the miasma!"),
        (
            "Emil",
            "It's us you hold a grudge against, isn't it?$RI won't forgive you for dragging in people who have nothing to do with this!",
        ),
        (
            "Dionis",
            "That's exactly what has nothing to do with me.$RSure, the people here seem to have been hit by the Cthulhu miasma I carry$Rand turned into monsters--------",
        ),
        ("Dionis", "But why should I be the one to stop it?"),
        (
            "Dionis",
            "They'll all be swallowed by Cthulhu soon anyway......!$RThe only difference is whether they become monsters first$Ror after being swallowed!",
        ),
        ("R'lyeh", "Why you......!!"),
        (
            "Hastur",
            "There's no talking to him...... no, rather, he has no intention of talking.$RWith someone like this...... all we can do is crush him by force.",
        ),
        (
            "Dionis",
            "You get it, as expected of my other half.$RKukuku......!",
        ),
        (
            "Dionis",
            "Well then, other half and all......$RI'll wipe out every one of you right here!!",
        ),
        ("Hastur", "Hmph...... try it if you can!"),
    ]),
];

/// Step #8: before the Dionis fight, up to the menu.
pub const DIONIS_FIGHT: &[Page] = &[
    (
        "Emil",
        "Marsha, back us up from the rear!$RIf Hastur tries to run, stop him with everything you've got!",
    ),
    ("Marsha", "Got it!"),
];

/// After the Dionis fight: the townsfolk turn on the party, the Lore arrive.
pub const DIONIS_AFTER: &[Beat] = &[
    Say(&[
        ("Emil", "Hah...... hah...... how's that!"),
        (
            "Dionis",
            "............I never thought you'd grown this strong......",
        ),
        (
            "Dionis",
            "With this adventurer's latent ability, I'm nowhere near a match for you now.",
        ),
        (
            "R'lyeh",
            "Hmph, sore loser!$RThe me of now could beat you even at full strength!!",
        ),
        ("Dionis", "Don't get cocky, little girl......--------"),
        (
            "Neighborhood Chairman",
            "Dionis...... is that you, Dionis?!",
        ),
        ("Emil", "N-Neighborhood Chairman!"),
        (
            "Neighborhood Chairman",
            "You're the heroes who saved the town before......!",
        ),
        (
            "Egit",
            "Wh-what's going on, why are the heroes fighting Dionis......?",
        ),
        (
            "Neighborhood Chairman",
            "You lot, this is no time to be quarreling!$RTh-the townspeople have turned into monsters again!!$RWe must join forces here......----",
        ),
        ("Dionis", "Kuku............kukukukuku........."),
        ("Neighborhood Chairman", "Dionis......?"),
        ("Dionis", "You've got it wrong, Chairman......"),
        (
            "Dionis",
            "The ones we people of Fareast should join forces to fight are......",
        ),
        ("Dionis", "----the ones right in front of us, aren't they?"),
        ("Emil", "Wha......!!"),
        (
            "Neighborhood Chairman",
            "What are you saying, Dionis......?$RThese folks are heroes who protected the town before......---",
        ),
        ("Dionis", "It's the other way around, old man."),
        (
            "Dionis",
            "These guys are the very cause of the residents turning into monsters!",
        ),
        ("Neighborhood Chairman", "What?!"),
        ("Dionis", "Don't you think it's strange?"),
        (
            "Dionis",
            "Until now Fareast was a peaceful, lush green, tranquil land!$RIt's a town adventurers drop by, so there was some trouble now and then, but......",
        ),
        (
            "Dionis",
            "Before these guys came here, no one had ever$Rturned into a monster, right?",
        ),
        ("Neighborhood Chairman", "Th-that's true......... but-----"),
        ("Leos", "......I...... I saw it......"),
        ("Neighborhood Chairman", "Hm?"),
        ("Leos", "A person...... turning into a monster.........!"),
        ("Leos", "Dionis is right...... that guy definitely......"),
        (
            "Leos",
            "turned into a monster when that Titania girl$Rgot close to him......!",
        ),
        ("Neighborhood Chairman", "Wh...... what......!"),
        ("Tita", "Th-that's not it......! That was-----"),
        (
            "Emil",
            "Th-that's right! Tita was trying to help that person-----!",
        ),
        (
            "Leos",
            "S-stop!! Don't come near me!$RY-y-you're going to turn me into a monster too, aren't you!",
        ),
        ("Emil", "N-no...... I'm......"),
        ("Emil", "Anyway, please listen to us!$REveryone!"),
        ("Egit", "Eek...... stay away......!!"),
        ("Emil", "Everyone.........------"),
        (
            "R'lyeh",
            "What is going on...... why does everyone believe what he says......!",
        ),
        (
            "Hastur",
            "Probably the effect of the miasma......$RAt this concentration, those without resistance suffer mental disturbance.",
        ),
        (
            "Hastur",
            "The residents here right now......$Rprobably can't think straight.",
        ),
        ("Marsha", "What did you say......?!"),
        ("Emil", "E-everyone...... listen to us......!"),
        (
            "Dionis",
            "Come on, everyone! Now is the time to join forces!$RCapture these guys in front of us and protect the peace of Fareast!",
        ),
        ("Hastur", "Tch......! Shut up! Be quiet!!"),
        ("Dionis", "Whoa, close one, close one......"),
        (
            "Dionis",
            "Right now I'd like to save my strength for Cthulhu's revival......",
        ),
        (
            "Dionis",
            "So I'll be withdrawing for now.$RYou all can go ahead and fight among your own kind!$RKukuku...... hahahahahaha!",
        ),
        (
            "R'lyeh",
            "H-hey, Hastur got away!$RWe have to go after him......!",
        ),
        (
            "Marsha",
            "......R'lyeh, we may not be in a position to say that......",
        ),
        ("R'lyeh", "Huh......?"),
        (
            "Emil",
            "N-Neighborhood Chairman, we're just adventurers!$RYou've helped us with quests so many times before!",
        ),
        ("Neighborhood Chairman", "..............."),
        ("Emil", "Chair...... man?"),
        (
            "Neighborhood Chairman",
            "Everyone, take up arms.........$RSeize...... these people!",
        ),
        ("Emil", "Whaaat?!"),
        (
            "Leos",
            "Yeah...... if we're too scared of turning into monsters......$Rthey'll turn all of us into monsters......",
        ),
        (
            "Egit",
            "I've got a wife and a daughter......$RI'll never let them be turned into monsters......!$REveryone, let's join forces and capture these guys!",
        ),
        ("R'lyeh", "H-hey, isn't this bad......?"),
        ("Emil", "<name>, what do we do?!"),
    ]),
    Ask("Now is", "the time to use the Miasma Purifier!"),
    Say(&[
        (
            "Emil",
            "That's right! The Titania Dragon$Rgave us the Miasma Purifier!",
        ),
        (
            "Marsha",
            "Right, if we purify the miasma around here,$Reveryone might come back to their senses!",
        ),
        ("Tita", "Please wait! Brother isn't here!!"),
        (
            "Hastur",
            "Still, even with Titus here, I don't think this is a situation$Rwhere we could calmly use the device......",
        ),
        ("R'lyeh", "Wh-what do we do......!"),
        ("R'lyeh", "At a time like this......----"),
        (
            "R'lyeh",
            "If only Belial and Lily were here at a time like this.........!",
        ),
        ("Neighborhood Chairman", "Seize...... these peopleee!"),
        ("R'lyeh", "Belial...... Lily......!!"),
        ("???", "Hold it right there!!!"),
        (
            "Alucard",
            "I will not allow anyone to lay a hand on <name>!",
        ),
        (
            "Kiyohime",
            "Hey, Alca!$RWhat are you doing, looking cool all by yourself?$RI told you, no getting ahead of the rest of us!",
        ),
        (
            "Le Fay",
            "We came because we heard the people of Fareast were suffering......$Rbut who'd have thought things had come to this......",
        ),
        (
            "Le Fay",
            "If this leads to a crisis for the world,$Rnow is the time the power of a witch is needed, isn't it, my master?",
        ),
    ]),
    Ask("Huh?", "Alucard! Kiyohime! Le Fay!"),
    Say(&[
        (
            "Paracelsus",
            "Physical labor is not my forte, but explaining reason to people is my turn, is it not?",
        ),
        (
            "Paracelsus",
            "Well, whether that means anything to those who have lost their senses, I cannot say.",
        ),
        (
            "Mephistopheles",
            "Why should a devil have to deal with people who've lost their senses?",
        ),
        (
            "Mephistopheles",
            "If anything, making them lose their senses and then closing a contract$Rwould be more devil-like......",
        ),
        (
            "Tamamo",
            "<name>-chan!$RBig sister and the others came to help!",
        ),
    ]),
    Ask("......!!", "Paracelsus! Mephisto! Tamamo!"),
    Say(&[
        ("Emil", "Wh-who are you people......?!"),
        (
            "Le Fay",
            "We are the Lore...... those born from stories......",
        ),
        ("Le Fay", "But we have no time to chat leisurely right now."),
        (
            "Le Fay",
            "For the details, ask our master......$Rask <name>.",
        ),
        ("Marsha", "You'll help us?"),
        (
            "Mephistopheles",
            "Yes, just this once it's a truly bleeding-heart special.",
        ),
        (
            "Mephistopheles",
            "Normally I'd take your life as the price of the contract......$Rbut with the world in crisis, it can't be helped.",
        ),
        (
            "Neighborhood Chairman",
            "Who are you people?!$RIt's those folks there we have business with!",
        ),
        (
            "Tamamo",
            "That's not something we can agree to, right, Kiyohime-chan?",
        ),
        (
            "Kiyohime",
            "Yes, even if <name>-sama$Ris betrayed by this town...... by the world,$RI will follow and keep supporting them!",
        ),
        (
            "Kiyohime",
            "The one who captures$R<name>-sama's heart...... is me, after all......",
        ),
        (
            "Kiyohime",
            "If you want to capture <name>-sama,$Ryou'll have to beat me first!",
        ),
        (
            "Le Fay",
            "Hmm, that's not wrong, but the nuance is a little off......",
        ),
        ("Alucard", "......Even so.........------------"),
        (
            "Alucard",
            "The divine weapon crafting the other day, and now this......$Rlately I feel we've been working$Rfar too much for <name>.",
        ),
        (
            "Mephistopheles",
            "Yes, it's beyond any contract or covenant, Alucard.$RIt's about time we got paid our due.",
        ),
        ("Paracelsus", ".................."),
        (
            "Paracelsus",
            "......My lord, it seems my elder sisters are displeased at having no reward for their labor.$RSo allow me to make a proposal.",
        ),
        (
            "Paracelsus",
            "When everything is settled, <name>$Rwill grant us one wish, anything at all...... one each, of course.$RThat way morale won't drop, I think. What do you say?",
        ),
    ]),
    Ask("No time to hesitate now!", "Accept Paracelsus's terms"),
    Say(&[
        (
            "Alucard",
            "Ufu...... ufufufu!$RAs expected of my master, bound to me by covenant!$RSo quick to understand, how helpful♪",
        ),
        ("Mephistopheles", "Any one wish...... huh......"),
        (
            "Mephistopheles",
            "Honestly, that's far too cheap a price for making a devil work under contract.$R......Well, it's better than nothing, so let's call it a deal...... fufufu.",
        ),
        (
            "Tamamo",
            "Oh my, anything at all? Big sister can't decide......",
        ),
        (
            "Kiyohime",
            "A-a-a-a-anything?!$RYou said anything, didn't you?!",
        ),
        (
            "Kiyohime",
            "Th-that means...... a d-d-d-date...... or something......$RFshuuu......",
        ),
        (
            "Le Fay",
            "Hey, Kiyohime, spare us from you going useless before the job even starts.",
        ),
        ("Kiyohime", "I-I-I know that!"),
        (
            "Paracelsus",
            "Thank you, my lord.$RNow we can work to our hearts' content.",
        ),
        ("Alucard", "Now, go.$RWe will take care of this place!"),
    ]),
    Ask("Everyone!", "......I'm counting on you!"),
    Say(&[
        ("Emil", "Sorry, everyone...... thank you!"),
        (
            "R'lyeh",
            "It's a bit odd for me to say this, but......$Ryou'd better not get hurt either!",
        ),
        ("Marsha", "You'd better let us thank you properly!"),
        (
            "Tita",
            "Thank you very much!$RI'm praying for everyone's safety!",
        ),
        (
            "Hastur",
            "I'm in your debt. I'll repay this without fail......",
        ),
        ("Egit", "Th-they're getting away!!"),
        (
            "Mephistopheles",
            "Now then, having made a contract, working is a devil's duty.$RI'll have you stop right here.",
        ),
        (
            "Neighborhood Chairman",
            "Don't let them get away! After them! After theeem!!",
        ),
        (
            "Tamamo",
            "Getting too worked up is bad for your health, grandpa.",
        ),
        (
            "Emil",
            "Hah...... hah...... I never thought it would come to this......!",
        ),
        (
            "Hastur",
            "Using even the residents to get away from here......$RSo he was one step ahead of us.",
        ),
        (
            "R'lyeh",
            "Why are you so calm?!$RWhile those girls hold the residents back, we have to get away fast!",
        ),
        ("Tita", "B-but Brother...... what about Brother?"),
        (
            "Marsha",
            "Right, Titus......!$RWe have to meet up with Titus......---",
        ),
        (
            "Titania Dragon",
            "......Testing, testing...... everyone, can you hear me?",
        ),
        ("Emil", "Titania Dragon?!"),
        (
            "Titania Dragon",
            "Good, looks like you can hear me.$RIt's my first time talking to you in the Emil world by thread of thought,$Rso it took a while to tune it.",
        ),
        (
            "Titania Dragon",
            "Oh, more importantly, listen quickly.$RThe miasma that was in the east is now heading to the southeast of the Emil world!",
        ),
        (
            "Marsha",
            "The southeast of the Emil world...... don't tell me, Tonka Island?!",
        ),
        (
            "Titania Dragon",
            "I'll keep watching the flow of the miasma.$RIf anything happens I'll contact you right away. You all hang in there!",
        ),
        ("Emil", "Right, please do, Titania Dragon!"),
        (
            "Hastur",
            "But this is bad...... if he enters a town wrapped$Rin thick miasma...... it could cause a panic just like here.",
        ),
        (
            "R'lyeh",
            "Right, let's meet up with Titus fast and head to Tonka!",
        ),
        (
            "Marsha",
            "......But it looks like we can't afford to............!",
        ),
        ("Transformed Resident", "WOOOOOOOOH!!!"),
        ("R'lyeh", "Geez! At a time like this!!"),
        (
            "Marsha",
            "What do we do? If we fight monsters here,$Rthe residents those girls are holding back might come this way......!$RAnd there's Tonka to think about too......-----",
        ),
        (
            "Tita",
            "B-but the people of Fareast have done nothing wrong!$RWe can't just leave the people who became monsters!",
        ),
        ("Emil", "Ngh, what do we do......!"),
        ("Transformed Resident", "WOOOOOOOOH!!!"),
        ("Hastur", "Emil, don't look away!!"),
        ("Emil", "W-waaaaaaaaah!!"),
        ("???", "Yahooo!!"),
        ("Transformed Resident", "WOOOOOOOOH.........!"),
        ("Captain Kidd", "Don't worry, I used the back of the blade♪"),
        (
            "Werewolf",
            "It had better be so.$RFareast is an important place to me too.",
        ),
        ("Bastet", "We came to help, <name>."),
    ]),
    Ask("!?", "Kidd! Werewolf! Bastet!"),
    Say(&[
        (
            "Stella",
            "Sorry we're late!$RBut now that we're here, you can relax!",
        ),
        (
            "Lorelei",
            "Oh yeah.$RTo protect my beloved master, I came all the way to Fareast.",
        ),
        (
            "Lucifero",
            "To be cornered by such an unstable being,$Rhow unworthy of you, my hero.",
        ),
    ]),
    Ask("!?", "Stella! Lorelei! Lucifero!"),
    Say(&[
        (
            "Emil",
            "These people too...... are they friends of the people earlier...... the Lore?",
        ),
        ("Werewolf", "Hm? Ah, yes, that's right."),
        (
            "Werewolf",
            "\"Earlier\" means my elder sisters made it in time, then.",
        ),
        ("Titus", "<name>!$RTita, R'lyeh, Marsha, Emil!"),
        ("Tita", "Brother!!"),
        ("R'lyeh", "Titus, you're safe too!"),
        (
            "Titus",
            "Yes, the ones who call themselves the Lore helped me.$RWe safely rescued the person who'd become a monster.",
        ),
        (
            "Marsha",
            "Being able to beat that monster...... they must be really strong......?",
        ),
        ("Captain Kidd", "Hmhm, well, I suppose I am that good♪"),
        (
            "Bastet",
            "We've rescued most of the people who became monsters.",
        ),
        (
            "Werewolf",
            "Yes, the only monster scent left is from the ones around here.",
        ),
        ("Lorelei", "As expected of the doggy. Good nose."),
        (
            "Emil",
            "B-but around here the miasma that turns people into monsters$Ris everywhere......$RUnless it clears, people will turn into monsters again!",
        ),
        (
            "Stella",
            "If that happens, we'll just turn them back into people right away!",
        ),
        (
            "Lucifero",
            "I heard the story from that Titania boy.$RYou need to go to Tonka, don't you?$RLeave this place to us and go on ahead.",
        ),
        (
            "Emil",
            "B-but leaving something so dangerous to you alone......!",
        ),
        (
            "Stella",
            "No, please let us help!$RI don't want to see this world...... everyone suffering$Ras monsters.",
        ),
        (
            "Stella",
            "I believe you can create a \"happy ending\"$Rwhere everyone can smile and be happy.",
        ),
        ("Stella", "For that, we'll...... fight here."),
        (
            "Lucifero",
            "<name>.$RAs long as you don't give up, the story of this world won't end......",
        ),
        (
            "Lucifero",
            "No, it must not end.$RYour turn is only beginning.",
        ),
        (
            "Lucifero",
            "Go, my hero.$RI'll take on the role of the pilot who guides you to the next story.",
        ),
        (
            "Lorelei",
            "It's just as the demon king's little sister says.",
        ),
        (
            "Lorelei",
            "It's still way too early for the curtain call.$RLet's do what we gotta do and get encore after encore, yeah?",
        ),
        ("Bastet", "In Tonka...... there's a cat monument."),
        (
            "Bastet",
            "That's an important advertising tower......$RIt would be bad if the people who became monsters broke it.",
        ),
        ("Bastet", "So......------"),
        ("Bastet", "Hurry and go protect it."),
        ("Captain Kidd", "If you're my crew, go save a world or two!"),
        (
            "Captain Kidd",
            "If there's no time for that,$Rwe'll make the time for you!",
        ),
        ("Captain Kidd", "Go on, go go!"),
        (
            "Werewolf",
            "If you don't move on......$Rthe feelings of those who lent you their strength will be wasted.$RThe same goes for us, of course. So......---------",
        ),
        (
            "Werewolf",
            "We'll hold them off here.$RYou go save the world from its crisis.",
        ),
        ("Emil", "Everyone......!"),
        ("Titus", "Let's go, Emil.$RThey're strong. Trust them."),
        (
            "Marsha",
            "Right, we can't just stand around...... let's go, to Tonka!",
        ),
        (
            "R'lyeh",
            "Right, we can't leave Hastur be......!$RWe have to keep going!",
        ),
        ("Tita", "Everyone...... we're counting on you!"),
        ("Hastur", "Let's go. There's no time."),
    ]),
    Ask("Everyone......", "I'm leaving it to you!"),
    Say(&[
        ("Stella", "Okay♪$RWe're praying for your safety!"),
        ("Captain Kidd", "Oh, and don't forget souvenirs from Tonka♪"),
        ("Lucifero", "Looks like they're gone."),
        ("Lorelei", "Alrighty, shall we get to it?"),
    ]),
];

/// Step #9: on Tonka Island, Dionis found collapsed.
pub const TONKA_ARRIVAL: &[Page] = &[
    (
        "Hastur",
        "So this is Tonka City...... what terrible miasma......!",
    ),
    (
        "R'lyeh",
        "Hastur, can you sense the enemy Hastur's presence?",
    ),
    ("Hastur", "Yes, he's------"),
    (
        "Marsha",
        "H-hey Emil, wait! Over there! Someone's collapsed!",
    ),
    ("Tita", "We can't leave them, let's go help!"),
    ("Tita", "A-are you all right?!"),
    ("Dionis", "U...... uuugh...............!"),
    ("R'lyeh", "H-hey, this guy is-----!!"),
    ("Emil", "The adventurer Hastur was possessing?!"),
    (
        "Hastur",
        "Relax, I don't sense his presence in this one......$RHe must have already released the possession.",
    ),
    (
        "Dionis",
        "Y.........you guys......... sorry......$RI was possessed by a monster...... used however it pleased...... ngh......",
    ),
    ("Tita", "P-please don't strain yourself!"),
    (
        "Hastur",
        "Having his mind forcibly taken over seems to have worn him out badly.$RBut if he rests quietly for a while, he'll get better.",
    ),
    (
        "Emil",
        "U-um......!$RDo you know where the monster that took you over went?",
    ),
    (
        "Dionis",
        "He...... went into the town......$RPossessing a Tonka resident...... you see......",
    ),
    (
        "Marsha",
        "So at least he didn't switch hosts$Rand leave this place.",
    ),
    (
        "R'lyeh",
        "Then let's search the town! This time we'll corner him for sure!",
    ),
    (
        "Dionis",
        "Take me...... with you too......!$RI caused you trouble...... let me make up for it......",
    ),
    (
        "Hastur",
        "Being possessed and controlled by a monster couldn't be helped.$RYou don't need to feel responsible, and you don't need to come with us.",
    ),
    ("Dionis", "B-but......!!"),
    (
        "Hastur",
        "Besides, if you came along as you are now, you'd only hold us back.$RGo back to Acropolis City right now.$RYou'll be safe there.",
    ),
    ("Titus", "I-isn't that a bit harsh?"),
    ("Hastur", "I'm aware I put it badly."),
    (
        "Hastur",
        "But it's a fact that it would be more trouble to have him cling to us as he is now.",
    ),
    (
        "Hastur",
        "If it were a bodily wound, a heal potion could cure it.$RBut mental exhaustion from possession is another matter.",
    ),
    (
        "Hastur",
        "Unlike wounds, willpower recovers with time,$Rbut it can't be restored instantly with medicine. For this, all you can do is wait to recover.",
    ),
    (
        "Hastur",
        "We can't afford to take him along when he's this unsteady.",
    ),
    (
        "Marsha",
        "......That's fair...... as long as Hastur is in this town, danger follows.$REven we can't fight while shielding someone who's hurt.",
    ),
    ("Dionis", ".................."),
    (
        "Dionis",
        "All right, I'll do as that guy says.$RWell, honestly.........$Reven if I went with you, I wouldn't be much use yet......",
    ),
    ("Hastur", "Sorry. Don't take it badly."),
    (
        "Dionis",
        "Nah, don't worry about it.$RYou didn't say anything wrong.",
    ),
    (
        "Dionis",
        "I'll head back to Acropolis City ahead of you.$RI'm counting on you here......?",
    ),
    ("Emil", "Right, leave it to us!"),
    ("Man's Voice", "Waaaaaaah! Somebody heeeelp!"),
    ("R'lyeh", "That scream just now?!"),
    (
        "Emil",
        "It came from the factory area......!$REveryone, let's hurry!",
    ),
];

/// Step #10: the Tonka rescue, the Mitama, and the Pino statue.
pub const TONKA_RESCUE: &[Beat] = &[
    Say(&[
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("Tavern Master", "Wh-what the heck, all of a sudden!"),
        (
            "Anais",
            "People turning into monsters again......! No way......!$RWasn't that...... wasn't that incident over?!",
        ),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("Tavern Master", "Look out!!"),
        ("Anais", "M-Master!"),
        ("Tavern Master", "Ngh...... at least you...... run......!"),
        ("Anais", "I-I can't leave you, Master!"),
        ("Tavern Master", "No...... run--------"),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("Emil", "Haaah!"),
        ("Transformed Emil-race", "WOOOOOOOH......!"),
        ("Marsha", "Are you all right!"),
        ("R'lyeh", "That was a close one!"),
        ("Tavern Master", "You are...... who......?"),
        ("Anais", "Y-you're......!!"),
        ("Tavern Master", "You know them......?"),
        (
            "Anais",
            "There was an incident in Tonka City before$Rwhere people turned into monsters, right?$RThese adventurers are the ones who solved it!",
        ),
        (
            "Tavern Master",
            "What......?! Y-you're the heroes from back then!!",
        ),
        ("R'lyeh", "Heroes......... hehe, well, something like that♪"),
        ("Titus", "Save the gloating for later, R'lyeh."),
        ("Tita", "Right now let's help the people of the town!"),
        (
            "Hastur",
            "I'm concerned about his movements, but we can't overlook the town's crisis.$RI'll lend a hand too.",
        ),
        ("Emil", "Right, everyone, let's go!"),
    ]),
    Ask("Battle start!", "Fight the Transformed Emil-race"),
];

/// Step #10, after the fight.
pub const TONKA_RESCUE_AFTER: &[Beat] = &[
    Say(&[
        ("Transformed Emil-race", "WOOOOOOOH......!"),
        ("Hastur", "Somehow we managed to turn them all back."),
        ("Anais", "Thank you! Thank you so much!"),
        ("Tavern Master", "You saved us...... thank you......"),
        ("Tavern Master", "Ow, ow......"),
        (
            "Emil",
            "For now, let's carry the people lying here$Rto the flying garden dock.$RThey'll be safe-------------",
        ),
        (
            "Man's Voice",
            "Waaaah! A monster! A-a person turned into a monster!!",
        ),
        ("R'lyeh", "Th-that scream just now?!"),
        (
            "Marsha",
            "That direction...... it's the Marionette Research Institute district......!",
        ),
        ("Titus", "One after another, there's no end to it......!"),
        (
            "Marsha",
            "How about splitting up to beat the monsters like last time?",
        ),
        (
            "Hastur",
            "But this situation won't end unless we stop him...... Hastur.",
        ),
        (
            "Emil",
            "Then maybe we should split into a group that chases Hastur$Rand a group that fights the monsters?",
        ),
        ("Tita", "Good idea, Emil!"),
        (
            "Titus",
            "But Hastur is strong...... if we fight him, splitting our strength is dangerous.",
        ),
        ("R'lyeh", "Argh, geez! What are we supposed to dooo!!"),
        ("Woman's Voice", "H-help meee!!"),
        ("Caterina", "Y-you're adventurers......?!"),
        (
            "Caterina",
            "I-I'm being chased by monsters, please help me!",
        ),
        ("R'lyeh", "Whoa, hey!"),
        (
            "Caterina",
            "N-now that I look closely, you're...... the town heroes who were so active in the last incident?!",
        ),
        (
            "Caterina",
            "Thank goodness, I'm saved...... I'm saved......!",
        ),
        ("R'lyeh", "O-okay, I get it, so let go of me a bit!"),
        ("Hastur", "R'lyeh! Monsters are coming! Watch out!!"),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("R'lyeh", "Hey, why are so many of them springing up?!"),
        (
            "Emil",
            "I-it is scary being chased by this many monsters......",
        ),
        (
            "Titus",
            "But what do we do...?$RTaking on this many monsters will take time.",
        ),
        (
            "Tita",
            "I'm worried about the screams from the institute too......$RWe can't take our time!",
        ),
        (
            "Marsha",
            "But here...... there are unconscious people and injured people too!",
        ),
        (
            "Emil",
            "Then let's beat the monsters in front of us and go to the institute district---------",
        ),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("Hastur", "More of them......!"),
        ("R'lyeh", "Hey...... this many...... is no joke!"),
        ("Tita", "Th-this is a big pinch......"),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("Emil", "Wh-what do we do, <name>!"),
    ]),
    Ask(
        "Here.........",
        "I'll clear out the phantoms in front of us!",
    ),
    Say(&[
        ("Emil", "Right...... I knew you'd say that!"),
        (
            "Hastur",
            ".........Right..............$RWhether we chase Hastur or go help the people in other districts,$Rfirst we have to get past the danger in front of us.",
        ),
        ("Tita", "Yes, let's work together and get through this!"),
        ("Emil", "Whoa?!"),
        ("Marsha", "Wh-what was that explosion just now!!"),
        ("Rai", "Outta the way, outta the waaay!!"),
        ("Mei", "I shall roast you wholeee!"),
        ("Transformed Emil-race", "WOOOOOOOH......!"),
        (
            "Kyrie",
            "B-both of you!$RThere are many monsters here!$RIt's dangerous to go off too far apart!",
        ),
    ]),
    Ask("Ah!", "Rai! Mei! Kyrie!"),
    Say(&[
        ("Rai", "Yo, <name>!$RWe came to help ya!"),
        ("Mei", "<name>!$RDid you see how splendidly I did?!"),
        (
            "Kyrie",
            "<name>-sama,$RI deeply apologize, our relief came late......!$RAre you hurt anywhere?",
        ),
    ]),
    Ask("There are others", "Tell them there are injured people"),
    Say(&[
        (
            "Kyrie",
            "This person's injuries, I see......!$RPlease wait a moment, I'll heal you right away!",
        ),
        ("Tavern Master", "O-ooooh?!$RWh-what? My body can move!"),
        ("Kyrie", "You should be fine now.$RIs anyone else injured?"),
        ("Marsha", "A-amazing......!"),
        ("Emil", "Are these people$R<name>'s friends too......?"),
    ]),
    Ask("These people are also", "Tell them they are companions"),
    Say(&[
        (
            "Rai",
            "Yeah! Me and <name> are$Rcomrades who've hunted monsters together!",
        ),
        ("R'lyeh", "F-fighting monsters?! When you're that small?!"),
        (
            "Rai",
            "Don't call me small! I'm not small, and I'm not a shrimp!",
        ),
        (
            "Mei",
            "Getting angry just from being called small,$Rhonestly, Rai is such a child!$RYou should learn from noble, grown-up me!",
        ),
        (
            "Rai",
            "What was that! What part of you is grown up! You little shrimp!",
        ),
        ("Mei", "I am not a shriiimp!!!"),
        ("Marsha", "Ufufu, what a heartwarming sight♪"),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        (
            "Kyrie",
            "Oh, this is no time to relax!$RThe battle is still going on!",
        ),
        ("Titus", "Yes, let's join forces and break through!"),
        ("???", "There's no need for that."),
        ("Transformed Emil-race", "WOOOOOOOH......!"),
        ("Aria", "This much, I can handle alone."),
    ]),
    Ask("You're!", "Aria!"),
    Say(&[
        ("Aria", "Ah......!"),
        (
            "Aria",
            "<name>-san, <name>-san!$RAre you all right! Are you hurt!",
        ),
        ("R'lyeh", "Another little kid......?!"),
        (
            "Kyrie",
            "Hehe, Aria-san, Rai-san and Mei-san$Rmay look small, but they're very strong.",
        ),
        (
            "Marsha",
            "That's true...... to beat that many monsters,$Rthey're very reassuring reinforcements!",
        ),
        ("Rai", "Heh, well, it's only natural with me around!"),
        ("Mei", "Nyufufufu, rely on me even moooore!"),
        ("Tita", "I'll pat your heads, good children♪"),
        ("Rai", "Gaaah! Don't treat me like a kiiid!"),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("R'lyeh", "Ugh, more of them?!"),
        ("Hastur", "There's really no end to it......"),
        (
            "Aria",
            "<name>-san, and the rest of you.$RPlease go on ahead.",
        ),
        (
            "Aria",
            "Rai-san, Mei-san and I will take care of this place.$RKyrie-san, please tend to the fallen people and guide the evacuation.",
        ),
        ("Kyrie", "Understood."),
        (
            "Kyrie",
            "<name>-sama,$Ras Aria-san says, please leave this place to us.",
        ),
        ("Hastur", "That's reckless, against this many......!"),
        (
            "Mei",
            "We Mitama are not to be lumped in with ordinary folk!",
        ),
        (
            "Aria",
            "Our true bodies are these weapons.$RAs long as these weapons are intact, we can keep fighting.",
        ),
        ("Rai", "Well, that's how it is! Go on ahead!"),
    ]),
    Ask("Got it", "Don't do anything reckless!"),
    Say(&[
        ("Emil", "......!$RGot it, we'll go rescue the other people!"),
        ("Titus", "Sorry, we leave this to you."),
        (
            "R'lyeh",
            "Come on, everyone, while the little ones hold them off,$Rlet's go to the institute district!",
        ),
        ("Tita", "Everyone, please be safe......!"),
        ("Kyrie", "Yes...... good luck in battle."),
        ("Mei", "We shall go wild some more!"),
        ("Rai", "Yeah! Bring on as many as you like!"),
        ("Aria", "......Here I go."),
        ("Hastur", "Hm...... what's that......?"),
        ("Emil", "Look! <name>!"),
        ("Elise", "Take thaaat!!"),
        ("Transformed Emil-race", "WOOOOOOOH......!"),
        (
            "Ceres",
            "Hurting the people of this town...... I won't allow it!",
        ),
        ("Transformed Emil-race", "WOOOOOOOH......!"),
        ("Nanai", "Yaaay! We beat them all!"),
        ("Aniello", "Th-thank you, everyone!!"),
        (
            "Elise",
            "Hmph, protecting citizens is a noble's duty, after all♪",
        ),
        ("Nanai", "Ah! It's <name>!"),
    ]),
    Ask("That's!", "Elise! Ceres! Nanai!"),
    Say(&[
        ("Ceres", "<name>-san!$RYou're safe! Thank goodness......!"),
        ("Elise", "I wanted to show <name>-san$Rmy gallant figure♪"),
        ("Emil", "You're <name>'s$Rfriends too!"),
        (
            "Marsha",
            "We heard a scream over here, so we hurried over, but......",
        ),
        ("Marsha", "Could it be you rescued the residents there?"),
        (
            "Ceres",
            "Yes, Elise-san and Nanai-san......----$RI mean, these two worked very hard.",
        ),
        (
            "Elise",
            "Ceres-san also did her best without giving in to embarrassment.$RShouldn't you be prouder of yourself?",
        ),
        ("Ceres", "N-no, I......!"),
        ("Nanai", "That's right! Ceres-chan was cool too♪"),
        (
            "Aniello",
            "That's right! You protected us with your own body!",
        ),
        ("Muttsuru", "Mm......! Mm......!!"),
        ("Ceres", "Everyone...... thank you."),
        ("Ceres", "I can't just leave people being attacked!"),
        (
            "Aniello",
            "Aah! How kind!$RI was a little prejudiced, thinking Dominions were a barbaric race......$Rbut thanks to you, I see them differently now!!",
        ),
        ("Muttsuru", "Mm......! Mm......!!"),
        (
            "Ceres",
            "U-um...... I'm...... not a Dominion,$RI'm Titania-race, though..........-------",
        ),
        (
            "Aniello",
            "Titania-race?! No wonder you're so kind!$RPure and spotless! And yet such a provocative figure!$RSo forbidden, my excitement won't settle! Aah, a goddess!!",
        ),
        (
            "Muttsuru",
            "Mm......! Mm......!!$RCute...... I want to be stepped on......!",
        ),
        ("Ceres", "Huh?! Ah......... u-um...... ummm......?!"),
        ("Ceres", "F-filthy! Impure! I'll purge you!"),
        ("Elise", "C-Ceres-san?!$RCalm down a little!"),
        (
            "R'lyeh",
            "Titus's recklessness, Tita's airheadedness,$RCeres's panicking...... why are there so many$Rodd people among the Titania race?",
        ),
        ("Titus", "That's slander, R'lyeh."),
        (
            "Titus",
            "If you're talking about my conduct regarding Tita,$Rthat's out of family love.",
        ),
        ("Titus", "It's a normal sight in any household!"),
        ("Tita", "That's right, R'lyeh!"),
        ("Tita", "Brother being odd aside, I'm not an airhead!"),
        (
            "Titus",
            "Right, me being odd aside, Tita is not an airhead......---",
        ),
        ("Titus", "Tita?!"),
        (
            "Hastur",
            "Liveliness is good, but how about remembering the situation soon?",
        ),
        ("Ceres", "R-right, I lost my composure......"),
        (
            "Elise",
            "The evacuees are gathering in the direction of the Pino statue.",
        ),
        ("Elise", "We'll escort you.$RCome along with us!"),
        ("Nanai", "Yeah! We'll protect you♪"),
        ("Aniello", "Oh, that's a big help!"),
        ("Muttsuru", "Mm......! Mm......!!"),
        (
            "Ceres",
            "<name>-san,$Ryou're chasing the culprit behind this incident, right?",
        ),
        (
            "Ceres",
            "We'll take care of the monsters and the evacuees.$REveryone, please go on ahead!",
        ),
    ]),
    Ask("Got it!", "Leave it to Ceres, Elise and Nanai!"),
    Say(&[
        ("Elise", "Yes, leave this to us!"),
        ("Nanai", "I'll do my best for <name>!"),
        ("Emil", "Thank you, Ceres, Elise, Nanai!"),
        ("Emil", "Now we can focus on finding Hastur without worry!"),
        (
            "Hastur",
            "That's thanks to <name>'s virtue.$RHonestly, I can't hold my head up to that.",
        ),
        ("Marsha", "But Tonka City is big.$RHow do we search?"),
        (
            "Hastur",
            "About that,$Rfrom the conversation just now, I have some idea.",
        ),
        (
            "Hastur",
            "He's cunning, and he can take over people's bodies.$RIf so, he'll pose as a person and hide where people gather.",
        ),
        ("Hastur", "And that Elise just said it too."),
        (
            "Hastur",
            "The evacuees are being gathered near the Pino statue.$RIn other words------",
        ),
        (
            "R'lyeh",
            "He might be at the Pino statue, mixed in with the evacuees!",
        ),
        ("Hastur", "Exactly."),
        (
            "Marsha",
            "The Pino statue is on the south side of Tonka City! Let's hurry!",
        ),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("Hastur", "Ngh, more of them!"),
        ("Titus", "There are two of them! Let's break through here!"),
        ("Girl", "......Ah!!"),
        (
            "Marsha",
            "<name>!$RLook! There's a little girl over there......!",
        ),
    ]),
    Ask(
        "It's dangerous over there!",
        "Leave the monsters to Emil and the others and go help",
    ),
    Say(&[
        (
            "Emil",
            "Got it! We'll hold these monsters off!$RWe're leaving the girl to you......!",
        ),
        ("Hastur", ".........!!$RWait, <name>!!"),
        (
            "Girl",
            "Waah...... b-big sister......?$RAre you going to save me?",
        ),
    ]),
    Ask("To the girl", "Hold out your hand"),
    Say(&[
        ("Girl", "Wow, thank you!$RYou're super kind!"),
        ("Girl", "But you know......------------"),
        ("Girl", "That's called being \"soft\", you know?"),
        ("Hastur", "Get back! <name>!!"),
        ("Hastur", "Gwaaaaaaaah!"),
    ]),
    Ask("Hastur!", "A-are you all right?!"),
    Say(&[
        ("Hastur", "Ngh...... I'm...... all right......"),
        (
            "Girl",
            "Kukuku, I knew that if I went after <name>,$Ryou'd shield them with your own body.",
        ),
        (
            "Girl",
            "Well, even if you hadn't protected them,$RI could have wiped out <name>,$Rso either way it would've been fine by me.",
        ),
    ]),
    Ask("What?!", "Could you be...... Hastur?!"),
    Say(&[
        ("Hastur-possessed Adventurer", "Kukuku, exactly."),
        (
            "Hastur-possessed Adventurer",
            "Well, it's too late now that you've noticed.",
        ),
        (
            "Hastur-possessed Adventurer",
            "But now I really feel it.$RHow much of a waste it was to let go of your body......",
        ),
        (
            "Hastur-possessed Adventurer",
            "I've come this far taking over all sorts of bodies,$Rbut their latent ability was the lowest of the low; the current body is middling at best.$RAll failures that could barely keep up$Rwith my thoughts and reaction speed.",
        ),
        (
            "Hastur-possessed Adventurer",
            "Your body was different there.",
        ),
        (
            "Hastur-possessed Adventurer",
            "The energy overflowing in it,$Rand a body that can move without lagging behind my will and reactions.$RYou could even call it the supreme body.",
        ),
        (
            "Hastur-possessed Adventurer",
            "Maybe taking over your body again wouldn't be so bad...... kukuku.",
        ),
        ("Emil", "We won't let you do that!"),
        (
            "Hastur-possessed Adventurer",
            "Oh, you beat the monsters and caught up.",
        ),
        (
            "R'lyeh",
            "We heard everything!$RHow dare you attack$R<name>!!",
        ),
        ("Tita", "We'll never hand over$R<name>'s body!"),
        (
            "Titus",
            "We can't let you roam free any longer!$RPrepare yourself!",
        ),
        (
            "Hastur-possessed Adventurer",
            "Oh, how terrible.$RBut without <name>'s body,$RI have no chance of beating you.$RI know, I'll run away...... kukuku.",
        ),
        ("Titus", "You won't get away!$RAfter him, Emil!!"),
        ("Emil", "Right!$R<name>, check on Hastur!"),
        ("R'lyeh", "Let's go quick and catch him!!"),
        ("Hastur", "Hey! Wait, Emil......!"),
        (
            "Hastur",
            "<name>......!$RNever mind me...... go after Emil and the others!",
        ),
        (
            "Hastur",
            "He...... Hastur wouldn't run without a plan.$RIf he were fleeing, he'd go outside the town......",
        ),
        (
            "Hastur",
            "But he went deeper into the town without even releasing the possession......$RHe must be plotting something.",
        ),
        ("Hastur", "If we don't hurry, Emil and the others------"),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        (
            "Hastur",
            "Ngh......! Swarming in at a time like this......!",
        ),
    ]),
    Ask("Ngh......!", "Fight while shielding Hastur!"),
    Say(&[
        (
            "Hastur",
            "I-I'm all right......!$RYou go after Emil and the...... ngh!!",
        ),
        ("Transformed Emil-race", "WOOOOOOOH!!!"),
        ("???", "Then those monsters there-----"),
        ("???", "we'll take care of."),
        ("Transformed Emil-race", "WOOOOOOOH......!"),
        (
            "Forte",
            "Sorry, <name>-chan!$RLooks like we were late to help.",
        ),
        ("Mikoto", "But we want you to leave this place to us."),
    ]),
    Ask("You two......", "Forte! Mikoto!"),
    Say(&[
        (
            "Hastur",
            "These two as well...... are they <name>'s companions?",
        ),
        ("Forte", "Yep! My name's Forte."),
        (
            "Forte",
            "The one holding the bunny is Mikoto-chan.$RWe're friends with <name>-chan♪",
        ),
        ("Mikoto", "Nice to meet you."),
        ("Forte", "......Hey, you! That's a terrible wound!!"),
        ("Mikoto", "Only Kyrie can heal this wound........."),
        (
            "Mikoto",
            "Forte, I'll go get Kyrie.$RIn the meantime, take care of those monsters.",
        ),
        ("Forte", "Whaaat?! I-I have to fight them alone?!"),
        (
            "Mikoto",
            "When I come back, I'll play with you.$RSo hang in there a little.",
        ),
        (
            "Forte",
            "M-Mikoto-chan will?!$RMikoto-chan, who always looks sleepy and never plays with me......",
        ),
        (
            "Forte",
            "Then I'll take them on with gusto!$RLet's play a lot when you get back♪$RWith <name>-chan too, of course♪",
        ),
        ("Mikoto", "......Needs must."),
    ]),
    Ask("I'll also", "Fight the monsters together!"),
    Say(&[
        ("Forte", "Haha, that's super reassuring!$RBut---------"),
        ("Forte", "Let me look cool too, at least a little♪"),
        (
            "Forte",
            "Your friends might be in trouble, right?$RLeave this to me and go on ahead♪",
        ),
        (
            "Mikoto",
            "That's right, <name>$Rshould do what only <name> can do.$RSo...... please go protect your friends.",
        ),
    ]),
    Ask("Got it!", "Accept Forte and Mikoto's words"),
    Say(&[
        ("Forte", "Thanks!$RNow go, <name>-chan!"),
        ("Forte", "Mikoto-chan, go call Kyrie-san!"),
        ("Mikoto", "Got it."),
        ("Hastur", "Forte, Mikoto...... sorry. I'm in your debt."),
        (
            "Hastur",
            "<name>...... I'm counting on you with Emil and the others......!",
        ),
        ("Emil", "We've got you cornered, Hastur!"),
        ("Hastur-possessed Adventurer", "Kukuku.................."),
        ("Baldomero", "Hey, hey, what's going on......?"),
        (
            "Mayor",
            "Wh-why are the town heroes fighting a town adventurer?!",
        ),
        ("Calisto", "And against such a little kid, too......!"),
        (
            "Titus",
            "......This is bad, so this is what he was after......!",
        ),
        ("Tita", "Wh-what do you mean, Brother?"),
        (
            "Titus",
            "We're the only ones who know that girl is possessed by Hastur.$RAnd there's no way to prove it.",
        ),
        (
            "Titus",
            "To residents who know nothing, we look like---------",
        ),
        (
            "Hastur-possessed Adventurer",
            "Everyone! Help! I'm being chased by bad monsters!!$RThose adventurers there are monsters wearing human skin!",
        ),
        (
            "Hastur-possessed Adventurer",
            "These people turn people into monsters$Rand are trying to bring chaos to everyone in Tonka!",
        ),
        (
            "Baldomero",
            "Monsters wearing human skin?$RTurning people into monsters, you say?",
        ),
        ("Emil", "Huh, n-no! W-we're......!"),
        (
            "Titus",
            "This is bad...... at this rate it'll be like Fareast City......!",
        ),
        ("Baldomero", ".........Pfft!$RHahahaha!"),
        (
            "Fritz",
            "Ahahahahaha!$RMonsters disguised as people, you say?$RHaven't you been reading too many picture books, little miss?",
        ),
        (
            "Calisto",
            "Listen, little miss.$RMonsters only attack people.",
        ),
        (
            "Calisto",
            "They don't have the smarts to disguise themselves$Ras people and act like this. Hahaha!",
        ),
        (
            "Marsha",
            "Thank goodness, they've written it off as a child's nonsense!",
        ),
        ("R'lyeh", "Hehe, so Hastur's plan backfired!"),
        (
            "Baldomero",
            "Say, you lot.$RI get that you got riled up by a little kid like that.",
        ),
        (
            "Baldomero",
            "But chasing a little kid around isn't something I can approve of.$RRight now we're in the middle of a huge incident with people turning into monsters.",
        ),
        (
            "Baldomero",
            "We should pull together to get through it...... right?",
        ),
        (
            "Emil",
            "N-no, that's not it!$RThat girl is possessed by a monster------",
        ),
        ("Baldomero", "Possessed by a monster?"),
        (
            "Baldomero",
            "You're saying strange things too......$RMonsters can't use possession, can they?",
        ),
        ("Hastur-possessed Adventurer", "..................Kuku."),
        (
            "Baldomero",
            "Hm...... ngh...... what...... all of a sudden my body is...... hot...... my head......!",
        ),
        ("Baldomero", "U, uwaaaaaaaaaaaaaaah!!"),
        ("Transformed Emil-race", "WOOOOOOOOH!!!"),
        ("Mayor", "Wh-what......?!"),
        (
            "Fritz",
            "Wh-wh-wh-what?!$RThe moment that adventurer came near...... a person turned into a monster?!",
        ),
        ("Titus", "Of all the timing......!"),
        ("Isaac", "Nngh.........!"),
        ("Isaac", "Uwaaaaaaaaaaaaaah!"),
        ("Transformed Emil-race", "WOOOOOOOOH!!!"),
        ("Fena", "A-another person turned into a monster?!"),
        (
            "Hastur-possessed Adventurer",
            "Everyone! You saw that just now!",
        ),
        (
            "Hastur-possessed Adventurer",
            "Because these people came, the townspeople turned into monsters!",
        ),
        ("Fritz", "Th-that's true......!"),
        (
            "Calisto",
            "So what that little miss said wasn't a lie......!",
        ),
        (
            "Mayor",
            "N-never mind that, everyone!$RIt's dangerous here! Please evacuate!",
        ),
        ("Transformed Emil-race", "WOOOOOOOOH!!!"),
        ("Emil", "Waaaaaaaaaaaaaah!!"),
    ]),
    Ask("This is bad!", "Save Emil and the others!"),
    Say(&[
        ("???", "<name>!$RStep back a sec!!"),
        ("Transformed Emil-race", "WOOOOOOOOH......!"),
        ("Lilie", "Phew, that was a close one."),
    ]),
    Ask("Could it be......", "Lilie!"),
    Say(&[
        ("Lilie", "I'm leavin' the rest to you! Hisui! Ruri-chan!"),
        ("Hisui", "Even without being told------"),
        ("Ruri", "I know!"),
        ("Transformed Emil-race", "WOOOOOOOOH......!"),
    ]),
    Ask("You came", "Hisui! Ruri!"),
    Say(&[
        ("Hisui", "Good grief, I'm not fond of rough work......"),
        (
            "Ruri",
            "If anyone tries to hurt the people of Tonka, I'll punish them!",
        ),
        ("Marsha", "Are you also......$R<name>'s acquaintances?"),
        ("R'lyeh", "Thanks! You saved us!"),
        (
            "Lilie",
            "It's fine, it's fine. We all help each other when times are hard.",
        ),
        (
            "Hisui",
            "However, things have become a bit troublesome......",
        ),
        ("Amedeo", "W-were we saved?!"),
        ("Fritz", "L-looks like it......"),
        (
            "Fritz",
            "B-but as long as those guys are here, won't we get turned$Rinto monsters too......?",
        ),
        (
            "Tita",
            "Th-that's not true! We would never turn people into monsters......!",
        ),
        (
            "Fritz",
            "Eek......! D-don't come near me!!$RY-y-y-you're going to turn me into a monster too, aren't you!!",
        ),
        ("Tita", "Kyaaah!"),
        ("Titus", "Wha.........!"),
        (
            "Titus",
            "You! Don't lay a hand on Tita!!$ROr else.........---------!",
        ),
        ("Fritz", "Eeek, he's going to turn me into a monster!!"),
        ("Ruri", "You people, calm down a little."),
        ("Martina", "N-nooo!!$RI don't want to become a monster!"),
        (
            "Amedeo",
            "That's it...... let's capture these guys and throw them in jail!$RThen we won't have to become monsters!",
        ),
        (
            "Fena",
            "Hey! Gather the adventurers in town!!$RLet's seize these guys!",
        ),
        ("R'lyeh", "Saying whatever they please......!"),
        ("R'lyeh", "Hey, Mayor!$RSay something to them!!"),
        (
            "Mayor",
            "My......... my role is............----------$RMy role is to protect the people of Tonka......",
        ),
        (
            "Mayor",
            "Everyone, please...... lend me your strength.$RWe will seize these people as traitors to Tonka.",
        ),
        ("Marsha", "What?!"),
        (
            "R'lyeh",
            "Hey! What's with the sudden about-face?!$RYou were calling us heroes, heroes so much!",
        ),
        (
            "Hisui",
            "Dominion miss, please step back.$RIt seems our words aren't reaching them.",
        ),
        ("Hastur", "<name>!"),
        ("Emil", "Hastur! You're safe!"),
        ("Hastur", "Yes, Kyrie healed my wound."),
        (
            "Hastur",
            "Looks like you're all safe too.$RThough the situation doesn't look good.........",
        ),
        ("Hastur", "More importantly, listen."),
        (
            "Hastur",
            "Hastur's presence has vanished from this town.$RI think he's probably left it.",
        ),
        ("Emil", "What?!"),
        ("Tita", "Th-that girl is gone!!"),
        (
            "Titus",
            "He must have hidden himself amid this confusion.$RSo stirring up the residents was to buy time to escape......!",
        ),
        ("R'lyeh", "That's terrible, we have to go after him fast!"),
        (
            "Marsha",
            "But first we have to do something about the commotion in this town......!",
        ),
        ("Lilie", "Seems you're in a hurry, <name>?"),
        ("Hisui", "Then leave the townspeople to us and go on ahead."),
        (
            "Ruri",
            "You're going to catch the one who did this to the people of Tonka, right?$RThen hurry after him!",
        ),
    ]),
    Ask("Got it!", "Go after Hastur!"),
    Say(&[
        ("Hastur", "Right, every second counts now."),
        ("Emil", "......S-sorry...... it's our fault......!"),
        (
            "Lilie",
            "It's fine, it's fine, don't fret.$RIt ain't your fault.",
        ),
        ("Lilie", "Leave this to your elders♪"),
        (
            "Hisui",
            "Indeed. Besides, we owe <name>$Ra debt we can never fully repay.$RIf we think of it as repaying that, it's a small price.",
        ),
        ("Hisui", "Now, please go."),
        (
            "Ruri",
            "Truthfully I'd like to go too, but......$RI'll leave it to <name>.",
        ),
        ("Ruri", "We'll calm things down here, so go, quickly!"),
        ("Titus", "......Thank you!"),
        ("Fena", "Hey! They got away!!"),
        ("Amedeo", "After them! Go after them!"),
        (
            "Hisui",
            "First it seems they need to cool their heads a little.",
        ),
        ("Ruri", "No rough stuff, all right?"),
        (
            "Lilie",
            "I'll, uh, do my best on that one...... is how it's gonna go, I reckon.",
        ),
    ]),
];

/// Step #11: Hastur in Uptown, everyone is afraid, up to the first menu.
pub const HASTUR_FEAR: &[Page] = &[
    (
        "Hastur",
        "......We somehow managed to get away from the residents.",
    ),
    (
        "Hastur",
        "That's thanks to the relief from those Mitama, too.",
    ),
    ("Emil", "......Yeah............"),
    ("Hastur", "......What's wrong, Emil?"),
    ("Emil", ".............................."),
    (
        "Emil",
        "I'm..................... scared.........$ROf having people......... look at me with...... such hostile eyes......",
    ),
    (
        "Tita",
        "I...... was very...... scared too......$RReceiving such strong hostility from fellow \"people\"......",
    ),
    ("Marsha", "Emil...... Tita........."),
    (
        "Marsha",
        "......It's true, for me too...... being told \"seize them\"$Rby people who live in the same world...... was really frightening......",
    ),
    (
        "Titus",
        "......It's no wonder...............$RTheir eyes were the same as the eyes we turn on monsters......",
    ),
    (
        "Titus",
        "No one could stay calm being looked at like that$Rby fellow \"people\"......",
    ),
    (
        "R'lyeh",
        "Right...... since they flattered me as a hero, a hero,$Rmaybe the shock is even bigger......",
    ),
    (
        "R'lyeh",
        "From hero to the world's outcast, huh...... haha...... that's not funny......",
    ),
    ("Emil", "I know we have to stop Hastur......"),
    (
        "Emil",
        "But when I think people might turn hostile on us again......$Rlike in Tonka and Fareast......$Rmy legs freeze......",
    ),
    ("Emil", "<name>, what about you......?"),
];

/// Step #11, "Sympathize".
pub const SYMPATHIZE: &[Beat] = &[
    Say(&[
        (" ", "You agreed with Emil...... you're scared too."),
        ("Titus", "Even <name>$Rcan't help it with this."),
        (
            "Emil",
            "Yeah...... something like that is nothing but terrifying......",
        ),
    ]),
    Ask("That's right......", "......But.........------"),
    Ask("But......", "We're the only ones who can stop Hastur"),
];

/// Step #11, "Encourage".
pub const ENCOURAGE: &[Beat] = &[
    Say(&[
        (
            " ",
            "To wake up the faint-hearted Emil,$Ryou gave Emil an encouraging smack.",
        ),
        ("Titus", "<name>!"),
        ("Marsha", "Emil, are you all right?!"),
        ("Tita", "Wh-what are you doing,$R<name>?!"),
        ("Emil", "Ow ow ow......---------"),
        ("Emil", "Hitting me out of nowhere is mean......!"),
    ]),
    Ask(
        "What I'm doing is",
        "We're the only ones who can stop Hastur",
    ),
    Ask(
        "If we don't stop Hastur here",
        "the world might be destroyed",
    ),
    Ask(
        "If that happens",
        "is it all right to lose the world we return to?",
    ),
];

/// Step #11: Emil fears there is no place left, up to the second menu.
pub const NO_PLACE: &[Page] = &[
    (
        "Emil",
        "I know...... I know what you're saying, but......-----",
    ),
    ("Emil", "But......... but........................!!!!"),
    (
        "Emil",
        "Almost everyone in this world sees us as enemies now!",
    ),
    (
        "Emil",
        "Even if we save the world, will there be a place for us in it?!",
    ),
    ("Marsha", ".................."),
    ("R'lyeh", ".................."),
    ("Tita", ".................."),
    ("Titus", ".................."),
];

/// Step #11, "If the world exists, we can make a place".
pub const MAKE_A_PLACE: &[Page] = &[
    (
        "Emil",
        "We can make a place...... if the world exists.........",
    ),
    ("Emil", "Ah.........----"),
    (
        "Titus",
        "<name> is right......$RWe may be the world's wanted criminals now.$RWe don't even know if we'll have a place after saving the world.",
    ),
    (
        "Titus",
        "But a place can only be made once the world exists.$RHow to make a place, we can think about as much as we like$Rafter saving the world......",
    ),
];

/// Step #11, "We can think about that later".
pub const THINK_LATER: &[Page] = &[
    ("Emil", "Later?! That's so careless--------"),
    ("Hastur", "Hahahahahaha!"),
    ("Marsha", "Hastur?!"),
    (
        "Hastur",
        "Kukuku...... sorry, it was such a bold statement,$Rbut so spot on that I couldn't help laughing......",
    ),
    ("Titus", "......I see, so that's it!"),
    ("Tita", "Wh-what do you mean......? What's so funny?"),
    ("R'lyeh", "Wh-what is it!"),
    ("R'lyeh", "Explain so we can understand!"),
    ("Titus", "What <name> wants to say is this."),
    (
        "Titus",
        "We may be the world's wanted criminals now.$RWe don't even know if we'll have a place after the world is saved.",
    ),
    (
        "Titus",
        "But a place can only be made once the world exists.",
    ),
    (
        "Titus",
        "How to make a place, we can think about as much as we like$Rafter saving the world...... that's it.",
    ),
    (
        "Marsha",
        "I-I see...... isn't that a bit too short on words?",
    ),
    ("R'lyeh", "But I don't hate this adventurer-style vibe."),
    (
        "R'lyeh",
        "If anything, it's easier to understand that way, and I like it♪",
    ),
];

/// Step #11, after the second menu: the Titania Dragon points to Morg.
pub const TO_MORG: &[Beat] = &[
    Say(&[
        (
            "Titus",
            "If we do nothing for fear of being shunned by the world,$Rnothing will change, and nothing will be achieved.",
        ),
        (
            "Titus",
            "That's exactly why we had the Titania Dragon$Rtrain us...... yet......$RI had completely forgotten.",
        ),
        (
            "Titus",
            "Thank you, <name>.$RFor reminding me of something important.",
        ),
        (
            "Tita",
            "That's right!$RWe were fighting to protect everyone we love.$REven if everyone we love comes to hate us.........---",
        ),
        ("Tita", "what we do doesn't change."),
        (
            "Marsha",
            "Right, we have to protect this world...... the world everyone,$Rnot just us, should return to.",
        ),
        ("Marsha", "So we can make a new start again, too."),
        (
            "R'lyeh",
            "Protecting the world everyone should return to, even if the world shuns us......------$RIt's kind of like a fairy-tale hero......",
        ),
        ("R'lyeh", "No, like a brave hero of legend!"),
        (
            "Emil",
            "Everyone from the Lore and the Mitama took great risks$Rto let us escape.",
        ),
        (
            "Emil",
            "We mustn't waste the feelings and the hope they entrusted to us......",
        ),
        (
            "Emil",
            "Why was I being so faint-hearted............------$RSorry, <name>!",
        ),
    ]),
    Ask(
        "That's right",
        "Let's protect the place we all return to...... the world",
    ),
    Say(&[
        ("R'lyeh", "Yes, let's hurry up and corner Hastur!"),
        ("Tita", "By the way, where could Hastur be?"),
        ("Emil", "......Ah.........------------"),
        (
            "Titania Dragon",
            "Hehe, isn't it about time you called on me?",
        ),
        ("Emil", "That voice...... Titania Dragon?!"),
        ("R'lyeh", "Nice timing, Titania Dragon!"),
        (
            "Titania Dragon",
            "Ahaha...... actually I wanted to call out right away by thread of thought$Rand get in touch,$Rbut you seemed to be arguing, so it was hard to speak up.",
        ),
        ("Marsha", "Ugh...... so you heard.........."),
        (
            "Titania Dragon",
            "Yeah...... but I'm glad you've recovered.",
        ),
        (
            "Titania Dragon",
            "<name>, thank you.$RFor encouraging Emil and the others.",
        ),
        (
            "Titania Dragon",
            "Right now you're the only ones who can stop Hastur.$RNo matter how hard things get, it would be bad if your hearts broke here.$RWell, I didn't expect you to be cornered this badly, though......",
        ),
        (
            "Hastur",
            "Hastur was one step ahead there.$REven I didn't think he'd stir up the residents.",
        ),
        (
            "Hastur",
            "Emil and the others have grown physically strong, supported by their adventures so far.",
        ),
        (
            "Hastur",
            "But at heart they're all still children.$RA situation where people close to you hate you......$Rexpecting a child's heart to endure that isn't realistic.",
        ),
        (
            "R'lyeh",
            "H-hey!$RYou've got some nerve treating this nice bod like a child!",
        ),
        ("Hastur", "To me, you're a child in body, heart and head."),
        ("R'lyeh", "Wh-what did you saaay?!"),
        (
            "R'lyeh",
            "Could you say the same looking at Marsha's chest here?!",
        ),
        ("Marsha", "What are you saying, R'lyeh?!"),
        ("Hastur", "Marsha is.........-----"),
        (
            "Hastur",
            "Well, never mind that.$RMore importantly, Titania Dragon, you have something to tell us, don't you?",
        ),
        ("R'lyeh", "Ah!! You dodged it? You dodged it, didn't you?!"),
        (
            "Titania Dragon",
            "Ahahaha!$REveryone's completely back to normal♪",
        ),
        (
            "Titania Dragon",
            "I contacted you, as I'm sure you can guess,$Rabout Hastur's movements.",
        ),
        (
            "Titania Dragon",
            "Hastur is moving from the southeast of the Emil world.$RRight now he's heading toward the southwest of the Emil world.",
        ),
        (
            "Marsha",
            "The southwest of the Emil world......... Battleship Island?",
        ),
        (
            "Titus",
            "No, if he's hiding by possession, a town gives him more room.$RIn that case, what comes to mind is.........------",
        ),
        (
            "R'lyeh",
            "The town at the western end of the Emil world...... Morg City!",
        ),
        ("Emil", "All right, let's set off for Morg City!"),
        (
            "Titania Dragon",
            "Yes, I'm counting on you all.$RI'll contact you again if anything happens.",
        ),
        ("Tita", "Thank you, Titania Dragon♪"),
        (
            "Emil",
            "There are flights to Morg from Battleship Island,$Rso let's go near there on my flying garden.",
        ),
        (
            "Emil",
            "I'll wait on the Western Acronia Plains,$Rso everyone set off as soon as you're ready!",
        ),
        ("Emil", "We can't let Hastur do as he pleases any longer!"),
        (
            "Emil",
            "I'll never let the people of this world get dragged in again!!",
        ),
        ("Emil", "Never...... again......!"),
        ("Titus", "Emil......"),
        ("Titus", "Right, exactly."),
        ("R'lyeh", "Yes, bring it on!"),
        ("Marsha", "Let's get to Morg fast!"),
        ("Tita", "We'll save this gentle world from Hastur's hands!"),
        ("Hastur", "..............."),
        ("Hastur", "Emil......... are you all right?"),
        ("Emil", "Hm? Wh-what?"),
        (
            "Emil",
            "Oh, is this about earlier?$RSure, I got a little emotional, but......",
        ),
        ("Emil", "I'm my usual self now♪"),
        ("Emil", "Sorry for worrying you too, Hastur."),
        ("Hastur", ".............................................."),
        ("Hastur", "I see, then that's fine."),
        ("Hastur", "Sorry, seems I was worrying too much."),
        ("Hastur", "Let's all stop him together."),
        (
            "Emil",
            "Right!$RThen I'll go get ready to leave on the Western Acronia Plains.",
        ),
        (
            "Emil",
            "<name>, Hastur,$Rfinish getting ready as fast as you can!",
        ),
        ("Hastur", "<name>."),
        (
            "Hastur",
            "It may be best to keep a careful eye on Emil and the others.$R......I hope I'm overthinking it......",
        ),
    ]),
    Ask("What's wrong?", "Something worrying you?"),
    Say(&[
        ("Hastur", "Ah, no, sorry."),
        ("Hastur", "I don't have proof yet."),
        (
            "Hastur",
            "I don't want to make you uneasy with strange guesses.$RSorry, let me think about it a little longer.",
        ),
        ("Hastur", "Well, let's get ready too."),
        ("Hastur", "So we're prepared for anything...... you see."),
    ]),
];

/// Step #12: Emil on the Western Acronia Plains, up to the menu.
pub const PLAINS_SETOFF: &[Page] = &[
    ("Emil", "Ah, you're here, <name>!$RHastur too!"),
    ("Hastur", "Sorry, looks like I kept you waiting."),
    (
        "Marsha",
        "Now that everyone's here, we can set off for Morg!",
    ),
    (
        "Titus",
        "So far Hastur has hidden by possessing people$Rand launched sneak attacks when we let our guard down.$RHe'll surely come up with some scheme next time too.",
    ),
    (
        "Hastur",
        "He intends to buy time until Cthulhu revives.$RThat he hasn't gone all out in the fights so far$Ris probably because he has to save his strength for some reason.",
    ),
    (
        "Hastur",
        "Then now, while he's holding back his power, is our chance.",
    ),
    ("R'lyeh", "Right, let's settle this in one go!"),
    ("Tita", "I'm worried about the people of Morg......"),
    (
        "Hastur",
        "......If Hastur gets there first,$Rwe'll probably fight people who've become monsters again......$RHastur may even use the situation again$Rand turn the residents against us.",
    ),
    ("Hastur", "Are you truly prepared?"),
    ("Emil", "......Yeah, I'm all right."),
    ("Marsha", "Yes, I know now isn't the time to get cold feet."),
    ("R'lyeh", "I'll go past hero and become a legendary brave!"),
    ("Tita", "Me too...... even if it's hard now, I can bear it!"),
    (
        "Titus",
        "No problem for me either. Even if it comes to that,$Rafter we save the world, I'll just go around persuading people.",
    ),
    (
        "Hastur",
        "......Understood.$RThen let's set off. There's no time.",
    ),
];

/// Step #12, after the menu.
pub const PLAINS_GO: &[Page] = &[("Emil", "Right, let's go, everyone!")];

/// Step #13: Belial and Lily are back, the landing, the Emil Dragon, and the new whale.
pub const FLYING_GARDEN: &[Beat] = &[
    Say(&[
        (
            "Marsha",
            "Phew, looks like we managed to get away$Rbefore the Morg adventurers caught up.",
        ),
        ("Titus", "For now, things seem to have settled."),
        (
            "Lily",
            "But we can't let our guard down.$RSeveral flying gardens are approaching from behind.",
        ),
        (
            "Lily",
            "Still, Emil's flying garden is faster.$RIf nothing happens, it doesn't look like they'll catch us.",
        ),
        (
            "Hastur",
            "But the fact that we're being chased doesn't change.$RIt never hurts to stay alert.",
        ),
        (
            "Belial",
            "Hey, <name>.$RCould you tell me in detail$Rwhat situation this party is in right now?",
        ),
        (
            "Belial",
            "All I heard from the Titania Dragon is$Rthat the one spreading miasma in the Emil world is Hastur,$Rand that Hastur's other half joined the party.",
        ),
    ]),
    Ask("To Belial and Lily", "Tell them what has happened so far"),
    Say(&[
        (
            " ",
            "Hastur's power has been poured into Cthulhu; unless Hastur is defeated,$RCthulhu will revive. So you were hurrying after Hastur.$RFollowing Hastur's presence you reached Fareast and Tonka,$Rbut you were framed as the culprits who spread the miasma$Rand ended up hunted by the whole world...... you summed it up.",
        ),
        (
            "Belial",
            "The whale...... ah, no, Cthulhu, right.$RI can't believe things are this bad, right on the verge of it reviving......",
        ),
        (
            "Lily",
            "And in that state you've become the world's fugitives and can't ask for help......$RA harsh situation.",
        ),
        (
            "Titus",
            "But even so, just having Belial and Lily back$Ris reassuring.",
        ),
        ("Tita", "That's right! Now the whole party is together!"),
    ]),
    Ask("Belial and Lily", "Ask what they were doing"),
    Say(&[
        ("Belial", "Hm? About us?"),
        (
            "R'lyeh",
            "Yes, tell us!$RWhere were you and what were you doing without contacting us!",
        ),
        (
            "R'lyeh",
            "And that arm too!$RDon't tell me you've become a DEM?!",
        ),
        (
            "Belial",
            "O-o-of course not!$RIf I'd become a DEM, I couldn't face my big brother and the others!",
        ),
        ("Belial", "Um, let's see...... where do I start......"),
        (
            "Lily",
            "Belial and I were knocked into the great hole in the fight with Hastur.$RWhere we fell was an unknown dimension.",
        ),
        (
            "Lily",
            "We fell from a great height, but because I shielded Belial,$RBelial got away with just an injury to his right arm.$RIn exchange, most of my drive units were damaged.",
        ),
        ("Lily", "Belial lost consciousness from the shock then."),
        (
            "Lily",
            "I managed to send out a distress signal,$Rbut then my system stopped too.",
        ),
        (
            "Marsha",
            "I see, Lily and Belial were both unconscious,$Rso you couldn't answer the Titania Dragon.",
        ),
        (
            "R'lyeh",
            "B-but how were you saved in a dimension like that?",
        ),
        (
            "Lily",
            "Lux received my distress signal and came to rescue us.",
        ),
        ("R'lyeh", "Lux?!"),
        (
            "Lily",
            "Lux runs on the same system as me.$RHe can detect both my distress signal and my system stop.",
        ),
        (
            "Lily",
            "Lux used Mother's device for crossing dimensions$Rand rescued Belial and me.",
        ),
        (
            "Lily",
            "It took time: for me to restore my system and repair my body,$Rand for Belial to regain consciousness.",
        ),
        (
            "Belial",
            "It's only recently that Lily and I$Rcould even talk like this.",
        ),
        (
            "Belial",
            "Because of that, we were late answering$Rthe Titania Dragon's call.",
        ),
        ("Marsha", "So that's why we couldn't reach you......"),
        ("Marsha", "And that arm......?"),
        ("Belial", "Ah, right."),
        (
            "Lily",
            "The injury to Belial's right arm hasn't fully healed yet.$RMother told him not to fight until it's healed,$Rbut Belial kept saying \"I'm going to join Emil and the others!\"$Rand wouldn't listen.",
        ),
        (
            "Lily",
            "The right-arm part is what Mother attached, saying$Rif he absolutely had to go, he should go with a support part.",
        ),
        (
            "Belial",
            "When she said \"wear it, or I'll remodel you into a DEM!\"$RI broke into a cold sweat......",
        ),
        (
            "Belial",
            "Anyway, that's why I'm wearing this part, since I had no choice.",
        ),
        (
            "Belial",
            "But when I use it, it works great.$RMy arm strength is up, and there's no pain while I wear it.",
        ),
        ("Belial", "Right now I feel like I could even beat Hastur!"),
        (
            "Lily",
            "I also powered up with a new body.$RFrom our adventures so far and the data of my \"heart\",$RI've become able to possess too.",
        ),
        ("R'lyeh", "Anyway, I'm relieved you both look well."),
        ("Titus", "But where on earth did Hastur run to......?"),
        ("R'lyeh", "Ah.........!"),
        ("Titania Dragon", "Acropolis City."),
        ("Marsha", "Waaaaah?!"),
        (
            "R'lyeh",
            "Don't start talking all of a sudden, Titania Dragon!!",
        ),
        (
            "Titania Dragon",
            "Ahaha♪ Sorry, sorry.$RThings aren't good, but I'm just happy$Rthe whole party is together.",
        ),
        ("Tita", "Oh, Titania Dragon, really♪"),
        (
            "Titania Dragon",
            "But be careful.$RThe distortion of the dimensions is growing.",
        ),
        (
            "Titania Dragon",
            "Hastur might be trying to do something.$REveryone, be care----------------!",
        ),
        ("Tita", "......Titania Dragon?"),
        ("R'lyeh", "Heyyy, little squirt?"),
        ("Titus", "His voice suddenly cut off......"),
        (
            "Hastur",
            "Hastur may have started preparing$Rfor Cthulhu's revival.",
        ),
        ("Hastur", "Let's hurry to Acropolis City!"),
        ("Marsha", "Right......$REmil! Head for Acropolis City!"),
        ("Emil", "...............Sorry, looks like I can't."),
        ("Belial", "Wh-what's wrong?"),
        ("Emil", "U-um......... well............----"),
        ("Marsha", "What is it? Say it clearly!!"),
        ("Emil", "Y-you won't get mad......?"),
        ("Marsha", "I won't get mad."),
        ("Emil", "Really?"),
        (
            "Marsha",
            "Oh, come on! This is so frustrating! What on earth is wrong?",
        ),
        ("Emil", "................................Um......----"),
        ("Emil", "------We're...... out of Morg coal......"),
        ("Tita", "Huh..................------"),
        ("Titus", "Wha...............------"),
        ("R'lyeh", "Hey............--------"),
        ("Hastur", ".........? (Morg coal?)"),
        ("Marsha", "Wh------------------"),
        ("Marsha", "WHAAAAAAAAAAAAAAAT?!"),
        (
            "Marsha",
            "Why now?! Why does it run out now, at this crucial moment?!$RWhy didn't you refill it?!$RI told you over and over to get a \"Boost Flying Sail\", didn't I?!",
        ),
        ("Emil", "Y-you said you wouldn't get maaad!"),
        (
            "Emil",
            "We used a lot going to Sky Tower Island,$Rand back and forth to Tonka and Morg!",
        ),
        (
            "Emil",
            "And something as expensive as a \"Boost Flying Sail\",$Ronly you could afford, Marsha!!",
        ),
        ("Belial", "W-whoaaaaa!!"),
        ("Marsha", "Wh-what was that tremor?!"),
        (
            "Lily",
            "We're being attacked by the flying gardens behind us!",
        ),
        (
            "Lily",
            "The distance has closed quite a bit.........$RAt this speed they'll catch up.",
        ),
        ("Hastur", "Can't you go any faster!"),
        ("Emil", "N-no way!!"),
        (
            "Emil",
            "We're out of Morg coal, I can't go any faster......!",
        ),
        (
            "Hastur",
            "Morg coal...... I see, that's the flying garden's fuel......",
        ),
        (
            "Marsha",
            "Emil, let's make an emergency landing, quick!$RAt this rate the adventurers behind us will catch us!",
        ),
        (
            "Titus",
            "Right......... in that case it looks faster to land for now$Rand head to Acropolis City.",
        ),
        ("Emil", "R-right, I'll land for now......!"),
        (
            "Cornelio",
            "Hey! Where did the people from that flying garden go?!",
        ),
        ("Ulrika", "I don't know, let's split up and search!"),
        (
            "Tita",
            "Hah...... hah...... it seems we managed to shake them off......!",
        ),
        (
            "Emil",
            "Tita...... hang in there just a little longer!$RAcropolis City is almost here!",
        ),
        ("Mixed Knights - West Army", "......There they are!"),
        ("Mixed Knights - West Army", "It's <name> and their party!!"),
        (
            "Marsha",
            "The Mixed Knights......?!$REven the residents of Fareast and Tonka......!",
        ),
        (
            "Mixed Knights - East Army",
            "Regarding the monster transformation incidents occurring everywhere,$Ryou will come with us as key witnesses.",
        ),
        (
            "Mixed Knights - East Army",
            "You have no right to refuse.$RAll of you, drop your weapons and come here.",
        ),
        ("R'lyeh", "Key witnesses? Come with you?"),
        (
            "R'lyeh",
            "You're not thinking of throwing us straight into prison$Rif we go along, are you?",
        ),
        (
            "Mixed Knights - South Army",
            "That depends on your attitude.$RNow, come along quietly.",
        ),
        (
            "Tita",
            "Please listen to us!$RPeople are turning into monsters because$Ra bad monster called Hastur is spreading miasma, and------",
        ),
        ("Egit", "What excuses are you making!"),
        (
            "Egit",
            "I saw you turn a person into a monster in Fareast$Rwith my own eyes!!",
        ),
        (
            "Neighborhood Chairman",
            "That's right! And that Emil-race brat too!$RHe turned the precious people of Fareast into monsters$Rright in front of me!!",
        ),
        ("Emil", "That's not true!$RWe---------"),
        (
            "Calisto",
            "That's right, that's right!$RThe Tonka residents were turned into monsters$Rby that Emil-race kid too!!",
        ),
        (
            "Isaac",
            "I saw it too...... the guy who tried to protect a woman adventurer from you$Rgot turned into a monster!",
        ),
        ("Emil", "B-but that was------"),
        ("Cornelio", "There they are, over here!!!"),
        (
            "Ulrika",
            "So it's you! The scoundrels who turned the Morg residents......$Rthe adventurers into monsters!!",
        ),
        (
            "Kike",
            "My wife turned into a monster right before my eyes!$RI'll never forgive you......!",
        ),
        ("Hastur", "This is bad...... we're completely surrounded."),
        (
            "Mixed Knights - North Army",
            "With this much testimony gathered,$Rthere's no doubt you're the ringleaders.",
        ),
        (
            "Mixed Knights - East Army",
            "In that case, we won't hold back either.",
        ),
        (
            "Mixed Knights - South Army",
            "We'll show you the power of the Mixed Knights!",
        ),
        (
            "Mixed Knights - West Army",
            "Everyone! Seize these people!!$RAnd we'll protect the peace of the Acronia continent ourselves!",
        ),
        ("???", "Everyone! Please stop!!"),
        ("Teacher Amis", "You people...... what are you doing!!"),
        ("Mixed Knights - North Army", "T-Teacher Amis......!"),
        (
            "Mixed Knights - West Army",
            "Please don't stop us. For the peace of the Acronia continent,$Rwe must capture the culprits of this great incident.",
        ),
        (
            "Loki",
            "That's wrong!$R<name>-sama would never do anything bad!",
        ),
        (
            "Dark Feather",
            "Yes, it's strange.$RIn the first place, what would <name> and the others$Rgain by turning people into monsters?",
        ),
        (
            "Mixed Knights - East Army",
            "Enough! Children, keep quiet!!",
        ),
        (
            "Minnie Dou",
            "As if I could keep quiet while$R<name> is being badmouthed!!",
        ),
        (
            "Shabotan",
            "<name>-san is kind.$RThey don't do bad things, so please don't say bad things about them......",
        ),
        (
            "Automedic",
            "You said <name> and the others$Rare turning people into monsters,$Rbut did you investigate how exactly they're doing it?",
        ),
        ("Fena", "Th-that's.........------"),
        (
            "Calisto",
            "M-magic! Only magic could do something like this!",
        ),
        (
            "White Familiar",
            "Th...... then......---$RIs there anyone who saw the moment that magic was used......?",
        ),
        ("Egit", ".................."),
        ("Leos", "D-did you see it......?"),
        (
            "Egit",
            "N-no, I didn't see the moment magic was used, but.........",
        ),
        ("Pepen", "Pepen doesn't understand difficult things."),
        ("Pepen", "But I think this is a \"false accusation\"!"),
        ("Salamander", "Penpen knows difficult words."),
        (
            "Salamander",
            "But I think so too!$RIt must be a scheme by the real culprit!!",
        ),
        (
            "Bau",
            "That's right!$RSomeone is trying to pin the crime$Ron <name>-san and the others!",
        ),
        (
            "Mixed Knights - East Army",
            "Enough! Quiet! Shut up!!$RThis isn't a problem children can do anything about!",
        ),
        (
            "Seahorse",
            "If you speak as fine adults,$Ryou should prove the evidence, motive and purpose.",
        ),
        (
            "Barulu",
            "Don't think kids'll shut up just because you yell at 'em.$RHow about you reconsider how adults oughta act?",
        ),
        (
            "Death",
            "Do not take us lightly as mere children.$RWe will fight for those we believe in.",
        ),
        (
            "Mixed Knights - West Army",
            "No need to humor children's nonsense!$RTake these people away!!",
        ),
        ("Mixed Knights - North Army", "Indeed."),
        ("Mixed Knights - East Army", "Hey, you! Come over here!"),
        ("Tita", "No...... please don't come near!"),
        ("Titus", "Ngh! Tita......!!"),
        (
            "Mixed Knights - South Army",
            "Now...... come over here......!",
        ),
        ("Emil", "Wh-what do we do-------------"),
        (
            "Mixed Knights - South Army",
            "Wh-what...... my body............ ugh!",
        ),
        (
            "Mixed Knights - South Army",
            "U, u, u, uwaaaaaaaaaaaaaaaah!!!",
        ),
        ("Transformed Emil-race", "WOOOOOOOOOOH!!!"),
        (
            "Mixed Knights - East Army",
            "A m-monster!!!$RA p-person turned into a monster!!!",
        ),
        (
            "Cornelio",
            "It's them after all......!$RThe moment he got close to them, he turned into a monster!!",
        ),
        (
            "Ulrika",
            "But how on earth......!$RThey didn't even look like they used magic......!",
        ),
        (
            "Egit",
            "U......... uuu............ my head...... GAAH.........!!",
        ),
        ("Transformed Emil-race", "WOOOOOOOOOOH!!!"),
        ("Loki", "Th-there's a monster over here too!!"),
        ("Bau", "A-awawawawawa......!"),
        ("Teacher Amis", "Everyone, get back!!"),
        ("Death", "You lot, hide behind me!"),
        ("Transformed Emil-race", "WOOOOOOOOOOH!!!"),
        (
            "Cornelio",
            "Waaaaah! Another person turned into a monster......?!",
        ),
        ("Neighborhood Chairman", "Calamity...... calamity......!!"),
        ("Calisto", "H-hey, what do we do?!"),
        ("Isaac", "What do we do...... we get out of here, fast!!"),
        ("Transformed Emil-race", "WOOOOOOOOOOH!!!"),
        ("Amedeo", "Waaaaaah!!"),
        (
            "Emil",
            "Th-this is bad...... everyone's turning into monsters......!",
        ),
        (
            "Hastur",
            "This is bad...... of all people, the knights$Rhave been turned into monsters......!",
        ),
        ("Transformed Emil-race", "WOOOOOOOOOOH!!!"),
        (
            "Belial",
            "Damn! This many monsters...... what are we supposed to do!",
        ),
        (
            "Teacher Amis",
            "Everyone! Take shelter inside the town! Quickly!!",
        ),
        ("Transformed Emil-race", "WOOOOOOOOOOH!!!"),
        ("Barulu", "This is...... kinda bad......!"),
        (
            "Marsha",
            "This is bad! The Alma kids are surrounded by monsters!!",
        ),
        ("Tita", "Let's hurry and help them!"),
        ("Hastur", "It's dangerous! There are too many monsters!"),
        (
            "Belial",
            "Then we beat every monster in front of us and.........!",
        ),
        (
            "Lily",
            "No good, it's too far from here......$REven if we beat the monsters,$Rit'll take too long and we won't make it in time......!",
        ),
        ("Transformed Emil-race", "WOOOOOOOOOOH!!!"),
        ("Emil", "Ngh! What do I do...... what can I do......---"),
        ("???", "Quit your whining!"),
        ("Calisto", "Huh.........?!"),
        ("Leos", "The monsters, in an instant......!!"),
        (
            "Neighborhood Chairman",
            "Wh-what...... what just happened?!",
        ),
        ("Cornelio", "That winged...... Titania guy saved us......?"),
        (
            "Ulrika",
            "No, wait...... those wings aren't a Titania's......!",
        ),
        (
            "Fena",
            "But those wings...... I've seen them somewhere.........------------",
        ),
        (
            "???",
            "Hey, hey, you've forgotten the guardian god of your own world?$RHow sad......",
        ),
        (
            "???",
            ".........Well, considering the era when I left this world$Rand the lifespan of the Emil race...... I guess it can't be helped.",
        ),
        ("Mixed Knights - East Army", "Guardian god......------"),
        ("Emil", "You came, Emil Dragon!!"),
        ("Marsha", "Emil Dragon?!"),
        ("Leos", "Th...... the Emil Dragon......?!"),
        (
            "Mixed Knights - North Army",
            "The guardian of the Emil world...... Ancient Emil------the Emil Dragon!",
        ),
        (
            "Emil Dragon",
            "Honestly, I didn't plan on stepping in until the very end.$RBut with the world this torn up,$RI can't just keep quiet.",
        ),
        (
            "Emil",
            "B-but you...... sealed Cthulhu at ECO Town$Rand couldn't move......?",
        ),
        ("Emil Dragon", "......Well, I'll get to that in due time."),
        (
            "Emil Dragon",
            "Breaking through this situation comes first, right?",
        ),
        (
            "Amedeo",
            "The Emil Dragon came......!$RThe guardian came rushing in for the world's crisis!",
        ),
        (
            "Mixed Knights - North Army",
            "Listen, Emil Dragon!$RRight now an unprecedented incident is happening$Rwhere many people living in the Emil world turn into monsters!",
        ),
        ("Emil Dragon", "Yeah, I know."),
        (
            "Mixed Knights - East Army",
            "The culprits of that incident are those people!$REmil Dragon, please, use your power to punish them------",
        ),
        (
            "Emil Dragon",
            "What nonsense are you talking?$RDo you seriously think they'd do something like that?",
        ),
        (
            "Mixed Knights - West Army",
            "B-but we were actually present at those places!",
        ),
        (
            "Mixed Knights - East Army",
            "Everyone says monsters always appear$Rwherever they go!$RAnd there's a woman adventurer who says she saw it happen!",
        ),
        (
            "Cornelio",
            "That's right. We heard from a woman adventurer too$Rthat they turned the Morg residents into monsters!",
        ),
        (
            "Calisto",
            "When monsters appeared in Tonka City, we heard$Ra woman adventurer say the same thing too!",
        ),
        ("Emil Dragon", "Don't mess with me!!"),
        (
            "Emil Dragon",
            "You should know: their kind hearts, how they work hard for others,$Rstraightforward, like true adventurers!",
        ),
        (
            "Emil Dragon",
            "Didn't a lot of you here get help from them?",
        ),
        (
            "Emil Dragon",
            "Hunting monsters, gathering items, delivering things to people you care about,$Rsometimes searching for people or collecting items...... they worked$Rso hard for you.",
        ),
        ("Emil Dragon", "Don't tell me you've forgotten that?"),
        (
            "Leos",
            "Th-that's true...... that Emil-race boy$Rhunted monsters for me too......",
        ),
        (
            "Neighborhood Chairman",
            "That big-chested Emil girl once$Rcarried Fareast's goods$Rto Acropolis for me.........",
        ),
        (
            "Cornelio",
            "Come to think of it...... when we were clearing monsters at the Tower of Light,$Rthose Dominion kids helped us......?",
        ),
        ("Ulrika", "Ah, I remember that time well too."),
        (
            "Ulrika",
            "On the way back, when our flying garden's engine broke,$Rthe Dominion girl who was with us fixed it.$RI was so surprised then......",
        ),
        (
            "Fena",
            "That Titania young master helped me too,$Rwith the survey of the Maimai Ruins......$RHow nostalgic.........",
        ),
        (
            "Emil Dragon",
            "The trust you placed in them, the gratitude you felt------",
        ),
        (
            "Emil Dragon",
            "is it something you can betray so easily over a single word$Rfrom some adventurer nobody knows?!",
        ),
        ("Amedeo", "I...... I............------"),
        (
            "Leos",
            "Th...... that's right...... we definitely$Rowed them......",
        ),
        ("Leos", "Why couldn't we believe that......"),
        (
            "Emil Dragon",
            "------Hey, <name>.$RYou've got some kind of device$Rfrom the Titania Dragon, right? Take it out, quick.",
        ),
    ]),
    Ask("!!", "Take out the Miasma Purifier"),
    Say(&[
        ("Emil Dragon", "Good........."),
        (
            "Emil Dragon",
            "Hey, you little Alma kids there!$RYou listen too!!",
        ),
        (
            "Emil Dragon",
            "We're going to purify all the miasma in the Emil world!$RLend me...... the power of feelings of every one of you!",
        ),
        ("Dark Feather", "Lend...... the power of feelings......?"),
        (
            "Emil",
            "Wait, Emil Dragon!$RCan we really purify the miasma of the whole world?!",
        ),
        ("Emil Dragon", "Doesn't matter if we can or not! We do it!!"),
        ("Emil", "That's crazy?!"),
        (
            "Hastur",
            "But...... the Emil Dragon is here.$RBelial and Lily came back.$RAnd there are the \"Alma\", who can handle enough power of feelings$Rto turn from monsters into human form.",
        ),
        ("Hastur", "It's worth a try."),
        (
            "Emil Dragon",
            "Well, even if it doesn't work,$Rwe'll just purify it bit by bit♪",
        ),
        ("Emil", "It always comes to that...... okay."),
        ("Emil", "<name>,$Ryou'll help too, right?"),
    ]),
    Ask("Of course", "Of course!"),
    Say(&[
        ("Emil", "Right, thank you!"),
        ("Emil", "Here we go, everyone!!"),
        (
            "Emil",
            "Think hard of the Emil world before the miasma filled it......$Rso it goes back to the Emil world as it was when it was peaceful!!",
        ),
        ("Emil", "And entrust that feeling......$Rto <name>!!"),
        ("Minnie Dou", "I don't really get it, but......"),
        (
            "Dark Feather",
            "We just need to wish for a peaceful Emil world,$Rfor everyone to be kind again.",
        ),
        (
            "Pepen",
            "Uuu~~......!$RPepen doesn't really get it, but......$RPepen will do her best!",
        ),
        (
            "Automedic",
            "Even I, a machine, could take this form......$RI should be able to use it too......!",
        ),
        (
            "Death",
            "Who would have thought I would end up using this power.",
        ),
        ("Barulu", "There ain't nothin' you can't do if you try."),
        ("Salamander", "Yeah! I'll do anything!"),
        ("White Familiar", "Yes! Everyone, let's do our best!"),
        (
            "Bau",
            "Hnnnnngh......!$RPlease go back...... to being kind people......!",
        ),
        (
            "Shabotan",
            "B-Bau-chan, don't push yourself!$RI-I'll do my best too!",
        ),
        ("Seahorse", "Everyone, unite your feelings------"),
        ("Loki", "Let's deliver our feelings...... to our master!"),
        (" ", "The power of feelings flowed into your body."),
        ("Hastur", "Wh-what is this------"),
        (
            "Titus",
            "An incredible amount of the power of feelings......!$RI can't believe this much gathered......!",
        ),
        (
            "Emil Dragon",
            "<name>!$RWe've entrusted our feelings to you!$RWipe the world's miasma out without a trace!!",
        ),
        (
            " ",
            "A strong wish for a peaceful Emil world and kind people$Rflowed in.$R<name> released that feeling$Rso it would reach the whole world.",
        ),
        (
            "Mixed Knights - West Army",
            "What...... is this refreshing feeling......",
        ),
        (
            "Mixed Knights - East Army",
            "Why...... were we so hot-headed until now...?",
        ),
        ("Emil Dragon", "......Looks like it worked."),
        (
            "Emil Dragon",
            "I can't believe you really wiped out all the miasma in the world.",
        ),
        ("R'lyeh", "D-did we really wipe out the world's miasma?!"),
        (
            "Emil Dragon",
            "Yeah, coming from me, who's dealt with the whale's miasma for ages,$Rthere's no mistake.",
        ),
        ("Emil Dragon", "Honestly, you're something else."),
        (
            "Marsha",
            "Now the people of the Emil world won't turn into monsters!",
        ),
        ("Emil Dragon", "Yeah...... but that's......------"),
        (
            "Emil Dragon",
            "after we beat the one who's still leaking miasma!",
        ),
        (
            "Hastur-possessed Adventurer",
            "Whoa...... close one, close one.........",
        ),
        (
            "Emil Dragon",
            "How dare you turn my precious people of Emil into monsters?$RYou'll pay dearly for this......!!",
        ),
        (
            "Mixed Knights - North Army",
            "That woman adventurer is the culprit who turned people into monsters......?",
        ),
        (
            "Cornelio",
            "It's true, because that woman adventurer told us......$Rwe thought these people were the culprits.",
        ),
        (
            "Amedeo",
            "Come to think of it, when people turned into monsters in Tonka,$Rthis woman adventurer was there too!!",
        ),
        (
            "Neighborhood Chairman",
            "B-but there was no girl like that in Fareast, was there?",
        ),
        (
            "Leos",
            "Right, in Fareast the only suspicious ones$Rwere those people...... there was no woman adventurer like that.",
        ),
        ("???", "That's not true!!"),
        ("Neighborhood Chairman", "Dionis......?"),
        (
            "Dionis",
            "I...... was once possessed and controlled by a monster.$RIt was right when the people of Fareast turned into monsters.",
        ),
        (
            "Dionis",
            "And I...... no, the monster possessing me$Rwas the one transforming people!",
        ),
        ("Dionis", "And after that monster left me......-----"),
        (
            "Dionis",
            "I saw it possess that woman adventurer in Tonka!!",
        ),
        ("Neighborhood Chairman", "What......?!"),
        (
            "Leos",
            "A monster...... is possessing her......?$RYou're saying a monster is controlling people?",
        ),
        ("Hastur-possessed Adventurer", "Kuku...... kukuku......"),
        (
            "Hastur-possessed Adventurer",
            "What a pity...... ah, what a pity.",
        ),
        (
            "Hastur-possessed Adventurer",
            "I thought I'd get to see a little more of an amusing show......$RBut it seems this is as far as it goes.",
        ),
        ("Calisto", "A m-monster!!!"),
        ("Ulrika", "A-a monster came out of a person!!"),
        ("Emil Dragon", "You lot, stay back!!"),
        (
            "R'lyeh",
            "Showing us your true form on purpose,$Rdoes that mean you've finally given up?",
        ),
        (
            "Hastur",
            "Kukuku, if you seriously think that,$Ryou've got flowers for brains.",
        ),
        ("R'lyeh", "Wh-what did you saaay?!"),
        (
            "Hastur",
            "I showed myself to you$Rbecause there's no longer any need to hide, obviously.$RKukukuku.........------",
        ),
        ("Hastur", "Wha...... could it be------"),
        (
            "Some Creature's Cry",
            "■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■$R■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■$R■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■$R■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■",
        ),
        ("Emil", "U-uwaaaaaah!!"),
        ("Marsha", "Wh-what?! An earthquake?!"),
        ("Hastur", "Could it be...... this presence is.........!"),
        (
            "Emil Dragon",
            "Hastur...... you...... you reincarnated the whale, didn't you?",
        ),
        ("Hastur", "Kukuku, exactly."),
        (
            "Hastur",
            "What I was after was time until Cthulhu's revival......$Rno, until its reincarnation was complete.",
        ),
        (
            "Hastur",
            "Thanks to you dawdling,$Rit's fully awake now, see? Kukuku.",
        ),
        (
            "Emil",
            "Wh-what does that mean......?$RWas the Emil Dragon's seal broken?",
        ),
        (
            "Emil Dragon",
            "No, to put it simply-------$Rhe made a \"new whale\".",
        ),
        ("Emil", "What?!"),
        (
            "Hastur",
            "The dimension made to imprison it$Rshould be about devoured by now.",
        ),
        ("Hastur", "Then its next target is...... the Emil world!!"),
        (
            "Hastur",
            "All Cthulhu wants is food to satisfy its appetite.",
        ),
        (
            "Hastur",
            "There's no telling it will target the Emil world and attack it, is there?",
        ),
        ("Hastur", "Kukuku, truly foolish, my other half."),
        (
            "Hastur",
            "Do you seriously think I'd attempt Cthulhu's revival$Rwithout considering that?",
        ),
        ("Hastur", "What?"),
        (
            "Hastur",
            "The reincarnated Cthulhu is under my complete control.$RWhich world it devours$Ris entirely up to my whim.",
        ),
        (
            "Hastur",
            "You all can await the end$Rcowering before a doom that could come at any time!!",
        ),
        ("Hastur", "Kukuku...... hahahahaha------!"),
        ("Emil Dragon", "Ngh...... wait, Hastur!!"),
        ("Belial", "Wha...... that bastard vanished?!"),
        (
            "Emil Dragon",
            "There was no resistance...... looks like he got away......",
        ),
        (
            "Marsha",
            "H-hey...... what Hastur said just now...... is it true?",
        ),
        (
            "Titus",
            "That Cthulhu has revived?$RIt could be he was bluffing on purpose$Rto shake us......",
        ),
        ("Emil Dragon", "No, it's probably true."),
        (
            "Emil Dragon",
            "Otherwise I wouldn't have left the whale at ECO Town$Rand come all the way here.",
        ),
        (
            "Emil Dragon",
            "Anyway, how I came here, how to fight the revived whale,$Rthere's a mountain of things I want to tell you.$RI'd like to talk somewhere calm, though......",
        ),
        (
            "Marsha",
            "There are other monsters around here,$Rso let's go inside Acropolis City.$RIt should be fine there, right?",
        ),
        (
            "Emil Dragon",
            "Oh, sounds good.$RI'd like a tasty meal for the first time in ages.",
        ),
        ("Titus", "Don't we have no time to relax......?"),
        ("Emil Dragon", "Kidding, just kidding."),
        (
            "Emil Dragon",
            "Then let's break up for now and regroup in Acropolis City.",
        ),
        ("Emil", "Right, got it, Emil Dragon."),
    ]),
];

/// Step #14: the Emil Dragon's plan.
pub const PLAN: &[Beat] = &[
    Say(&[
        ("Emil Dragon", "Oh, looks like everyone's here."),
        (
            "Hastur",
            "<name> and I were the last......$RDid we keep you waiting?",
        ),
        (
            "Emil Dragon",
            "Nah, thanks to that I had time to peek into Emil's memories.$RIt worked out just right.",
        ),
        ("Emil Dragon", "Nice to meet you, Hastur."),
        (
            "Emil Dragon",
            ".........Man, getting friendly with someone who has the presence$Rof an enemy I once fought feels really weird......",
        ),
        (
            "Hastur",
            "I have no memory of fighting the Emil Dragon......$RBut I am also him himself,$Rso if I was rude, I apologize.",
        ),
        (
            "Emil Dragon",
            "Oh-ho, rude doesn't begin to cover it, you know?$RI won't be satisfied without some kind of apology gift.",
        ),
        (
            "Hastur",
            "An apology......?$RCould I give anything that would satisfy a guardian......?",
        ),
        ("Emil Dragon", ".........Pfft------"),
        ("Emil Dragon", "Hahahahaha! Kidding, just kidding!"),
        ("Hastur", "K-kidding......?"),
        (
            "Emil Dragon",
            "You overthink everything,$Rand you try too hard to shoulder everything alone.",
        ),
        (
            "Emil Dragon",
            "Even in Emil's memories, you always had that brooding face.$RWell, your original self is doing bad things,$Rso it can't be helped............ but------",
        ),
        (
            "Emil Dragon",
            "I bet you were thinking that if you could stop Hastur,$Rit'd be fine to go down together with him...... right?",
        ),
        ("Hastur", "............!"),
        ("Emil Dragon", "Haha, you're easy to read......"),
        (
            "Emil Dragon",
            "Listen. You're already a member of the party, a friend.$RThere's no one who wouldn't be sad if you were gone.",
        ),
        (
            "Emil Dragon",
            "Don't you ever do something like a stupid self-sacrifice...... got it?",
        ),
        (
            "Hastur",
            ".........As expected of the guardian of the world...... you saw through all of it.",
        ),
        (
            "Emil Dragon",
            "I haven't watched so many people for nothing.$RDon't lie too much: I can see through it easily.",
        ),
        (
            "Emil Dragon",
            "<name>, you too,$Rkeep a firm hold on his reins so he doesn't do anything reckless, okay?",
        ),
    ]),
    Ask("Right", "Got it!"),
    Say(&[
        (
            "Hastur",
            "But even so, I...... bear the sin of the other me$Rcausing trouble for the people of this world.",
        ),
        (
            "Hastur",
            "Even if I'm told not to be so tense, I don't know what to do......",
        ),
        ("Emil Dragon", "It's simple."),
        ("Emil Dragon", "Here, look at those guys there."),
        (
            "Marsha",
            "W-will Emil grow up like that when he's older......?",
        ),
        ("R'lyeh", "What, Marsha...... you like that flashy type?"),
        ("Marsha", "O-of course not!!"),
        (
            "Lily",
            "Then what kind of Emil do you want him to grow into, Marsha?",
        ),
        (
            "Marsha",
            "Well, of course, pure and innocent and honest and cute like he is now,$Rbut when it counts, leading me like a boy should---",
        ),
        (
            "Marsha",
            "and yet still a bit scatterbrained so I can't leave him alone,$Rlike he can't manage without me after all--------------",
        ),
        ("Lily", ".................................................."),
        (
            "Lily",
            "R'lyeh, while Belial and I were gone,$Rwhat on earth happened to Marsha?",
        ),
        (
            "Lily",
            "Don't tell me Cthulhu's miasma made her lose her mind?",
        ),
        (
            "R'lyeh",
            "W-well......--------$RThis is pretty much how Marsha is when she talks about Emil......?",
        ),
        (
            "Marsha",
            "---So that's why,$Rnow we have to make Emil grow up pure and proper, just as he is now!",
        ),
        ("Tita", "The Emil raising plan!"),
        (
            "Emil",
            "Everyone, what are you talking about?$RI heard my name.........------",
        ),
        ("Marsha", "N-nothing!"),
        ("Emil", "R-really?"),
        ("Hastur", "............Ha...... ha......"),
        (
            "Hastur",
            "I see, I do feel the tension I had has loosened......",
        ),
        ("Emil Dragon", "Heh...... right?"),
        (
            "Emil Dragon",
            "All right, you lot!$RThat's enough fun chatter.$RFrom here on, we talk about protecting the world......?",
        ),
        ("Emil", "R-right......!"),
        (
            "Emil Dragon",
            "First, a check of the current situation, including why I came here.",
        ),
        (
            "Emil Dragon",
            "Do you remember when Hastur invaded the Titania world before?",
        ),
        (
            "Emil",
            "Y-yeah......$RHastur used the Titania world's barrier$Rto amplify his own power.",
        ),
        (
            "Emil",
            "That power was poured into Cthulhu,$Rand Cthulhu woke up......-----",
        ),
        (
            "Emil Dragon",
            "Mostly right...... but a bit off.$RIt's not that Cthulhu woke up.",
        ),
        (
            "Titus",
            "Come to think of it, the Emil Dragon said......$RHastur reincarnated Cthulhu$Rand created a new Cthulhu.",
        ),
        ("Emil Dragon", "That's right."),
        (
            "Emil Dragon",
            "Hastur activated Cthulhu with the power he poured in......$Rbut instead of waking it, he generated that power as a new individual$Rin another dimension.",
        ),
        (
            "Emil Dragon",
            "Because of that, the Cthulhu I'd sealed$Rbecame a mere empty shell.",
        ),
        (
            "Marsha",
            "Ah, so that's why the Emil Dragon could come out$Rof the ECO Town dimension!",
        ),
        ("Emil Dragon", "That's how it is."),
        (
            "Emil Dragon",
            "But I never thought he'd revive Cthulhu this way.$RTo think his obsession was this strong...... I'm impressed.",
        ),
        (
            "R'lyeh",
            "This is no time to be impressed.$RIf Cthulhu has revived, we have to stop it!",
        ),
        ("Emil Dragon", "Of course. That's why I came here."),
        ("Emil Dragon", "To seal...... the newly born Cthulhu."),
        (
            "Lily",
            "If we attempt a seal, what's the probability of success?",
        ),
        (
            "Emil Dragon",
            "Going head-on with our current strength, the chance of sealing it is probably under 1%.",
        ),
        (
            "Belial",
            "U-under 1%?!$RThat's as good as saying it's impossible!",
        ),
        ("Emil Dragon", "Honestly, it's tough."),
        (
            "Emil Dragon",
            "Even the Cthulhu I managed to seal took the ancient people of that time......$Rwith their immense power, and all the guardians of the worlds fighting together to finally weaken and seal it.",
        ),
        (
            "Emil Dragon",
            "And this time that cunning Hastur is controlling it like a pawn.$RThat's a different thing from facing a mere wild creature.",
        ),
        (
            "Emil Dragon",
            "Even if we fight Cthulhu head-on, without the ancient people$Rthe chance of weakening it enough to seal it is low.$REven with the guardians together.",
        ),
        ("Tita", "Th-then...... there's nothing we can do......?"),
        ("Emil Dragon", "In a head-on fight, nothing."),
        (
            "Emil Dragon",
            "But if there's a way that doesn't fight it head-on, there's a chance.",
        ),
        ("Emil", "A way that doesn't fight it head-on......?"),
        (
            "Emil Dragon",
            "Right. Cthulhu has immense power......$RSealing it is the only way to repel it.",
        ),
        ("Emil Dragon", "But...... what about Hastur himself?"),
        (
            "Titus",
            "I see...... Cthulhu has absolute power, so it can't be defeated......$Rbut that doesn't apply to Hastur, who controls it.",
        ),
        (
            "Titus",
            "If Hastur's control is gone, Cthulhu won't deliberately target$Rand eat this world, and the risk of sealing it goes down, is that it!",
        ),
        ("Emil Dragon", "Yeah, exactly."),
        ("Marsha", "B-but Hastur...... where on earth is he?"),
        (
            "Emil Dragon",
            "To control Cthulhu, Hastur must be near Cthulhu,$Rin a place where he's absolutely safe.",
        ),
        (
            "Belial",
            "An absolutely safe place...... is there such a thing?",
        ),
        ("Hastur", "......Inside Cthulhu, you mean."),
        ("Emil Dragon", "Yeah, probably."),
        ("Tita", "Inside Cthulhu? He's in its stomach?"),
        ("Hastur", "Not quite......"),
        (
            "Hastur",
            "<name> should understand.$RHow did he control you?",
        ),
    ]),
    Ask("At that time......", "He possessed my body"),
    Say(&[
        ("R'lyeh", "Yes, that's what you said."),
        (
            "Titus",
            "But I've never heard of ordinary possession taking over someone's mind......",
        ),
        (
            "Hastur",
            "Right. So to take over the mind,$Rhe placed a certain device in <name>.",
        ),
        (
            "Hastur",
            "And through that device...... I was able to$Rmeet <name>.",
        ),
        ("Emil", "A device......? What on earth is------"),
    ]),
    Ask("That is", "Hastur's spirit world was built inside my body"),
    Say(&[
        (
            "Hastur",
            "Right. He can build his own world inside a person's mind.$RFrom that world, he worked directly on the host's mind and controlled it.",
        ),
        (
            "Emil",
            "So that means Hastur possessed Cthulhu......$Rbuilt his own world, and is controlling it from there......?",
        ),
        ("Hastur", "Probably."),
        (
            "Belial",
            "B-but then...... how do we beat Hastur?$RIf he's burrowed into Cthulhu's mind,$Rwe can't lay a hand on him......",
        ),
        (
            "Hastur",
            "With ordinary possession, we certainly couldn't lay a hand on him.$RBut he has built a place, his own world,$Rinside Cthulhu.",
        ),
        (
            "Hastur",
            "If we possess Cthulhu and slip into that world,$Rwe should be able to confront Hastur.",
        ),
        (
            "Emil",
            "Possess Cthulhu and storm into that world...... I see!",
        ),
        ("Titus", "But can you possess a giant whale that easily?"),
        ("Emil Dragon", "Definitely impossible."),
        ("R'lyeh", "Whaaat?!"),
        ("R'lyeh", "Then...... what are we supposed to do!!"),
        ("Emil Dragon", "That's where <name>'s power comes in."),
        ("Emil", "<name>'s power......?"),
        (
            "Emil Dragon",
            "Cthulhu has immense power,$Rand probably strong resistance to possession too.",
        ),
        (
            "Emil Dragon",
            "But <name>$Rhas a \"divine weapon\" made from a World Orb.",
        ),
        (
            "Emil Dragon",
            "A divine weapon amplifies the power of feelings$Rand can also strengthen willpower.$RIf we strengthen the whole party's willpower with the divine weapon,$Ryou should be able to possess even Cthulhu.",
        ),
        (
            "Hastur",
            "But I don't think Cthulhu...... no, Hastur$Rwill quietly let that happen.",
        ),
        ("Emil Dragon", "Yeah, so here's the plan."),
        (
            "Emil Dragon",
            "All of us weaken Cthulhu as much as possible.$RWhen its resistance weakens, I stop Cthulhu's movements with everything I've got.",
        ),
        (
            "Emil Dragon",
            "The moment it stops, we strengthen the party's willpower with the divine weapon$Rand possess Cthulhu.",
        ),
        (
            "Emil Dragon",
            "Then, in the world you possess into, you defeat Hastur......$RThat's the best way to fight with our current strength.",
        ),
        (
            "Hastur",
            "......Indeed, that seems the most hopeful choice......",
        ),
        (
            "Emil",
            "Right...... since we can't win fighting Cthulhu directly,$Rthat seems to be the only way.",
        ),
        ("Marsha", "Yes, I think that plan is good too."),
        (
            "Belial",
            "Heh, if I can pay Hastur back for this arm,$RI'll do it any way it takes!",
        ),
        (
            "R'lyeh",
            "After all his running around, my frustration's piled up.$RI won't feel better unless I take it out on Hastur directly!$RI agree with that plan too!",
        ),
        (
            "Titus",
            "I agree with that plan too.$RI won't be satisfied until I land a blow on him.",
        ),
        (
            "Tita",
            "Cthulhu...... the whale isn't to blame!$RIf we can avoid hurting the whale as much as possible,$RI agree with that plan!",
        ),
        (
            "Lily",
            "I have no objection either.$RIt has the highest survival probability and is rational.",
        ),
    ]),
    Ask("All right!", "Let's all stop Hastur!"),
    Say(&[
        ("Emil Dragon", "Heh, glad you're quick on the uptake!"),
        (
            "Emil Dragon",
            "Then, to prepare for the battle with Cthulhu and Hastur,$Reveryone go get ready.$RAs soon as you're done, regroup here!",
        ),
    ]),
];

/// Step #15: everyone sees the party off.
pub const SEND_OFF: &[Beat] = &[
    Say(&[
        (
            "Emil Dragon",
            "Oh, you're here...... looks like you're all set!",
        ),
        ("Emil Dragon", "Emil, how's the flying castle?"),
        ("Emil", "Right, it's moored just outside Uptown!"),
        (
            "R'lyeh",
            "The dimensional coordinates the Emil Dragon told us$Rare already entered.$RWe can launch anytime!",
        ),
        (
            "Emil Dragon",
            "All right, this is the last battle...... brace yourselves, let's go!",
        ),
        ("Emil", "Right, then...... let's go, everyone!!"),
        ("???", "Wait a moment!"),
        ("Lilie", "L-looks like we just made it."),
        ("Captain Kidd", "Just barely safe, huh♪"),
        (
            "Emil",
            "Everyone from the Mitama...... and everyone from the Lore?!",
        ),
        (
            "Marsha",
            "H-huh...... the Lore girls......$Rseem kind of smaller$Rthan when we saw them in Fareast......?",
        ),
        (
            "Alucard",
            "We can only act in that form$Rfor a very short time.",
        ),
        (
            "Stella",
            "Yes♪ So normally we spend our time in this form$Rto save our strength.",
        ),
        (
            "Lorelei",
            "It's our trump-card form for when it really counts.",
        ),
        ("Emil", "Ah, i-is that so......"),
    ]),
    Ask("Everyone?!", "Why are you here?"),
    Say(&[
        (
            "Forte",
            "We heard from people in Acropolis City.$RThat you were getting ready to go to the decisive battle......... you see.",
        ),
        (
            "Hisui",
            "There's no guarantee a Mitama's functions will work properly in an unknown dimension......$RSo we can't go to the decisive battle,$Rbut we thought we could at least see you off......$Rso we joined up with the Lore and came here.",
        ),
        (
            "Mephistopheles",
            "As you can see...... we used up our power and can't fight for a while.$RWe leave the fate of this world to you.",
        ),
        (
            "Bastet",
            "We'll stay here and mind the house......$RBut we'll pray for$R<name>'s victory, okay?",
        ),
        (
            "Le Fay",
            "Yes.$RAll of us will be waiting for our master's return.",
        ),
        (
            "Paracelsus",
            "Indeed, our feelings are always with our master.$RGood fortune in battle......",
        ),
        (
            "Werewolf",
            "Truly, I'd like to fight alongside you too......-----$RBut that can't happen now......$RSo take my feelings with you,$R<name>!",
        ),
        (
            "Kiyohime",
            "I...... will wait right here for$R<name>-sama's return, always.$RI believe in your victory......!!",
        ),
        (
            "Tamamo",
            "I'll wait for my master to come home too.$RWhen you're back, I'll give you lots of fluffy cuddles♪",
        ),
        (
            "Lucifero",
            "The world should not end yet.$RWeave...... the continuation of this world's story, my hero.",
        ),
        (
            "Captain Kidd",
            "You can ride a flying whale or two!$RYou're my proud crew member,$Rso go show me♪",
        ),
        (
            "Lorelei",
            "Sounds like things are pretty heavy,$Rbut master can beat up a whale, easy.",
        ),
        ("Stella", "You already know,$Rthat I love happy endings."),
        (
            "Stella",
            "I believe you can save this world$Rand make everyone smile.",
        ),
        ("Stella", "I'm praying for$R<name>-san's victory♪"),
        (
            "Alucard",
            "You haven't forgotten the promise in Fareast, have you?$RWhen you return, you'll do anything I say.",
        ),
        (
            "Alucard",
            "I won't allow you to skip out on a promise,$Rso you absolutely must come back!",
        ),
        (
            "Mikoto",
            "There's no way <name> would lose to a whale.$RLooking forward to your stories.",
        ),
        (
            "Rai",
            "I wanted to fight a huge whale too,$Rbut I don't wanna stop moving and be a burden......$RSo I'll wait here.",
        ),
        ("Rai", "You'd better come back!"),
        (
            "Mei",
            "It's a pity I can't show you how cool I am in battle......",
        ),
        ("Mei", "I yield this big moment to <name>!"),
        (
            "Kyrie",
            "So that you may return any time, <name>-sama,$RI will have the celebration prepared.",
        ),
        ("Kyrie", "I pray for your good fortune in battle."),
        ("Nanai", "I wanted to see the big whale too!"),
        ("Nanai", "When you beat it, bring it home!"),
        (
            "Ruri",
            "<name>, just don't do anything reckless.$RBe sure...... to come back.",
        ),
        (
            "Aria",
            "Truly, I'd like to follow <name>-san$Rto the battlefield too......----$RBut since I might hold you back,$RI'll wait here for your return.",
        ),
        ("Aria", "Please...... be sure to come back!"),
        (
            "Forte",
            "The enemy is a giant whale......---$RBut I believe <name>-chan$Rwill never lose♪",
        ),
        (
            "Elise",
            "Bravely taking on even a mighty foe......$Rthe <name>-san I know$Rcould never lose here!!",
        ),
        ("Elise", "Please have confidence♪"),
        (
            "Ceres",
            "Everyone here knows$Rhow strong <name>-san is. You'll surely be fine!$RWhen you come back, let's all celebrate.",
        ),
        ("Ceres", "It's a promise, okay?"),
        (
            "Lilie",
            "Things've gotten awful serious......$RBut I reckon you'll sort it out somehow.",
        ),
        ("Lilie", "We're leavin' this world to you."),
        (
            "Hisui",
            "The chalk-white whale...... to think it would revive again in this era......$RThe battle with the whale will surely be fierce.",
        ),
        (
            "Hisui",
            "But with the bonds and strength you have woven,$RI believe you can surely stop the whale.",
        ),
        ("Hisui", "We'll be waiting for your return."),
    ]),
    Ask("Everyone......", "Thank you!"),
    Say(&[
        ("???", "Oh-ho, good, looks like we made it somehow!"),
        ("Tai-niisan", "Yo, <name>!"),
        (
            "Olivia",
            "Senpai! Thank goodness...... you're still in Acropolis!",
        ),
    ]),
    Ask("Huh?", "Olivia...... and everyone too!"),
    Say(&[
        (
            "Leviathan",
            "Truly, we wanted to follow <name>$Rinto battle too, but......",
        ),
        (
            "Cerberus",
            "We heard we might not be able to keep these bodies in an unknown dimension......$RSo we rushed over thinking we could at least see you off!!",
        ),
        (
            "Asmodeus",
            "<name>-sama!!!!$RThis Asmodeus will await <name>-sama's return$Rlike a faithful dog!",
        ),
        ("Asmodeus", "Be sure! Be sure to come back!"),
        (
            "Isis",
            "<name> big sister is really strong, you know?$RI guarantee it.",
        ),
        (
            "Isis",
            "So you can puff out your chest even more.$RBe confident, okay♪",
        ),
        (
            "Baphomet",
            "Oh my, looks like things have gotten serious~.$RBut you've overcome all sorts of hardships,$Rso you'll surely be fine.",
        ),
        ("Baphomet", "Do your best, <name>♪"),
        (
            "Kirin",
            "With you around I never get bored, but......$RThis time I'm stayin' home, I guess......",
        ),
        (
            "Kirin",
            "I'll be waitin' for you to come back,$Rso tell me some fun stories~.",
        ),
        (
            "Yatagarasu",
            "My friend, <name>.$RA whale of fearsome power...... I would dearly like to cross swords with it,$Rbut in this temporary body I cannot go to the place of the decisive battle......----",
        ),
        (
            "Yatagarasu",
            "So I entrust the fate of this world to you.$RStrike down the evil beast threatening the world with your power!",
        ),
        (
            "Leviathan",
            "I never imagined a giant whale$Rwould actually revive......",
        ),
        (
            "Leviathan",
            "It'll surely be a dangerous fight...... so don't do anything reckless.",
        ),
        ("Leviathan", "Be sure to come back, okay?"),
        (
            "Lilim",
            "I can't believe the world is in crisis right now.$RThat's how reliable$R<name> is, I guess♪",
        ),
        ("Lilim", "Go wrap up that whale in a snap, okay?"),
        (
            "Kaguya",
            "The white whale...... it is probably the same kind of being$Ras the monster that drove my world to ruin.",
        ),
        (
            "Kaguya",
            "I cannot be of help, but I pray for your victory.",
        ),
        (
            "Cerberus",
            "Leave this world to us while you're gone!$RWhatever strong enemy comes, we'll protect the world with everyone's strength!",
        ),
        (
            "Cerberus",
            "So, <name>-san,$Rgo fight with everything you've got!",
        ),
        (
            "Ke",
            "(Indeed, leave it to us and fight to your heart's content.)",
        ),
        ("Ro", "(Ufufu, we have to do our best too.)"),
        (
            "Izanami",
            "<name>-sama......!$RI...... believe in your victory and your return......!$REven if it takes years, decades, millennia, I shall wait$Rhere for your return!",
        ),
        (
            "Izanami",
            "When this battle is over, let us hold our wedding at the White Cathedral!",
        ),
        (
            "Valkyrie",
            "Izanami...... apparently that raises an ominous flag, so stop it......",
        ),
        (
            "Valkyrie",
            "<name>.$RYour body will be mine someday.$RIf you disappear here it'll ruin my plans,$Rso you absolutely must come back. Got it?",
        ),
        ("Bahamut", "<name>."),
        ("Bahamut", "I shall go with you as well."),
        (
            "Tai-niisan",
            "Like I keep tellin' ya!!$RThere's no guarantee that body of yours'll work in another dimension,$Rso you're stayin' home, I said!",
        ),
        (
            "Bahamut",
            "But the white beast that devoured my world......$Ris right nearby......!!!$RIf I do not destroy it, what should I destroy!!",
        ),
        (
            "Bahamut",
            "Even if this body perishes, I will fight the white beast!!",
        ),
        ("Tai-niisan", "No good...... he won't listen......"),
        ("Tai-niisan", "<name>, say somethin' to him......"),
    ]),
    Ask("I understand how you feel, but", "Persuade Bahamut"),
    Say(&[
        (
            " ",
            "Bahamut is to be the king of this world;$Ris it all right for a king to abandon his people and perish?$RYou tried to persuade him.",
        ),
        (
            "Bahamut",
            "......Indeed, if a king does not protect his people, what would he protect,$Ris the point......",
        ),
        (
            "Bahamut",
            "But the white beast is my world's enemy...... grrr......!",
        ),
    ]),
    Ask("Here......", "I'll deal with Cthulhu myself"),
    Say(&[
        (
            " ",
            "You persuaded him that you would deal with Cthulhu in Bahamut's place.",
        ),
        (
            "Bahamut",
            "......If <name>$Rgoes that far, this time I shall yield it to you.",
        ),
        (
            "Bahamut",
            "But if it comes to this world, I will fight it! Understood!!",
        ),
        (
            "Olivia",
            "Talking around Bahamut-san, who never listens to anyone......$RAs expected of Senpai......!",
        ),
        ("???", "Ah! There's our master!"),
        ("Teacher Amis", "Ah, hey! You children!!"),
        (
            "Minnie Dou",
            "<name>!$RYou're going to fight the giant whale, right?$RMinnie and the others came to see you off!",
        ),
        (
            "Dark Feather",
            "<name>, are you fighting a strong enemy?$RDon't get hurt. Promise, okay?",
        ),
        (
            "Bau",
            "W-we'll cheer for you here!$RDo your best, <name>-san!",
        ),
        (
            "White Familiar",
            "U-um.........!$RPlease...... be careful!$RPlease be sure to come back...... okay?",
        ),
        (
            "Shabotan",
            "What's the white whale like, I wonder?$RWhen you come back, tell me lots of stories!",
        ),
        (
            "Barulu",
            "A giant whale...... it must be a terribly strong enemy......$RDon't do anything reckless.",
        ),
        (
            "Pepen",
            "All Pepen and the others can do is cheer.$RSo we'll cheer really hard!$R<name>-san, do your best too!",
        ),
        (
            "Salamander",
            "You're fighting a giant whale, right? That's so cool!!$RTell me all about it when you get back!$RI'll be waiting!",
        ),
        (
            "Automedic",
            "A giant enemy...... there must be a lot of danger.$RBut I believe <name>$Rcan beat any enemy.$RBe sure to come back.",
        ),
        (
            "Seahorse",
            "Even if we are not on the same battlefield,$Rour feelings are connected.$RI await <name>-sama's return$Rwith all my heart.",
        ),
        (
            "Death",
            "Good grief...... to think that adventurer from back then has grown$Rinto one who sways the fate of this world...... growth is a fearsome thing.",
        ),
        (
            "Death",
            "But <name>$Rwill surely protect this world...... go with your head held high.",
        ),
        (
            "Loki",
            "I know <name>-sama$Rhas the strength to lose to no enemy!$RA whale is nothing for our master!$RSo I'll wait here quietly for our master's return♪",
        ),
    ]),
    Ask("Thank you", "I'll be sure to come back!"),
    Say(&[
        (
            "Teacher Amis",
            "I-I'm sorry.$RThese children absolutely insisted$Ron coming to see you off......",
        ),
        ("Emil", "A-ahahahaha......"),
        ("Emil", "But...... it's really encouraging!"),
        ("Teacher Amis", "I'm glad to hear you say that."),
        (
            "Teacher Amis",
            "<name>-chan, too,$Ryou may have graduated from the school, but you're still my dear student.",
        ),
        (
            "Teacher Amis",
            "So I'm cheering for your battle with all my heart.",
        ),
        ("Teacher Amis", "......Go do your best."),
        (
            "???",
            "Hey, hey, at least let us say hello before you head off to the decisive battle.",
        ),
        (
            "Egit",
            "Don't be a stranger! Leaving without saying a word!",
        ),
        (
            "Olga",
            "That's right!$RWe have a mountain of things we need to tell you!",
        ),
        ("Olga", "We can't let you go off$Rwithout telling you!"),
        ("Hastur", "Th-this is------"),
        ("Marsha", "People from...... all over the Emil world......!"),
        ("Mayor", "We...... must apologize to you."),
        (
            "Mayor",
            "Even though we were incited by that monster,$Rwe forgot our debt to you and did terrible things.$RI'm truly sorry.",
        ),
        (
            "Emil",
            "I-it's fine! Back then the miasma's.........---------$Rthe monster's power made everyone act strange too!",
        ),
        (
            "Tita",
            "That's right! Mayor, you wanted to protect your town, didn't you?$RI think your judgment in that situation was right.",
        ),
        (
            "Mayor",
            "......Thank you.$RWe will never betray you again.$RThis time...... let us believe in you.",
        ),
        ("Mayor", "------In your victory...... in this battle."),
        ("Emil", "Mayor of Tonka......!"),
        (
            "Neighborhood Chairman",
            "Isn't it about time you let me say something cool too?",
        ),
        ("Emil", "The Neighborhood Chairman...... of Fareast!"),
        (
            "Neighborhood Chairman",
            "We're sorry too.........$REven if the monster's power made us act strange,$Rwe treated you terribly.",
        ),
        (
            "Neighborhood Chairman",
            "So, no matter what...... before you left,$RI wanted to apologize!!",
        ),
        (
            "Neighborhood Chairman",
            "As the representative of Fareast, and as myself----$R......I'm sorry............!!",
        ),
        (
            "Marsha",
            "Please don't worry about it either, Chairman.$RProtecting the town is your job, after all.$RJust that you came here makes me happy♪",
        ),
        (
            "Neighborhood Chairman",
            "What a kind heart...... an admirable adventurer spirit......!!",
        ),
        (
            "Neighborhood Chairman",
            "We betrayed you once, but......$Rthis time we'll believe in you to the very end!$RBe sure to win and come back!!",
        ),
        (
            "Leos",
            "When you come back, all the nations are going to throw a huge celebration!",
        ),
        (
            "Calisto",
            "You're the guests of honor, so you'd better come back!!",
        ),
        (
            "Mayor",
            "Hehe, this time you'll accept the party invitation, won't you?",
        ),
        ("Emil", ".........Yes!!"),
        ("Belial", "Well, can't let them see us looking sorry now!"),
        (
            "Hastur",
            "Indeed, we've received this many feelings.$RWe absolutely can't lose.",
        ),
        (
            "Lily",
            "Losing was never an option to begin with.$RTo answer everyone's feelings, we will win without fail.",
        ),
        ("Titus", "Passionate words, for Lily."),
        ("Titus", "But that's just the right attitude."),
        ("R'lyeh", "All right then, everyone!$RFor the party------"),
        ("R'lyeh", "No, wait!"),
        (
            "R'lyeh",
            "To protect the peace of the world...... we're doing the greatest operation in history!",
        ),
        (
            "Emil",
            "Hahaha...... so, what's the operation name this time?",
        ),
        ("R'lyeh", "Fufufu...... the operation name is--------"),
        (
            "R'lyeh",
            "\"Punch Hastur inside Cthulhu once and make the world peaceful!\"$Rthat's it!!",
        ),
        (
            "Belial",
            "......Heh, no naming sense as usual,$Rbut it's easy to understand, so it's perfect!!",
        ),
        ("R'lyeh", "Hmhm♪ You can praise me more!"),
        ("Emil", "Then, everyone!"),
        (
            "Emil",
            "Operation Punch-Hastur-Inside-Cthulhu-Once-Etc.,$Rbegin!!",
        ),
        ("R'lyeh", "Don't abbreviate it!!"),
    ]),
];

/// Step #15: Emil before the final battle.
pub const LAST_BATTLE: &[Page] = &[(
    "Emil",
    "Ah, <name>!$RThis is the last battle...... let's go!",
)];
