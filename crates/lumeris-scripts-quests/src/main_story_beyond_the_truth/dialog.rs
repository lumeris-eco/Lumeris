//! The dialog of Beyond the Truth: the scene of every step in order (`$R` = line break, `<name>` = the PC).

use super::Beat::{Ask, Hand, Need, Route, Say};
use super::*;

/// The scene for each stage of the Beyond the Truth chapter, in order.
pub(super) static STEPS: [Step; 46] = [
    // 1. 10010390: ドミニオンの傭兵 Dominion Mercenary (11002338)
    Step {
        events: &[MERCENARY],
        beats: &[
            Say(&[
                ("Dominion Mercenary", "You! Could you be......$R<name>!?"),
                (
                    "Dominion Mercenary",
                    "Wow, I'm so happy,$RI get to meet the hero of the war against DEM!",
                ),
                (
                    "Dominion Mercenary",
                    "Oh, right.$RI came to deliver a message from the Resistance Leader.",
                ),
                (
                    "Dominion Mercenary",
                    "Let's see, if I remember right......$R\"We found out how to get to the Titania World,$R so come to the Resistance HQ!\" is what he said.",
                ),
                (
                    "Dominion Mercenary",
                    "If you're up for it, shall I take you to the Resistance HQ?",
                ),
            ]),
            Ask {
                q: "Be taken to the Resistance HQ?",
                opts: &["Go to the Resistance HQ", "Not yet"],
                yes: &[(
                    "Dominion Mercenary",
                    "All right, got it! Then let's head out!",
                )],
                no: &[],
            },
        ],
    },
    // 2. 10010400: Resistance HQ (no NPC: navi spot West Fort 12021000 60,132)
    // the HQ has no NPC of its own for this party scene: it runs on the Resistance Leader
    Step {
        events: &[LEADER],
        beats: &[Say(&[
            (
                "Resistance Leader",
                "Oh, you came. Sorry for calling you over so suddenly.",
            ),
            ("R'lyeh", "Oh, <name>!$RI've been waiting forever!"),
            (
                "Marsha",
                "It looks like we found out how to get to the Titania World!$RRight? Doctor!♪",
            ),
            (
                "Dr. Stein",
                "Ho ho, this genius Stein$Rhas nothing he doesn't know!",
            ),
            (
                "Dr. Stein",
                "......That's what I'd like to say, but even I$Rdon't quite understand a few parts......",
            ),
            ("Dr. Stein", "Um...... well...... how to put it......"),
            ("Dr. Stein", "Mumble mumble......"),
            (
                "R'lyeh",
                "Aaah! Come on!!$RJust tell us what you do know, quickly!",
            ),
            (
                "Dr. Stein",
                "Hmm...... well, what I did figure out is that somewhere in the$Rgreat ocean that spreads out beyond the Titania World's$R'Sky Tower Island', there is a place where the Titania race lives.",
            ),
            (
                "Dr. Stein",
                "But even I couldn't pin down the exact location......",
            ),
            (
                "Marsha",
                "The great ocean...... Well, if we go, maybe we'll find out something.$RLet's just go and see!",
            ),
            ("Titus", "How reckless......"),
            (
                "Emil",
                "Isn't that fine? It's always been like this so far.",
            ),
            ("Titus", "Do you always do such haphazard things?"),
            (
                "Belial",
                "Seriously, adventurers are a real pain.$RI can't help worrying about when$Rthis party is going to fall apart......",
            ),
            (
                "Titus",
                "You're pretty much an adventurer yourself, Belial.",
            ),
            (
                "R'lyeh",
                "Now now, Belial and Titus both!$RIf you keep making such grim faces, you'll get old, you know?",
            ),
            ("Titus", "Wha-!!"),
            ("Belial", "Gh!!"),
            (
                "Dr. Stein",
                "However, to reach the destination we need to cross the great ocean.$RThat means we need a ship, but do you young ones have any leads?",
            ),
            (
                "Marsha",
                "I'll prepare a ship!♪ But how should we$Rbring it to the Titania World's Sky Tower Island......",
            ),
            (
                "Dr. Stein",
                "Oh, if you have a ship, leave it to this Stein!$RWith my old connections I'll have it carried to Sky Tower Island!",
            ),
            ("Marsha", "Thank you, Doctor!♪"),
            ("Marsha", "Let's not overthink it, let's go right away!"),
            ("Lily", "Let's go, let's go."),
            (
                "Belial",
                "Even Lily is starting to say things like this......",
            ),
            (
                "R'lyeh",
                "Oh! As expected of Lily's guardian!$RYou really do watch her closely~♪",
            ),
            (
                "Belial",
                "Sh-shut up!$RLet's hurry up and go to the Titania World's Sky Tower Island!",
            ),
        ])],
    },
    // 3. 10010410: マーシャ Marsha (11002347)
    Step {
        events: &[MARSHA_TOWER],
        beats: &[
            Say(&[(
                "Marsha",
                "Oh, <name>!$RIt seems the Doctor already carried the ship over!$RLet's set off as soon as you're ready!",
            )]),
            Ask {
                q: "Are you ready?",
                opts: &["I'm ready", "I'm not ready yet"],
                yes: &[(
                    "Marsha",
                    "Oh, you're all set already?♪$RThen hurry and get on the ship! Let's depart right away!",
                )],
                no: &[("Marsha", "Did you remember some errand? Come back soon!♪")],
            },
            Say(&[
                ("Marsha", "All right! Let's find that island, full speed!!"),
                ("Lily", "Yeah!"),
                ("Belial", "Ha, Marsha and Lily are really fired up."),
                (
                    "R'lyeh",
                    "Isn't Belial the same, though? I bet you're fidgeting inside, right?",
                ),
                ("Lily", "Hm? Is Belial having fun too?"),
                ("Belial", "Sh-shut up! Come on, let's hurry up and search!"),
                ("R'lyeh", "Search it out!♪ Search it out~♪"),
                ("R'lyeh", "We're just getting started~!!"),
                ("Lily", "Just getting started! Just getting started!"),
                (
                    "Emil",
                    "Ha ha ha...... R'lyeh and the others sure are energetic......",
                ),
                ("R'lyeh", "......Shouldn't we have found it by now?"),
                ("Belial", "......$R............"),
                ("Belial", "Is it really out there............?"),
                (
                    "Marsha",
                    "That's it, I give up!!$RHow long do we have to keep searching?!",
                ),
                (
                    "Titus",
                    "We've searched this much and still can't find it......",
                ),
                (
                    "Titus",
                    "Even so...... we've been completely surrounded by fog......",
                ),
                (
                    "Lily",
                    "My radar doesn't work either...... this fog is strange.",
                ),
                (
                    "Belial",
                    "Damn! If even Lily can't tell,$RI guess we don't even know which direction we're heading......",
                ),
                (
                    "Belial",
                    "Until the fog clears, let's be careful not to run aground!",
                ),
                ("Emil", "Everyone! The fog is clearing!"),
                ("Marsha", "Yay! Now we can resume the island search!"),
                (
                    "R'lyeh",
                    "But we don't even have a clue$Rwhere the island is......",
                ),
                (
                    "Marsha",
                    "Come on! But look!$RWhen you're looking for something, you can't find it for a while,$Rand then right when you give up a little, it suddenly turns up!",
                ),
                ("Marsha", "Yeah! Suddenly!$RAh ha ha ha ha......!"),
                ("Titus", "Marsha, your smile is twitching......"),
                ("Lily", "Hey, Belial."),
                ("Belial", "Hm? What is it?"),
                (
                    "Lily",
                    "It's still far away, but there's something to the east.$RI can't tell what yet, but it looks very big.",
                ),
                (
                    "Marsha",
                    "Could it be......$RIt actually turned up suddenly......!?",
                ),
                ("Emil", "Everyone, let's try landing!"),
                ("Marsha", "We finally made it......"),
                ("Emil", "Huh?$RThere's something over there."),
                ("R'lyeh", "Let's go take a look anyway!"),
                ("Emil", "I wonder what this device is......?"),
                (
                    "R'lyeh",
                    "Hmm...... I've never seen anything like it in our world either......$RIf even Emil doesn't know it, it must be technology unique to Titania.",
                ),
                ("Marsha", "Hey Emil! Look, look!!$RThe ceiling is moving!"),
                (
                    "Titus",
                    "Hmph...... Always making a racket about Emil, Emil......$R......What's so good about that pretty boy anyway?",
                ),
                ("Lily", "I will watch with Belial."),
                ("Belial", "Wha-...... Yeah! Right...... let's watch it!"),
                ("Lily", "Hey, Belial, this device is---"),
                ("Belial", "Wha-!? Lily!!"),
                ("Marsha", "Lily?"),
                ("Titus", "What's wrong?"),
                (
                    "Belial",
                    "Lily went near this device...... and d-disappeared!",
                ),
                ("Emil", "W-what do we do!?"),
                ("Titus", "Calm down. Let's examine the device first."),
                ("R'lyeh", "Hmm...... nothing is happening......"),
                (
                    "Belial",
                    "But just now, something definitely happened at this device---",
                ),
                (
                    "Mysterious Device",
                    "Beep...... Beep...... System error, system error......$RExecuting emergency transfer.",
                ),
                ("Marsha", "Th-the way it's acting is strange!"),
                ("Emil", "Wh-whoaaaaaaaah!"),
                ("R'lyeh", "Ugh............ W-where are we?"),
                (
                    "Emil",
                    "That was a shock~......$RIt looks like a different place from before, but where are we?",
                ),
                ("Lily", "Huh? What's wrong, everyone?"),
                ("Marsha", "Lily! Thank goodness~...... you're safe!"),
                (
                    "Belial",
                    "Lily! You scared me, vanishing like that!$RGeez! This is what happens when you touch weird things!",
                ),
                (
                    "Emil",
                    "Now now, Belial, calm down.$RLily is safe, after all.",
                ),
                (
                    "Titus",
                    "Even so, where is this?$RIs this scenery somewhere in the Titania World......?",
                ),
                (
                    "Marsha",
                    "It's your homeland, Titus, and you don't know where this is?",
                ),
                (
                    "Titus",
                    "Yeah...... I've never been to a place like this......",
                ),
                (
                    "Titus",
                    "And that huge hole in front of us...... I've never heard of$Rsuch a thing existing in the Titania World.",
                ),
                (
                    "Marsha",
                    "But it feels strange that the world has a hole like this.$RLet's get a little closer and look!",
                ),
                (
                    "Lily",
                    "Marsha, that hole is dangerous. It is better not to get close.",
                ),
                ("Marsha", "Dangerous? What do you mean?"),
                (
                    "Lily",
                    "I do not know why, but the flow of energy around that hole is distorted.$RI do not know what will happen if we get close.",
                ),
                (
                    "Emil",
                    "Hmm, as Lily says, let's not go near$Rdangerous places for now...... we don't even know where this place is......",
                ),
                (
                    "Titus",
                    "I'll go take a look ahead. We might learn something.",
                ),
                ("R'lyeh", "Hey! Don't go alone!$RWhat if we get separated!!"),
                (
                    "Emil",
                    "R-right, let's follow Titus while$Rwe look around this area!",
                ),
            ]),
        ],
    },
    // 4. 10010420: タイタス Titus (11002370)
    Step {
        events: &[TITUS],
        beats: &[Say(&[
            (
                "Emil",
                "Titus, it's dangerous to wander off on your own in an unknown place.",
            ),
            ("Titus", "............"),
            ("Marsha", "Titus, what's wrong?"),
            (
                "Titus",
                "......Impossible...... this is...... no, it can't be......",
            ),
            ("R'lyeh", "What's wrong?$RYou look even grimmer than usual?"),
            ("Titus", "Beyond here...... could it be the Acronia Plains?"),
            ("Marsha", "Huh?"),
            (
                "Emil",
                "If it's the Acronia Plains......$Rthen is this world's Acropolis City just ahead?",
            ),
            (
                "Titus",
                "Yes, if my guess is right,$Rthe Titania World's Acropolis City......$R'El Ciel' should be ahead.",
            ),
            (
                "R'lyeh",
                "So the secret that created the weakening barrier$Rmight be up ahead!",
            ),
            ("R'lyeh", "I'm getting excited! Let's hurry!"),
            ("Titania Soldier A", "Halt!!"),
            ("Titania Soldier B", "Where did you lot come from?"),
            ("Emil", "Um...... from the east, I guess?"),
            ("Titania Soldier A", "Wha-!!"),
            (
                "Titania Soldier B",
                "From the east!?$RThat's a restricted area!",
            ),
            (
                "Titania Soldier B",
                "Suspicious characters!$RWe're taking you into custody! Come this way!!",
            ),
            ("Emil", "Whaaaaaaat!!!"),
            ("Emil", "Whoa! Everyone!"),
            ("Marsha", "Hey! Where do you think you're touching!!"),
            ("Titus", "I'm Titania too! Listen to me!"),
            ("R'lyeh", "Ow ow ow!$RCan't you be a little gentler!?"),
            ("Lily", "Belial......!"),
            (
                "Titania Soldier A",
                "Wha-! They even brought a DEM along!!$RYou come over here!!!",
            ),
            ("Belial", "Gh! Lily!!"),
            ("El Ciel Soldier A", "Honestly......"),
            (
                "El Ciel Soldier B",
                "Pulling a confusing stunt like that!$RThere seem to be people of the Titania World among you, so we'll release you this time!$RDon't ever go to that land again!",
            ),
            (
                "Belial",
                "What about Lily?$RShe's the DEM who came to the Titania World with us......",
            ),
            ("El Ciel Soldier A", "That one is a DEM!"),
            (
                "El Ciel Soldier B",
                "We've heard the Dominion World was invaded!$RIt can't be helped that that race is treated differently from you!$RIf you're Dominion too, you should understand well enough!",
            ),
            (
                "R'lyeh",
                "What did you say!!$RSure, Lily is a DEM, but......",
            ),
            ("R'lyeh", "She's our companion! Give her back right now!!"),
            ("El Ciel Soldier B", "Enough! Silence, silence!!"),
            (
                "El Ciel Soldier B",
                "She was judged to be a dangerous element.$RThis is a settled decision,$Rnot something I can do anything about personally.",
            ),
            ("El Ciel Soldier B", "Give up on that DEM."),
            ("Marsha", "No way......"),
            (
                "Marsha",
                "You tell us to give up and$Rwe're supposed to just say \"Oh, okay\"? As if!$RLet us in! Let us see Lily!!",
            ),
            ("R'lyeh", "Yeah! Let us in!!"),
            ("Emil", "Marsha, R'lyeh, stop it~......"),
            (
                " ",
                "[Marsha] (and R'lyeh)$RShut up! Emil, you stay quiet!!",
            ),
            ("Emil", "Eek!"),
            (
                " ",
                "[R'lyeh] (and Marsha)$RIf it comes to this, then by force if we have to......!",
            ),
            (
                "El Ciel Soldier A",
                "If you stir up any more trouble, this time we'll$Rlock you up for real!!",
            ),
            (
                "Titus",
                "Calm down, Marsha, R'lyeh.$RViolence solves nothing. Let's back off for now.",
            ),
            ("R'lyeh", "Ugh~, but......"),
            (
                "Titus",
                "Fighting won't solve anything.$RWe need to think of a different way.",
            ),
            (
                "Marsha",
                "......You're right, let's cool our heads for a moment.$RGrandma always taught me that$Rnegotiations are done calmly.",
            ),
            (
                "Emil",
                "As expected of you, Titus!$RThanks for stopping those two!",
            ),
            ("Titus", "Hmph!$RI don't recall needing your thanks!"),
            ("Belial", "Lily......"),
            (
                "Titus",
                "Belial, don't worry.$RThe Titania race loves peace, and they won't lay a hand on Lily.",
            ),
            ("Belial", "I-I'm not worried or anything!!"),
            ("R'lyeh", "Honestly, you're so not honest♪"),
            (
                "Titus",
                "First, I want to learn the detailed situation in El Ciel.$RI've also been away from El Ciel for a while......",
            ),
            (
                "Emil",
                "Right, maybe$Rwe could even find out where Lily is!$RBut who knows El Ciel well......",
            ),
            (
                "Titus",
                "It might be good to ask$Rsomeone like an old man who's always lived in El Ciel.",
            ),
            ("Marsha", "Right, let's look around El Ciel for now!"),
        ])],
    },
    // 5. 10010430: 老人 Old Man (11002387)
    Step {
        events: &[OLD_MAN],
        beats: &[Say(&[
            (
                "Old Man",
                "Oh!$RLooking closely, aren't you the folks who$Rwere quarreling with the guards?",
            ),
            ("Marsha", "Old man, you saw us?"),
            (
                "Old Man",
                "Well, with that much commotion$RI couldn't help but watch.",
            ),
            (
                "Old Man",
                "So, why on earth were you$Rquarreling with the soldiers?",
            ),
            (
                "Marsha",
                "Yeah......$RActually, our companion got captured......",
            ),
            ("Old Man", "Hm hm, a companion was captured, you say?"),
            ("Old Man", "That's no small matter......"),
            ("R'lyeh", "Exactly!"),
            ("R'lyeh", "So what if she's a DEM!"),
            ("Old Man", "What! A DEM, you say!?"),
            (
                "Old Man",
                "Then no wonder the people here are on edge......",
            ),
            (
                "Old Man",
                "The people here will avoid anything risky$Rno matter what, you see......",
            ),
            (
                "Old Man",
                "And a DEM is the most dangerous race right now......",
            ),
            (
                "Marsha",
                "It may look that way, but Lily hasn't done anything!",
            ),
            (
                "Old Man",
                "Mm. If you say you've done nothing,$Rthen that DEM called Lily has surely done nothing......",
            ),
            ("Old Man", "It's just that we Titanians are stubborn......"),
            (
                "Old Man",
                "To be honest, it'd be a lie to say I feel much sympathy$Rfor other races.$RSorry about that......",
            ),
            (
                "Emil",
                "No......$RIt's sad, but it can't be helped for now......",
            ),
            ("Old Man", "But as for a DEM...... perhaps......?"),
            ("R'lyeh", "Do you know something? If you do, tell us!"),
            ("Belial", "Please, old man......!"),
            (
                "Old Man",
                "I can only guess, but this Lily has probably$Rbeen moved to a different place$Rfrom where you were held just now.",
            ),
            ("Emil", "What!? She was moved?"),
            (
                "Old Man",
                "For a DEM, the facility there$Rwouldn't be enough......",
            ),
            (
                "Old Man",
                "I've heard there is a place$Rwhere such beings are held.",
            ),
            ("Titus", "Elder. I am in your debt."),
            (
                "R'lyeh",
                "Do you know anything about the facility where Lily is?$REven just the rough location would do.",
            ),
            (
                "Old Man",
                "All I know is that I've heard such a facility exists,$RI don't know the exact location......",
            ),
            (
                "Old Man",
                "But no ordinary facility could possibly hold a DEM.$RThinking about it, it's only natural to assume she was moved to a$Rfacility the Titania Dragon's protection reaches.",
            ),
            (
                "Titus",
                "I see, if it's the Titania Dragon,$Rit could surely stop a DEM even if it rampaged.",
            ),
            ("Old Man", "Yes."),
            (
                "Old Man",
                "The Titania soldiers would know something about the facility.$RBut as for the Titania Dragon's whereabouts,$RI doubt they'd tell you so easily......",
            ),
            (
                "Old Man",
                "......Come to think of it, I hear that among the Titania soldiers$Rthere's one who is often hungry.$RIf you talk to him, he might tell you.",
            ),
            (
                "Emil",
                "All right, everyone!$RLet's set out to rescue Lily~!",
            ),
            ("R'lyeh", "We'll call it!!"),
            (
                "R'lyeh",
                "'Operation: While Saving Lily, Let's Get the Titania Dragon$Rto Tell Us All Kinds of Secrets'!",
            ),
            (
                "Emil",
                "R'lyeh...... the operation name is longer than my lines......",
            ),
            (
                "Belial",
                "You really are something......$RJust like last time's 'Surprise Skink Operation',$Ryour sense is as bad as ever......",
            ),
            (
                "Titus",
                "You should do something about that naming sense,$RR'lyeh......",
            ),
            ("R'lyeh", "Hey! How rude!!"),
            (
                "Marsha",
                "If only Lily were here,$Rthe mood would be so much more relaxed......",
            ),
            (
                "R'lyeh",
                "(It would be rough if this feeling kept up from now on......)",
            ),
            ("R'lyeh", "Come on, come on! Let's hurry and go save Lily!"),
        ])],
    },
    // 6. 10010440: エル・シエル兵士 El Ciel Soldier (11002420)
    Step {
        events: &[SOLDIER],
        beats: &[Say(&[
            (
                "El Ciel Soldier",
                "......Phew......$RStill a long way until the shift change......",
            ),
            (
                "El Ciel Soldier",
                "I just ate not long ago,$Rand I'm already getting hungry......",
            ),
            (
                "R'lyeh",
                "Hey, hey!$RWe want to ask about Lily, the one you kidnapped!",
            ),
            ("R'lyeh", "Where did you take her?"),
            ("El Ciel Soldier", "Hm!!$RYou're companions of that DEM!?"),
            (
                "El Ciel Soldier",
                "Don't use such an ugly word as kidnapped!$RThe DEM was judged to be dangerous,$Rso we merely isolated her!",
            ),
            ("Emil", "R'lyeh, calm down......!"),
            ("Emil", "Asking like that,$Rhe won't tell us anything~"),
            ("Marsha", "That's right, R'lyeh."),
            ("Marsha", "Leave this kind of thing to me!"),
            (
                "Marsha",
                "You said you were hungry just now,$Rhow about some \"Fluffy Meat\"?",
            ),
            (
                "Marsha",
                "I'll bring you plenty as a gift, and in return...... okay?♪",
            ),
            ("El Ciel Soldier", "Mmm...... that's tempting."),
            (
                "El Ciel Soldier",
                "But still!!$RI am a veteran with 300 years of nothing but guard duty!",
            ),
            (
                "El Ciel Soldier",
                "Don't lump me in with the kind of scoundrels$Rwhose lips loosen over a petty bribe like that!!",
            ),
            (
                "R'lyeh",
                "Of course, you are quite right.$RWe are terribly sorry.",
            ),
            (
                "R'lyeh",
                "For our many rude behaviors.$RI truly do not know how to apologize......",
            ),
            ("R'lyeh", "As things stand, my heart cannot rest!"),
            ("R'lyeh", "I know!$RPlease, do accept a gift from me!!"),
            ("El Ciel Soldier", "Hmph!"),
            (
                "El Ciel Soldier",
                "Even if I accept it,$RI will never tell you where the DEM is!!",
            ),
            ("R'lyeh", "Yes, that is quite all right."),
            (
                "R'lyeh",
                "This gift is$Rmerely a selfish request to settle my own heart.",
            ),
            (
                "R'lyeh",
                "So to ask for information in return, how could I......",
            ),
            ("El Ciel Soldier", "Hm."),
            (
                "El Ciel Soldier",
                "If you insist that much, I shall gladly accept it!",
            ),
            ("R'lyeh", "Thank you very much, Mister~♪"),
            ("Belial", "R'ly...... eh......?"),
            ("Marsha", "R'lyeh? What's gotten into you?"),
            ("Titus", "Did you hit your head somewhere just now?"),
            (
                "Emil",
                "R'lyeh, being ladylike......!?$RSomehow, that's scarier instead......",
            ),
            (
                "R'lyeh",
                "Whisper whisper$R(Shh! Everyone! I've got an idea!)",
            ),
            (
                "R'lyeh",
                "Whisper whisper whisper whisper$R(Let's mix something else into this guy's gift!)",
            ),
            ("Emil", "Whaaat!?"),
            ("Emil", "We can't do something like that~......"),
            (
                "R'lyeh",
                "We'll show him how scary it is$Rwhen you get the great R'lyeh serious!",
            ),
            (
                "R'lyeh",
                "Hee hee hee...... soaking the Fluffy Meat$Rwith an extract...... hee hee hee hee hee hee......",
            ),
            ("Belial", "It's no use...... R'lyeh is serious......"),
            (
                "Belial",
                "If it's come to this, all we can do is go along with it to the end......",
            ),
            (
                "Emil",
                "I just hope she hasn't forgotten the goal is to rescue Lily......$Rsigh~......",
            ),
            ("El Ciel Soldier", "Hm, what are you all whispering about?"),
            (
                "R'lyeh",
                "N-nothing at all, I assure you?$RO-oh ho ho ho ho......",
            ),
            (
                "R'lyeh",
                "Whisper whisper$R(Everyone! In the East Acronia Plains,$Rlet's collect 2 'Fluffy Meat' and 2 'Karafuru Mushroom'!)",
            ),
        ])],
    },
    // 7. 10010450: エル・シエル兵士 El Ciel Soldier (11002420)
    // no menu in the original: the gift is checked first and taken at the hand-over line
    Step {
        events: &[SOLDIER],
        beats: &[
            Need(&[(FLUFFY_MEAT, 2), (KARAFURU_MUSHROOM, 2)], &[]),
            Say(&[
                ("R'lyeh", "Everyone, in position?"),
                ("Emil", "I wonder if it's really okay to do this......"),
                (
                    "R'lyeh",
                    "Here you are, Mister!$RI have brought you a gift, I do!♪",
                ),
                (
                    "El Ciel Soldier",
                    "Hm??$RYour way of speaking has gotten strange, hasn't it?",
                ),
                ("R'lyeh", "Oh my?$RIs that so, I wonder?"),
                (
                    "R'lyeh",
                    "Well, never mind such things,$Rplease do enjoy the gift!♪",
                ),
                (
                    "El Ciel Soldier",
                    "Yes, I'm starving. I'll gladly dig in right away!",
                ),
            ]),
            Hand(&[(FLUFFY_MEAT, 2), (KARAFURU_MUSHROOM, 2)], &[]),
            Say(&[
                (
                    " ",
                    "Handed the 'Fluffy Meat' infused with$RKarafuru Mushroom extract to the El Ciel Soldier",
                ),
                ("El Ciel Soldier", "Munch munch munch!"),
                (
                    "El Ciel Soldier",
                    "Mmmm!!$RAs expected, \"Fluffy Meat\" is delicious!$RThe taste, plus this texture...... it's addictive!",
                ),
                ("R'lyeh", "Hee hee hee...... he took the bait!"),
                (
                    "R'lyeh",
                    "Everyone, no matter what happens from now on,$Rdon't move from where you are!$RThis is for Lily, too!",
                ),
                ("El Ciel Soldier", "Munch munch munch......"),
                ("El Ciel Soldier", "Mmgh!!"),
                (
                    "El Ciel Soldier",
                    "Somehow, for \"Fluffy Meat\" it's$Ra bit tingly......",
                ),
                (
                    "El Ciel Soldier",
                    "But once in a while, an exotic$R'Fluffy Meat' like this isn't bad.",
                ),
                ("El Ciel Soldier's Stomach", "Grrrumble......"),
                ("El Ciel Soldier", "Mmoh......!"),
                (
                    "El Ciel Soldier",
                    "Ha ha ha!$RI ate so much delicious food that$Rmy stomach is startled!",
                ),
                ("El Ciel Soldier's Stomach", "Grrrrrrumble......"),
                ("El Ciel Soldier", "Hm...... mm......?"),
                (
                    "El Ciel Soldier",
                    "I'm so startled that somehow......$Rmy stomach...... condition...... is......!!",
                ),
                ("El Ciel Soldier's Stomach", "Grrrrrrrrrrrrumble......"),
                (
                    "El Ciel Soldier",
                    "H-hmph!$RI can't leave my post over a minor upset like this!!",
                ),
                (
                    "El Ciel Soldier's Stomach",
                    "Grrrrrrrrrrrrrrrrrrrrrrrrrrrumble......",
                ),
                (
                    "El Ciel Soldier",
                    "Mmm...... not yet!! If I get over this wave!",
                ),
                (
                    "El Ciel Soldier's Stomach",
                    "Grrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrumble......",
                ),
                ("El Ciel Soldier", "Ugh......!!"),
                (
                    "El Ciel Soldier",
                    "If it were just a short trip to the toilet......",
                ),
                (
                    "El Ciel Soldier",
                    "No, no! On my...... 300 years......of guard duty......$Rpride............$RI can't...... leave this post............!!",
                ),
                (
                    "El Ciel Soldier's Stomach",
                    "Grrrumble...... rumble...... ble......",
                ),
                (
                    "El Ciel Soldier",
                    "......Phew~......! The wave has passed......",
                ),
                (
                    "El Ciel Soldier's Stomach",
                    "Grrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrumble!",
                ),
                ("El Ciel Soldier", "Gwaah!?"),
                (
                    "El Ciel Soldier",
                    "The wave! The wave is coming again......!!$RBut...... my pride...... on my......",
                ),
                (
                    "El Ciel Soldier's Stomach",
                    "Grrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrumble$Rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrumble!",
                ),
                (
                    "El Ciel Soldier",
                    "......I can't take it anymore...... the toilet......",
                ),
                (
                    "El Ciel Soldier",
                    "......Boy!$RSorry, but please move aside!",
                ),
                ("Emil", "S-sorry, mister......"),
                ("El Ciel Soldier", "Girl!$RWould you let me through?"),
                ("Marsha", "Huh?$RDid you say something just now?"),
                ("Marsha", "The sky is pretty here, isn't it?♪"),
                ("El Ciel Soldier", "......Ugh......"),
                ("El Ciel Soldier", "......Please!$RWon't you move aside?"),
                ("Titus", "I'm sorry......$RThis is for our companion......"),
                ("El Ciel Soldier", "Nnnnnngh...... you too......"),
                (
                    "El Ciel Soldier",
                    "......Dominion boy......$RYou as well......?",
                ),
                (
                    "Belial",
                    "Sorry...... if I move, the aftermath will be scary......",
                ),
                (
                    "El Ciel Soldier",
                    "Mgh...... I'm about...... at my...... limit............!",
                ),
                (
                    "El Ciel Soldier",
                    "P-please...... clear...... the way...... for...... me......",
                ),
                ("R'lyeh", "Hee hee hee♪"),
                ("R'lyeh", "Fine! I'll let you through!"),
                ("El Ciel Soldier", "Oh!!$RGirl! How kind you are!"),
                ("R'lyeh", "B-u-t♪ only if you tell us where Lily is!"),
                ("El Ciel Soldier", "Nnnnnngh......!!!$RBut...... but......!"),
                (
                    "El Ciel Soldier",
                    "......A-all right!$RN-necessity knows no law!",
                ),
                ("R'lyeh", "Huh, really!?"),
                ("R'lyeh", "Yay♪"),
                (
                    "El Ciel Soldier",
                    "The DEM girl is...... in a place far from here,$Rwhat we call the 'Isolated Domain'......!",
                ),
                ("R'lyeh", "The Isolated Domain......?"),
                ("R'lyeh", "What a grand name.$RHow do we get there?"),
                ("El Ciel Soldier", "You cross the sea......!"),
                (
                    "El Ciel Soldier",
                    "DEMs are extremely dangerous beings......$RThere was no choice but to drive her beyond the sea......!",
                ),
                (
                    "Belial",
                    "Beyond the sea......, huh?$RRescuing her is going to be a real pain......",
                ),
                (
                    "El Ciel Soldier",
                    "H-hey, girl......!$RThat's enough, isn't it...... I'm at my limit too......",
                ),
                ("R'lyeh", "Right, any more and it'd really be bad......"),
                ("R'lyeh", "Thanks for the info, Mister♪"),
                ("El Ciel Soldier", "Eeeeeeek!!"),
                (
                    "R'lyeh",
                    "Everyone, we did it!$RWe finally got out where Lily is♪",
                ),
                (
                    "Emil",
                    "The 'Isolated Domain' beyond the sea...... right?$RIf it's the sea, we should be able to go with Marsha's ship.",
                ),
                ("Marsha", "Hmm, that's true, but......"),
                ("R'lyeh", "Hm?$RWhat's wrong, Marsha."),
                (
                    "Marsha",
                    "I left my ship behind$Rat the device we were flown here from......",
                ),
                ("Marsha", "So we have to go back there once."),
                (
                    "R'lyeh",
                    "Oh, that's right!$RWe came here without knowing$Rwhere our original place even was......",
                ),
                ("Titus", "We were transferred to the east of El Ciel."),
                (
                    "Titus",
                    "Then going back to that place may tell us something.",
                ),
                (
                    "Titus",
                    "Maybe that device can take us back to where the ship is,$Rso shouldn't we go examine it once?",
                ),
                (
                    "Emil",
                    "Yeah, you're right.$RThen let's go to the place in the east where we were sent by that device!",
                ),
            ]),
        ],
    },
    // 8. 10010460: マーシャ Marsha (11004845)
    Step {
        events: &[MARSHA_OCEAN],
        beats: &[Say(&[
            ("Marsha", "Looks like you made it back safely!"),
            (
                "Titus",
                "As I thought, that device was connected to this place.",
            ),
            (
                "R'lyeh",
                "From now on, when we come from the Water Layer,$Rlet's leave the ship here.",
            ),
            (
                "R'lyeh",
                "And when we go to El Ciel,$Rwe can just use that device, right?",
            ),
            ("Emil", "Yeah, that sounds good."),
            (
                "Emil",
                "Well then, now that we've found the ship,$Rshall we head to the place the El Ciel soldier$Rtold us about!",
            ),
            (
                "Marsha",
                "All right everyone, get on board!$RLet's set off right away!",
            ),
        ])],
    },
    // 9. 10010470: Isolated Domain (no NPC: navi spot 11075000 15,7)
    // the Isolated Domain has no NPC of its own: the scene runs on the Guide to the Domain, its way in
    Step {
        events: &[GUIDE],
        beats: &[Say(&[
            ("R'lyeh", "We got in surprisingly easily, huh."),
            (
                "R'lyeh",
                "It must be thanks to our good behavior every day♪",
            ),
            (
                "Emil",
                "Hmm......$RI feel like we did something not so good on the way here......",
            ),
            ("Marsha", "Don't sweat the small stuff, Emil, let's go on♪"),
            ("Marsha", "Look, you can see a room deeper in!"),
            (
                "Belial",
                "Wait, Marsha!$RIt's better not to go ahead on your own.",
            ),
            ("Belial", "This facility...... something's off."),
            ("Emil", "Off?"),
            ("Titus", "Yes, Belial is right."),
            (
                "Titus",
                "This facility has a barrier up and has guards, and yet$Rwe got in without any trouble at all.",
            ),
            ("Titus", "It feels as if we were being guided......"),
            ("Emil", "Th-that's true, now that you mention it......"),
            (
                "R'lyeh",
                "But standing around here won't save Lily!$RIf there's a path, shouldn't we take it?",
            ),
            ("Emil", "Hmm...... true enough."),
            (
                "Emil",
                "All right, for now let's go on to the room at the back.$REveryone, be careful in case anything happens!",
            ),
            ("Emil", "..........."),
            ("Emil", "Doesn't look like there are traps......"),
            ("???", "I wouldn't do that~......"),
            ("Marsha", "Look!$RThere's someone at the back of the room!!"),
            ("Emil", "Hello.$RDo you live here?"),
            (
                "Emil",
                "I think a DEM girl was brought here recently,$Rso if you've seen her, please tell---",
            ),
            ("???", "You're Emil, right?"),
            ("Emil", "Wha-!!"),
            ("Emil", "How do you know my name......?"),
            ("???", "Ha ha, don't be so tense~."),
            (
                "???",
                "I know Emil's name because$RI heard about you from big sister Tita.",
            ),
            ("Titus", "Tita, you say!?"),
            ("Marsha", "You know Tita too!?"),
            ("???", "Yeah.$RI can't move from this place, you see......"),
            ("???", "So big sister Tita$Rtold me all sorts of stories!"),
            ("R'lyeh", "Can't move?$RWhat do you mean?"),
            ("???", "Yeah.$RI have lots of things I must protect!"),
            ("R'lyeh", "I see~, good for you, good for you♪"),
            (
                "R'lyeh",
                "Still, what are the dragons of this world even doing!$RLocking a little kid up in a room like this!",
            ),
            (
                "R'lyeh",
                "The dragon is in this facility, right?$RBig sister will give them a good talking-to and set you free!",
            ),
            ("???", "Yeah.$RThe Titania Dragon is here♪"),
            ("R'lyeh", "Really!?$RSo the old man's story was true......!"),
            (
                "R'lyeh",
                "So which room?$RI'll be right back after a quick visit!",
            ),
            ("???", "Hm?$RI said, I'm right here~."),
            (
                "R'lyeh",
                "So where is \"here\"?$RYou're the only one here......",
            ),
            ("R'lyeh", "......Hm?$R..................protect......?"),
            ("R'lyeh", ".................."),
            ("R'lyeh", "C-c-could it be..................!!!"),
            (
                "???",
                "Ha ha♪$RYour face was bright red,$Rand now it's gone completely white♪",
            ),
            ("???", "Yup!$RI'm the Titania Dragon♪"),
            ("Everyone", "Whaaaaaaaaaaaaaat!!"),
            ("Belial", "H-hey, R'lyeh!$RApologize!!"),
            ("R'lyeh", "E-eep......!"),
            (
                "Titania Dragon",
                "Ha ha, it's fine, I don't mind at all♪$RMore importantly, you were asking about the DEM girl.",
            ),
            (
                "Titania Dragon",
                "The DEM girl...... her name was Lily, right?$RActually, I'm the one who told them to capture her.",
            ),
            ("Emil", "Why did you capture Lily?"),
            ("Titania Dragon", "Because I wanted to meet you all."),
            (
                "Titania Dragon",
                "If I brought Lily here,$Ryou wouldn't be able to leave your companion behind and would come here, right?",
            ),
            (
                "Belial",
                "So we were dancing in the palm of your hand......",
            ),
            ("Marsha", "But why us......?"),
            (
                "Marsha",
                "I can't think of a reason you'd want to meet us$Rthat's worth resorting to kidnapping Lily.",
            ),
            (
                "Titania Dragon",
                "That's...... because there's a request I can only$Rask of you, who know Tita.",
            ),
            (
                "Titus",
                "Hm, a fitting choice.$RAs expected of the Titania Dragon.",
            ),
            (
                "Titania Dragon",
                "Ha ha ha......$RActually, I love big sister Tita very much.",
            ),
            (
                "Titania Dragon",
                "So if anything happens to big sister Tita, I can sense it.",
            ),
            (
                "Titania Dragon",
                "Then, one day suddenly......$Rbig sister Tita's presence changed in a strange way,$Rand I was worried.",
            ),
            (
                "Titania Dragon",
                "But recently...... that presence suddenly grew weak.",
            ),
            (
                "Titania Dragon",
                "At this rate, her very existence will be in danger......$RSo I wanted to hear your story as soon as possible,$Rand had Lily captured and brought you here.",
            ),
            ("Emil", ".................."),
            ("Marsha", "..........."),
            ("Marsha", "......Um, Tita is---!"),
            ("Emil", "Marsha!"),
            ("Emil", "......It's okay, let me tell it."),
            ("Marsha", "Emil...... all right."),
            (
                "Emil",
                "Titania Dragon......$RTita...... is...... her \"heart\" has gone empty......",
            ),
            ("Titania Dragon", "Her \"heart\"...... gone empty......?"),
            ("Emil", "Yeah......"),
            (
                "Emil",
                "Actually, I$Rdied once before, from a monster's attack......",
            ),
            (
                "Emil",
                "Tita was the one who brought me back to life then.$REven though she broke the taboo of reviving a person......",
            ),
            (
                "Emil",
                "As a result, her \"heart\" went somewhere......$RHer body alone is in Titus's room,$Rbut it's empty inside......",
            ),
            ("Titania Dragon", "I see......$RBig sister Tita......"),
            (
                "Titania Dragon",
                "So that's why her presence changed the first time......",
            ),
            (
                "Titania Dragon",
                "And recently her presence suddenly weakening$Rmust be because her \"heart\" has been away from her body for so long.",
            ),
            ("Emil", "Hey Titania Dragon,$Rcan't Tita be saved......?"),
            (
                "Titania Dragon",
                "Hmm......$RIt would be good if you could make direct contact$Rwith big sister Tita's \"heart\"......",
            ),
            (
                "Titania Dragon",
                "But big sister Tita's presence$Rcan be sensed from another dimension, not any of the worlds.",
            ),
            (
                "Titania Dragon",
                "So without a ship that can travel between dimensions...... you can't get there......",
            ),
            (
                "Belial",
                "A ship that can travel between dimensions......$RDoes such a thing really exist?",
            ),
            (
                "Titania Dragon",
                "Yes.$RIt was a very long time ago, but$Rthe Emil World, the Titania World, and the Dominion World,$Rthese three worlds were originally one.",
            ),
            (
                "Titania Dragon",
                "But a serious situation arose that forced$Rthem to split into three worlds.",
            ),
            (
                "Titania Dragon",
                "What was used to evacuate to each dimension then was$Rthe ship that can travel between dimensions...... the 'flying castle'.",
            ),
            (
                "Titania Dragon",
                "In time, the flying castles reached each of the worlds$Rand built new civilizations.",
            ),
            (
                "Titania Dragon",
                "Titania took the lessons of the mechanical civilization's mistakes$Rand built a civilization that prizes the power of magic and unified order for all.",
            ),
            (
                "Titania Dragon",
                "Emil built a civilization centered on machines that prizes freedom and solidarity.",
            ),
            (
                "Titania Dragon",
                "Dominion built a civilization that does not rely on mechanical civilization$Rand prizes individual strength.",
            ),
            (
                "Titania Dragon",
                "And after a long span of years, it connects to the present.",
            ),
            (
                "Emil",
                "I see......$RIt's such a huge story that I can't picture it......",
            ),
            ("Emil", "Where is that \"flying castle\"?"),
            ("Titania Dragon", "Even I don't know that much...... sorry."),
            (
                "Titania Dragon",
                "If there's some place where the knowledge of all the worlds$Ris gathered, there might at least be a clue left......",
            ),
            ("Titus", "A place where knowledge is gathered......"),
            ("Marsha", "Hmm, knowledge............ knowledge............"),
            (
                "Marsha",
                "Oh, speaking of knowledge, there's Northern City in the north of the Emil World!",
            ),
            ("Titus", "Northern? The one in the northern country?"),
            (
                "Marsha",
                "Yes, Northern is a town that gathered the cream of knowledge$Rand developed a culture of magic.",
            ),
            (
                "Marsha",
                "I bet the knowledge of all the worlds is gathered there too!",
            ),
            (
                "Emil",
                "All right, then let's go to Northern and gather information!",
            ),
            ("Belial", "Wait a moment."),
            (
                "Belial",
                "Hey, Titania Dragon,$Rcould you give Lily back soon?",
            ),
            (
                "Belial",
                "We came to you like this.$RYou have no more business with her, right?",
            ),
            (
                "Titania Dragon",
                "Hmm............ I'd like to talk with Lily a little more.",
            ),
            (
                "Titania Dragon",
                "She's Emil's friend and the rest of you, right?$RI'm really curious whether the race called DEM$Rcan truly become close with people of other races......",
            ),
            (
                "Titania Dragon",
                "I haven't done anything painful to her so far,$Rand I won't from now on...... is that not okay?",
            ),
            (
                "Belial",
                "..................$R......Well, if that's the case, I don't mind......",
            ),
            ("Titania Dragon", "Yay! Thank you♪"),
            (
                "Marsha",
                "Then, for now we'll leave Lily$Rwith Titania Dragon......",
            ),
            (
                "Marsha",
                "Let's go to Northern City right away$Rand look for 'the place where knowledge is gathered'!",
            ),
        ])],
    },
    // 10. 10010480: マーシャ Marsha (11004846)
    Step {
        events: &[MARSHA_SKY],
        beats: &[
            Say(&[
                (
                    "Marsha",
                    "Hey, <name>.$RYou're heading to Northern City now, right?",
                ),
                (
                    "Marsha",
                    "I'm the one who brought it up, but$RNorthern City is really far from here.",
                ),
                (
                    "Marsha",
                    "My flying garden would get us there fast,$Rso why not go together?",
                ),
            ]),
            Ask {
                q: "What will you do?",
                opts: &["Go to Northern", "Don't go to Northern"],
                yes: &[("Marsha", "Got it.$RThen let's go!")],
                no: &[(
                    "Marsha",
                    "Oh, really?$RI'll wait here,$Rso call me when you're ready to go to Northern.",
                )],
            },
        ],
    },
    // 11. 10010490: イライラする男 Irritated Man (11002480)
    Step {
        events: &[IRRITATED_MAN],
        beats: &[Say(&[
            ("Emil", "What a huge number of books!"),
            (
                "Marsha",
                "With this many books,$Rthere's bound to be a book about the flying castle somewhere!",
            ),
            (
                "Titus",
                "It would probably take an enormous amount of time$Rto find it, though......",
            ),
            (
                "Irritated Man",
                "Aaargh! It's making me more irritated!!$RWhat am I gonna do with this book......",
            ),
            ("R'lyeh", "What's all the noise about?"),
            ("Emil", "What's wrong?"),
            ("Irritated Man", "Hm?"),
            (
                "Irritated Man",
                "Oh, I heard there were tons of books here,$Rso I came thinking there'd be some fun manga sleeping in them!",
            ),
            (
                "Irritated Man",
                "But when I actually got here, every book is nothing but text!$RAnd it's written in letters I can't even read......",
            ),
            (
                "Irritated Man",
                "But I couldn't give up, so I kept searching,$Rand I ran into this book with a big flying garden drawn in it!",
            ),
            (
                "Irritated Man",
                "So I figured it might be a little better than the other books$Rand started reading it, but I can't make heads or tails of it!",
            ),
            (
                "Irritated Man",
                "Since it has such weird pictures in it,$RI just couldn't give up on it,$Rbut I've reached my limit!!",
            ),
            (
                "Irritated Man",
                "I don't know where it came from,$Rbut I'm putting it back on the shelf!",
            ),
            ("Titus", "A big flying garden?$RCould it be......"),
            ("Titus", "Could you lend me that book for a moment?"),
            ("Irritated Man", "S-sure......"),
            (
                "Irritated Man",
                "Oh, then do whatever you like with this book now♪$RWhen you're done reading it, you put it back for me!",
            ),
            ("Emil", "Yeah, got it.$RThank you."),
            ("Titus", "......"),
            ("Titus", "............"),
            ("Titus", "......................I see."),
            ("Titus", "Hmm."),
            (
                "Titus",
                "I skipped around,$Rbut I've understood some of the contents.",
            ),
            ("R'lyeh", "As expected of Titus♪$RYou're so smart!"),
            (
                "Titus",
                "With the education of a Titania,$Ra book like this can somehow be read.",
            ),
            ("R'lyeh", "Yeah, yeah."),
            ("R'lyeh", "So, what did it say?"),
            ("Titus", "Er......"),
            ("Titus", "The middle world......"),
            ("Titus", "The southern land......"),
            ("Titus", "Crisis...... descending on this land......"),
            (
                "Emil",
                "Hmm......$RThe middle world, that must mean the Emil world?$RAnd the south would be the Iron South side.",
            ),
            (
                "Emil",
                "But if there were something like that,$RI'd expect to hear rumors about it......",
            ),
            ("Emil", "Does that mean nobody has laid eyes on it yet?"),
            (
                "Emil",
                "It sounds like a really old story, so maybe it's underground......?",
            ),
            (
                "Marsha",
                "But even if you said a flying castle was buried in Iron South,$Rit might not be that strange.",
            ),
            (
                "Marsha",
                "Iron City in Iron South$Ris a town where machine technology is more developed$Rcompared to other regions.",
            ),
            ("Emil", "I see!"),
            (
                "Emil",
                "Then maybe we should ask someone in Iron City$Rwho knows a lot about machines!",
            ),
            (
                "Marsha",
                "Yeah.$RIron City has the \"Iron South Great Factory.\"$RLet's go ask the president there♪",
            ),
            (
                "R'lyeh",
                "All right, then Team R'lyeh,$Rheads out for Iron City!",
            ),
        ])],
    },
    // 12. 10010500: 大工場社長 (the great factory president) (11000557)
    Step {
        events: &[PRESIDENT],
        beats: &[Say(&[
            (
                "Great Factory President",
                "Well now, what is it, young man?$RDo you need something from me?",
            ),
            (
                "Marsha",
                "We'd like to ask you something.$RWe're looking for a ship that can travel between dimensions,$Rwhich is buried underground in Iron South.$RDo you know anything about it?",
            ),
            (
                "Marsha",
                "It seems it was once called a \"flying castle\"......",
            ),
            (
                "Great Factory President",
                "A flying castle......?$RSorry, but I've never heard of it.",
            ),
            ("Emil", "I see......"),
            ("Emil", "Sorry to bother you. Thank you."),
            (
                "Great Factory President",
                "......Wait, though,$Rspeaking of underground in Iron South......",
            ),
            ("R'lyeh", "Does it ring a bell!?"),
            (
                "Great Factory President",
                "Well, the words \"underground in Iron South\" just reminded me of something......",
            ),
            (
                "Great Factory President",
                "Do you know the South Dungeon in this town?$ROn its third basement floor, there's a man who keeps digging a hole.",
            ),
            (
                "Great Factory President",
                "Though it's an extremely dangerous place, this man digs holes unnoticed,$Rand we call him the \"Sweaty Tatarabe.\"",
            ),
            (
                "Great Factory President",
                "I don't know why he keeps digging$Rdeeper into the South Dungeon's underground, but......",
            ),
            (
                "Great Factory President",
                "he might know something$Rabout what's buried down there.",
            ),
            ("Great Factory President", "Why not go meet him once?"),
            ("Emil", "Understood. Thank you very much!"),
            (
                "Marsha",
                "All right, then$Rlet's go meet the \"Sweaty Tatarabe\"$Ron the South Dungeon's third basement floor!",
            ),
        ])],
    },
    // 13. 10010510: 汗だくのタタラベ Sweaty Tatarabe (11001990)
    Step {
        events: &[TATARABE],
        beats: &[
            Say(&[
                ("Sweaty Tatarabe", "Ugh......!!$RNo good...... *sigh*......"),
                ("Emil", "Are you the Sweaty Tatarabe......?"),
                ("Sweaty Tatarabe", "Sweaty Tatarabe?"),
                (
                    "Sweaty Tatarabe",
                    "Sure, I'm a Tatarabe who digs until I'm sweaty,$Rbut sweat comes out on its own!",
                ),
                (
                    "Sweaty Tatarabe",
                    "So, did you come all this way for something?",
                ),
                (
                    "Emil",
                    "We're looking for the \"flying castle\"$Rsaid to be underground in Iron South.",
                ),
                (
                    "Emil",
                    "We thought a Tatarabe who keeps digging in the South Dungeon$Rmight know something.",
                ),
                ("Sweaty Tatarabe", "A flying castle......?"),
                (
                    "Sweaty Tatarabe",
                    "What's that?$RI've never heard of anything like that being buried here.",
                ),
                (
                    "Belial",
                    "Then why are you digging here?$RThere are monsters wandering around, it's dangerous.",
                ),
                (
                    "Sweaty Tatarabe",
                    "The reason I'm digging here$Ris that I think there's a huge treasure$Rdown below.",
                ),
                ("R'lyeh", "Treasure!?"),
                ("R'lyeh", "Hey, hey, what kind of treasure is it?"),
                (
                    "Sweaty Tatarabe",
                    "No idea!$RWe'll find out once it shows up!",
                ),
                ("Marsha", "Y-you're digging with no basis at all......"),
                ("Sweaty Tatarabe", "But take a look."),
                (
                    "Sweaty Tatarabe",
                    "Only a little bit is sticking out,$Rbut if my gut isn't wrong,$RI think this is the prow of a ship.",
                ),
                (
                    "Sweaty Tatarabe",
                    "A ship in a place like this, mind you?$RDon't you want to see the whole thing?",
                ),
                ("Emil", "W-well, I do kind of want to see it, but......"),
                ("Sweaty Tatarabe", "Right? Right!!"),
                (
                    "Sweaty Tatarabe",
                    "But the bedrock is too hard,$Rand even my prized hammer can't do anything about it......",
                ),
                (
                    "Sweaty Tatarabe",
                    "It looks like the only way is to use \"Black Gunpowder\"$Rto blast the bedrock with a bang.",
                ),
                (
                    "Sweaty Tatarabe",
                    "Meeting you here must be fate.$RSorry to ask, but could you collect \"Black Gunpowder\"$Rfor me in my place!",
                ),
                (
                    "Sweaty Tatarabe",
                    "With bedrock this hard......$Rabout 10 Black Gunpowder should do it.",
                ),
                (
                    "Sweaty Tatarabe",
                    "You can also buy Black Gunpowder at the Great Factory reception,$Rso sorry, but could you bring me about 10?",
                ),
            ]),
            Ask {
                q: "Black Gunpowder",
                opts: &["Go prepare it"],
                yes: &[
                    ("Emil", "Okay, since we're here, let's help him out."),
                    (
                        "Marsha",
                        "As for Black Gunpowder, the \"Kankan\" on the Iron South Highway$Rand in the South Dungeon carry it too.",
                    ),
                    (
                        "Marsha",
                        "Buying it at the factory is fine,$Rbut if you don't want to waste money, let's go defeat some \"Kankan.\"",
                    ),
                    ("Belial", "Either way, shall we go up to the surface first?"),
                    ("Marsha", "Right, let's go outside once."),
                    ("Emil", "Yeah."),
                    ("Emil", "Then, Mr. Tatarabe, we'll be back."),
                    ("Sweaty Tatarabe", "Yeah!$RI'm counting on you!"),
                ],
                no: &[],
            },
        ],
    },
    // 14. 10010520: エミル Emil (11004847)
    Step {
        events: &[EMIL_FACTORY],
        beats: &[
            Say(&[(
                "Emil",
                "Have you collected the Black Gunpowder?$RIf you have, let's head to the South Dungeon together.",
            )]),
            Ask {
                q: "Did you collect the Black Gunpowder?",
                opts: &["Head to South Dungeon B3F", "Don't deliver yet"],
                yes: &[],
                no: &[("Emil", "Really?$RLet's deliver it soon.")],
            },
            Hand(
                &[(BLACK_GUNPOWDER, 10)],
                &[
                    (
                        "Emil",
                        "Huh?$RIt looks like you haven't collected 10 \"Black Gunpowder\" yet.",
                    ),
                    ("Emil", "Talk to me again once you have 10 ready."),
                ],
            ),
            Say(&[
                (
                    "Emil",
                    "All right, then let's gather everyone$Rand go to the Tatarabe!",
                ),
                ("Emil", "We brought the Black Gunpowder!"),
                ("Sweaty Tatarabe", "Oh, you brought it!"),
                (
                    " ",
                    "Handed 10 \"Black Gunpowder\"$Rto the Sweaty Tatarabe.",
                ),
                (
                    "Sweaty Tatarabe",
                    "Then I'll set this up right here...... there!",
                ),
                ("Marsha", "I-it's kind of exciting......!"),
                ("Sweaty Tatarabe", "Okay, setup complete."),
                (
                    "Sweaty Tatarabe",
                    "It's going to be a bit flashy, so you be careful too!",
                ),
                ("Sweaty Tatarabe", "Then...... here we go!"),
                ("Emil", "Waaah!!"),
                ("Sweaty Tatarabe", "Nuooooooh!"),
                ("Titus", "Th-this is...... surely not!!!"),
                (
                    "Sweaty Tatarabe",
                    "Whew...... I've been down in this cave quite a while,$Rbut this is the biggest catch I've ever seen......!",
                ),
                (
                    "Sweaty Tatarabe",
                    "Anyway, thanks to you, we dug it up!$RYou're free to use this ship however you like!",
                ),
                (
                    "Sweaty Tatarabe",
                    "But something this huge is beyond me,$Rso I'll ask the Great Factory president$Rto have it hoisted up.",
                ),
                ("Sweaty Tatarabe", "Seriously, thank you so much!"),
                ("Marsha", "Titus, surely this is......"),
                (
                    "Titus",
                    "Yes. Let's go to the factory once$Rand look at it after it's been hoisted up.",
                ),
            ]),
        ],
    },
    // 15. 10010530: 大工場社長 (the great factory president) (11000557)
    Step {
        events: &[PRESIDENT],
        beats: &[Say(&[
            (
                "Great Factory President",
                "Oh, it's you!$RI heard all about it from the Tatarabe!",
            ),
            (
                "Great Factory President",
                "We hoisted it up right away.$RWhat a huge catch!",
            ),
            (
                "Great Factory President",
                "I took the liberty of examining it,$Rand it seems to be that ship you mentioned$Rthat can travel between dimensions.",
            ),
            ("Emil", "So this is the \"flying castle\"!"),
            ("Titus", "Now we can go retrieve Tita's \"heart\"......!"),
            ("Titus", "All right, let's board at once!"),
            ("Great Factory President", "Whoa, hold on."),
            (
                "Great Factory President",
                "This ship that can travel between dimensions,$Rit doesn't look damaged on the outside, so it seems like it would run,$Rbut the all-important engine is broken,$Rso we can't make it move......",
            ),
            ("Titus", "W-what!?"),
            ("Titus", "Can't you fix it somehow!!"),
            ("Great Factory President", "S-sorry......"),
            (
                "Great Factory President",
                "It uses old parts,$Rand it's hard to repair with what we have here......",
            ),
            ("Emil", "We finally got the flying castle......"),
            ("Belial", "............"),
            ("Belial", "Hey, isn't it a bit early$Rto be so pessimistic?"),
            ("Titus", "What?$RAre you saying there's a way?"),
            (
                "Belial",
                "There's a researcher at West Fort$Rwho has kept up research on DEMs.",
            ),
            ("R'lyeh", "Oh...... you mean Snub!!"),
            (
                "Belial",
                "Yeah.$RSnub knows a lot about DEM engine units too,$Rso he might be able to fix this flying castle's engine as well.",
            ),
            ("Emil", "R-really!?"),
            (
                "Titus",
                "All right, let's go see \"Snub\"$Rat West Fort right now!",
            ),
        ])],
    },
    // 16. 10010540: スナブ Snub (11002233)
    Step {
        events: &[SNUB],
        beats: &[Say(&[
            (
                "Snub",
                "Oh, if it isn't Belial!$RAnd even the hero of the decisive battle against the DEM is with you,$Rwhat brings you here?",
            ),
            (
                "Belial",
                "Yeah, it's been a while, Snub.$RWe came to ask you something in your area of expertise.$RActually――――",
            ),
            (" ", "Belial told Snub about the flying castle."),
            (
                "Snub",
                "The engine of a ship that can travel between dimensions!?",
            ),
            ("Snub", "That's an intriguing story......"),
            (
                "Snub",
                "Though I have no idea about it,$Rso let's call Dr. Stein over too.",
            ),
            ("Dr. Stein", "What is it?$RCalling me over so suddenly."),
            ("Snub", "Dr. Stein, actually―――"),
            (" ", "Snub told Dr. Stein about the flying castle."),
            (
                "Dr. Stein",
                "What did you say!?$RA ship capable of dimensional travel!",
            ),
            ("Dr. Stein", "And you want to$Rrepair its engine!?"),
            ("Dr. Stein", "Hmm......"),
            ("Dr. Stein", "......$R............"),
            ("Dr. Stein", "......................Oh!"),
            (
                "Dr. Stein",
                "Now that you mention it, long ago,$Rwhen I was still young and full of vigor,$RI think I saw that engine!",
            ),
            (
                "Dr. Stein",
                "But can it still be made today?$RWould you lend me your wisdom a little?",
            ),
            ("Snub", "What is it?"),
            ("Dr. Stein", "That thing goes like this, you see......"),
            ("Snub", "Uh-huh."),
            (
                "Dr. Stein",
                "And that part is made to release energy$Rwith a bang, you see!",
            ),
            ("Snub", "Uh-huh, uh-huh."),
            (
                " ",
                "Dr. Stein and Snub kept talking,$Rleaving Emil and the others behind.",
            ),
            ("Dr. Stein", "Hmm!$RThat's about it!"),
            ("Snub", "The materials we seem to need are all laid out."),
            (
                "Snub",
                "Sorry, sorry, we kept you waiting.$RFor now, please bring us$Rtwo each of the \"Power Unit\" and \"Heat Exhaust Unit,\"$Rand one \"Broken Flight Unit.\"",
            ),
            (
                "Dr. Stein",
                "The remaining materials,$RI'll manage with what's in my lab$Rand Snub's customization room!",
            ),
            (
                "Emil",
                "Y-yeah, I get that, but......$RWhere can we get those parts?",
            ),
            (
                "Snub",
                "The \"Broken Flight Unit\"$Ris mounted on the DEM-Flugel.$RYou might be able to get it by defeating it.",
            ),
            (
                "Snub",
                "The \"Power Unit\"$Ris mounted on the DEM-Velvein.$RYou might be able to get it by defeating it,$Rbut it's quite tough, so be careful.",
            ),
            (
                "Snub",
                "The \"Heat Exhaust Unit\"$Ris a part mounted on the DEM-Elephant.$RYou might be able to get it by defeating it,$Rbut unlike other DEMs it's far stronger,$Rso take care when you challenge it.",
            ),
            (
                "Belial",
                "I see...... those guys,$Rthere were swarms of them past the Gunkanjima Tunnel$Rwe used in the earlier operation......$Rin the Acropolis underground.",
            ),
            (
                "Emil",
                "Okay, then let's go to the Acropolis underground$Rthrough the Gunkanjima underground tunnel!",
            ),
        ])],
    },
    // 17. 10010550: スナブ Snub (11002233)
    // no menu in the original; the "Engine Unit" line is left out, the code gives no such item
    Step {
        events: &[SNUB],
        beats: &[
            Need(
                &[
                    (POWER_UNIT, 2),
                    (HEAT_EXHAUST_UNIT, 2),
                    (BROKEN_FLIGHT_UNIT, 1),
                ],
                &[],
            ),
            Say(&[
                (
                    "Snub",
                    "Oh!?$RDid you bring what I asked for?$RLet's go to the room.",
                ),
                ("R'lyeh", "Doctor!$RWe brought what you asked for♪"),
                ("Dr. Stein", "Oh!$RYou're back!!"),
                ("Dr. Stein", "Then let's begin work, Snub!"),
                ("Snub", "Understood."),
            ]),
            Hand(
                &[
                    (POWER_UNIT, 2),
                    (HEAT_EXHAUST_UNIT, 2),
                    (BROKEN_FLIGHT_UNIT, 1),
                ],
                &[],
            ),
            Say(&[
                (
                    " ",
                    "Handed 2 \"Power Unit,\"$R2 \"Heat Exhaust Unit,\"$Rand 1 \"Broken Flight Unit\"$Rto Dr. Stein.",
                ),
                ("Dr. Stein", "......"),
                ("Dr. Stein", "............"),
                ("Dr. Stein", "Hmm...... this is troublesome."),
                ("Belial", "What's wrong?"),
                (
                    "Snub",
                    "Well, the unit's power supply isn't working properly.$RThe theory shouldn't be wrong, though......",
                ),
                ("???", "What are you doing?"),
                ("Belial", "Lux!"),
                ("Lux", "You're building quite an outdated engine unit."),
                (
                    "Lux",
                    "The circuit you're using$Ris not suited to that unit's version.",
                ),
                ("Snub", "I see!"),
                ("Snub", "So this circuit$Rwasn't compatible with the unit!"),
                ("Dr. Stein", "You still have a long way to go, Snub."),
                ("Snub", "You didn't notice either, Doctor!"),
                ("Lux", "Use this circuit.$RIt should work."),
                ("Snub", "Oh!$RThat's a big help!"),
                ("Snub", "I'll work with this circuit right away."),
                (
                    "Dr. Stein",
                    "Phew......$RAt my age, it really gets to my back......",
                ),
                (
                    "Dr. Stein",
                    "But what you wanted is perfect!!$RAfter all, two geniuses made it!!",
                ),
                ("R'lyeh", "Ahaha, that's right♪$RAmazing, amazing♪"),
                ("R'lyeh", "(Though in the end Lux was the one who helped.)"),
                (
                    "Dr. Stein",
                    "Here, the \"Engine Unit\"$Ryou wanted!$RTake it!",
                ),
                (
                    "Titus",
                    "I recall the flying castle's book saying$Rit floats automatically,$Rbut can this \"Engine Unit\" alone also make it float?",
                ),
                (
                    "Snub",
                    "Hm?$RAn engine unit is the power that drives machines,$Rso the engine itself has no function to make things float, you know?",
                ),
                ("R'lyeh", "What!?$RThis one thing can't make it float!?"),
                ("R'lyeh", "Hmm......$RThis is a problem......"),
                (
                    "Titus",
                    "Come to think of it, \"El Ciel\"$Ris built so that the whole town floats.",
                ),
                (
                    "Marsha",
                    "Someone who knows the Titania world well$Rmight know something!",
                ),
                ("Marsha", "Titus, do you know anyone?"),
                ("Titus", "............"),
                ("Titus", "No, no one in particular......"),
                (
                    "Titus",
                    "But the Titania Dragon, who has watched over the Titania world all this time,$Rmight know something.",
                ),
                ("Emil", "Right!$RAll right, let's go to the Titania Dragon!"),
                (
                    "Emil",
                    "Thanks, Lux, too!$RThanks to you the engine unit is finished!",
                ),
                ("Lux", "It was incidental, nothing more."),
                (
                    "Lux",
                    "......By the way, ever since you came back to the Dominion world,$RI haven't seen Lily at all...... what happened to her?",
                ),
                ("Emil", "Oh, Lily is――――"),
                (" ", "Told him that Lily is with the Titania Dragon."),
                (
                    "Lux",
                    "I see.$R......You dared to plot something like kidnapping Lily.",
                ),
                (
                    "Emil",
                    "W-well, it was more of a misunderstanding or something,$Rkind of......",
                ),
                (
                    "Lux",
                    "You're going to the Titania Dragon now, right?$RI'll come along.",
                ),
                ("Emil", "Whaaat!?"),
                (
                    "Lux",
                    "You said it was a misunderstanding,$Rbut you still haven't seen Lily afterward, have you?",
                ),
                (
                    "Lux",
                    "I'll accompany you until I can confirm Lily is safe.",
                ),
                ("Emil", "O-okay, got it.$RLet's go together, Lux."),
                (
                    "R'lyeh",
                    "Hey, you said \"ever since you came back to the Dominion world,\"$Rbut were you watching us from then on?",
                ),
                (
                    "Lux",
                    "............$R......I just happened to see you......",
                ),
                ("R'lyeh", "Really now~?"),
                (
                    "R'lyeh",
                    "Hehehe♪$RMaybe you were worried about Lily and couldn't stop thinking about her?",
                ),
                (
                    "Belial",
                    "R'lyeh, that's enough......$RI'm afraid of what comes after......",
                ),
                ("R'lyeh", "Yeah, yeah♪"),
                ("Lux", "Hmph......"),
            ]),
        ],
    },
    // 18. 10010560: Isolated Domain room (no NPC: navi spot 11075000 15,7)
    // the Isolated Domain has no NPC of its own: the scene runs on the Guide to the Domain, its way in
    Step {
        events: &[GUIDE],
        beats: &[Say(&[
            (
                "Titania Dragon",
                "Oh...... welcome back!$RDid you get the flying castle?",
            ),
            ("Emil", "Well, about that......"),
            (" ", "Emil told the Titania Dragon about the flying castle."),
            ("Titania Dragon", "Wow...... it's almost finished!"),
            ("Titania Dragon", "But buoyancy, huh...... hmm......"),
            ("Marsha", "See, El Ciel floats in the sky too, right?"),
            (
                "Marsha",
                "We thought you, who manage such an amazing world,$Rmight know something, so we came back.",
            ),
            ("Titania Dragon", "Buoyancy...... buoyancy......"),
            ("Titania Dragon", "Oh, maybe I can use that!"),
            ("Titania Dragon", "Sorry, I'll go get it, so wait here!"),
            ("Titania Dragon", "Um......"),
            (
                "Titania Dragon",
                "Not this one......$RNot this one either......$RDid I not put it in here?",
            ),
            (
                "Titania Dragon",
                "......$R............$R......................",
            ),
            ("Titania Dragon", "Oh!$RFound it! Found it!"),
            (
                "Titania Dragon",
                "Thanks for waiting♪$RHere, you can have this!",
            ),
            ("Emil", "What is this?"),
            (
                "Titania Dragon",
                "This is called a \"Flight Stone.\"$RWell, it's just a fragment of one, though.$REl Ciel floats on a \"Flight Stone\"$Rmuch bigger than this.",
            ),
            (
                "Titania Dragon",
                "For something the size of a flying castle,$RI think even this fragment can make it float enough♪",
            ),
            ("Emil", "Such an amazing stone......"),
            ("Emil", "Thank you!$RTitania Dragon!"),
            ("Marsha", "All right, let's go back to Iron City♪"),
            ("Lux", "Wait."),
            ("Titania Dragon", "What is it, Lux?"),
            ("Lux", "Hm?$RWhy do you know my name......"),
            (
                "Titania Dragon",
                "A DEM coming here$Rmust be an acquaintance of Emil and the others, like Lily, right?",
            ),
            ("Titania Dragon", "I heard lots about you from Lily."),
            ("Lux", "Lily talked about me...... what on earth......"),
            (
                "Lux",
                "......No, never mind that for now.$RMore importantly, it seems you've held Lily for a long time.$RI want to confirm she's safe, so bring her here.",
            ),
            ("Titania Dragon", "Oh!$RThat's right!"),
            ("Titania Dragon", "It was fun chatting a lot after so long♪"),
            ("Titania Dragon", "I'll bring her, so wait a moment."),
            ("Marsha", "Ah!!$RLily!!"),
            ("Lily", "Oh!$RMarsha?"),
            (
                "Lily",
                "What have you been doing all this time?$RI made it to the Titania world properly,$Rand you got separated from me at the town entrance.$RHonestly!!",
            ),
            (
                "Emil",
                "In Lily's mind, it seems we're the ones$Rwho caused trouble......",
            ),
            ("Lux", "Lily......"),
            (
                "Lily",
                "Hm?$RWhy is Lux here too?$RDid you finally come to join Belial and the others?",
            ),
            ("R'lyeh", "Heh heh♪"),
            (
                "R'lyeh",
                "Lux went out of his way to watch us$Rto confirm Lily's safety,$Rand ended up following us all the way here, you know?",
            ),
            ("Lux", "Wha......!"),
            ("Lily", "I see......"),
            ("Lily", "............"),
            ("Lily", "Lux......"),
            ("Lily", "I thank you."),
            ("Belial", "Why are you so arrogant about it......"),
            (
                "Lily",
                "Hm?$RI only used words to convey gratitude, though?",
            ),
            ("Marsha", "Ahaha......"),
            (
                "Marsha",
                "Lily, at a time like this,$Ryou can just say \"thank you.\"",
            ),
            ("Lily", "Is that so?$RHow bothersome."),
            ("Lily", "............"),
            ("Lily", "Lux, thank you."),
            (
                "Lux",
                "Hmph, if you disappeared, Mother would be sad......$RThat's all!",
            ),
            ("R'lyeh", "Haaah, men really aren't honest, are they."),
            ("Belial", "Why are you looking at me......"),
            ("Titania Dragon", "Um......"),
            ("Emil", "What's wrong, Titania Dragon?"),
            ("Titania Dragon", "Well, um......"),
            ("Titania Dragon", "............"),
            (
                "Titania Dragon",
                "Doing something like capturing Lily$Rwithout explaining anything......",
            ),
            ("Titania Dragon", "............I'm sorry for startling you!"),
            (
                "Belial",
                "In Lily's mind it seems$Rwe're the ones who came back......",
            ),
            ("Belial", "Well, she came back safe, so let's call it good."),
            ("Emil", "For a while I wondered what would happen♪"),
            (
                "Titania Dragon",
                "I'll be watching over everyone from here.",
            ),
            (
                "Titania Dragon",
                "And,$Rwhen Big Sister Tita comes back,$RI'd be happy if you all came to see me again♪",
            ),
            ("Emil", "Yeah, we'll come again when Tita is back!"),
            (
                "R'lyeh",
                "Then, this time for real......$Rwe're going to the Iron City Great Factory$Rto install the Flight Stone fragment!",
            ),
        ])],
    },
    // 19. 10010570: マーシャ Marsha (11004846)
    Step {
        events: &[MARSHA_SKY],
        beats: &[
            Say(&[
                (
                    "Marsha",
                    "Hey, <name>.$RYou're heading to Iron City now, right?",
                ),
                (
                    "Marsha",
                    "That's quite far too,$Rso why not go together in my flying garden?",
                ),
            ]),
            Ask {
                q: "What will you do?",
                opts: &["Go to Iron City", "Don't go to Iron City"],
                yes: &[("Marsha", "Got it.$RThen let's go!")],
                no: &[(
                    "Marsha",
                    "Oh, really?$RI'll wait here,$Rso call me when you're ready to go to Iron City.",
                )],
            },
        ],
    },
    // 20. 10010580: 大工場社長 (the great factory president) (11000557)
    Step {
        events: &[PRESIDENT],
        beats: &[
            Say(&[
                ("Great Factory President", "Oh, it's you."),
                ("Great Factory President", "So, is the engine unit fixed?"),
                ("Emil", "Yeah, the engine unit is fixed♪"),
                (
                    "Emil",
                    "But it seems this alone won't make it float,$Rso we need to use this \"Flight Stone Fragment.\"",
                ),
                ("Great Factory President", "Oh, I see."),
                (
                    "Great Factory President",
                    "Understood,$Rthen let's start the installation work right away!",
                ),
                ("Emil", "Yeah, please do!"),
                ("Emil", "So this is our flying castle's cockpit~♪"),
                (
                    "Marsha",
                    "The engine unit and the Flight Stone fragment$Rhave both been installed,$Rso this flying castle should run now♪",
                ),
                ("Emil", "Let's set off to find Tita right away!!"),
                ("Marsha", "Kyaaaaaa!!"),
                ("R'lyeh", "What's wrong?$RWhat happened!?"),
                ("Emil", "Waaaaah!!$RWhat's going on!?"),
                (
                    "Belial",
                    "Look!$RThe engine unit's energy$Ris draining away fast!",
                ),
                ("Emil", "Y-y-you're right!!$RW-w-what do we do......"),
                ("Emil", "At this rate,$Rthe engine will break~......!"),
                (
                    "Lux",
                    "Breaking is the least of the problem.$REnergy is flowing backward from this engine right now.",
                ),
                (
                    "Lux",
                    "If this continues...... this flying castle will explode.",
                ),
                ("Emil", "W-w-wha-what!!"),
                ("Marsha", "How can you stay so calm!?"),
                ("Lily", "L-Lux...... what should we do?"),
                ("Lux", "......"),
                (
                    "Lux",
                    "......It's all right, Lily.$RI'll do something about it.",
                ),
                ("Lux", "You all...... look after Lily."),
                ("R'lyeh", "Lux...... what on earth is he planning......?"),
                ("Lily", "......"),
                (
                    "Lily",
                    "<name>,$RI have a bad feeling about this......$RCould you go check on Lux?",
                ),
            ]),
            Ask {
                q: "What will you do?",
                opts: &["Go see Lux"],
                yes: &[
                    ("Emil", "Right, maybe$Rhe could use some help......"),
                    ("Emil", "<name>, I'm counting on you!"),
                ],
                no: &[],
            },
            Say(&[
                (
                    "Lux",
                    "So this is the room in charge of the power system......",
                ),
                ("Lux", "Hm?$RYou came too, <name>?"),
            ]),
            Ask {
                q: "To Lux",
                opts: &["I came to help"],
                yes: &[
                    ("Lux", "I see......$RBut there's nothing you can―――"),
                    (
                        "Marsha",
                        "I-it shook again!$RLux, can't you do something yet!?",
                    ),
                    ("Lux", "What selfish people.$RWait a moment."),
                    (
                        "Lux",
                        "......<name>.$RFrom now on, I will probably shut down.",
                    ),
                    (
                        "Lux",
                        "When that happens, I leave the disposal of this body to you.",
                    ),
                    ("Lily", "Lux...... what are you......?"),
                    ("Lux", "............"),
                    ("Lux", "This is where the energy is flowing backward."),
                    (
                        "Lux",
                        "I'm going to use all my energy$Rto stop the backflow.",
                    ),
                    (
                        "R'lyeh",
                        "Hey!!$RIf you do that, something will happen to Lux!",
                    ),
                    ("Lux", "But there's no time left to think of another way."),
                    ("Lux", "......Lily, look after Mother."),
                    ("Lux", "Uooooooh......!!"),
                    ("Lily", "Lux!!$RDon't release any more energy!!"),
                    ("Lily", "<name>!$RHelp Lux!!"),
                ],
                no: &[],
            },
            Ask {
                q: "Lux",
                opts: &["Help him!"],
                yes: &[("Lux", "<name>......!"), ("Lux", "Ugh......!")],
                no: &[],
            },
            Say(&[
                ("Lux", "Guh...... haa...... haa......"),
                (
                    "Lux",
                    "Energy remaining 10%......$RThe motion systems are damaged, but it seems nothing has broken......",
                ),
                (
                    "Lux",
                    "Somehow, I stopped the backflow of energy.$RThe engine is safe now......",
                ),
                ("Belial", "You......"),
                ("Lux", "It's nothing...... I didn't do it for you......"),
                (
                    "Lux",
                    "I want Lily to understand a little deeper what a \"heart\" is.",
                ),
                (
                    "Lux",
                    "For that, you lot are just right.$R......That's all.",
                ),
                ("Lily", "......Lux, are you all right?"),
                ("Lux", "Yeah......$RI'm fine......"),
                ("Lux", "But I used too much energy......"),
                (
                    "Emil",
                    "Thanks to Lux, the engine seems to be running well.$RShall we wait somewhere for Lux to recover?",
                ),
                (
                    "Lux",
                    "No...... I won't be a burden to you.$RLeave me and move on.",
                ),
                ("Lily", "Lux!"),
                ("Lux", "......What?"),
                ("Lily", "......Thank you."),
                ("Lux", "......Hmph."),
                ("Emil", "Ah......$RHe's gone......"),
                (
                    "R'lyeh",
                    "Maybe he was embarrassed$Rbecause he did something so out of character?",
                ),
                ("Marsha", "Ahahaha♪$RLux is a proper boy after all."),
                ("Emil", "Then let's leave$RLux alone."),
                (
                    "Emil",
                    "Now, we're finally setting off$Rto rescue Tita, but......",
                ),
                ("Emil", "Are you ready too, <name>?"),
            ]),
            Ask {
                q: "Ready?",
                opts: &["I'm ready", "I'm not ready"],
                yes: &[("Emil", "Looks like you're all set!$RGot it, then let's go!")],
                no: &[
                    (
                        "Emil",
                        "Got it, then I'll set the castle down in Iron City once.",
                    ),
                    (
                        "Emil",
                        "I'll wait at the Great Factory until you're ready,$Rso call me when you are.",
                    ),
                ],
            },
        ],
    },
    // 21. 10010590: エミル Emil (11004847)
    Step {
        events: &[EMIL_FACTORY],
        beats: &[
            Say(&[(
                "Emil",
                "<name>$RWe're about to move the flying castle$Rto rescue Tita!$RAre you ready?",
            )]),
            Ask {
                q: "Ready?",
                opts: &["I'm ready", "Wait a little longer"],
                yes: &[("Emil", "Okay, got it.$RThen let's board the flying castle!")],
                no: &[("Emil", "Okay, got it.$RCall me again when you're ready♪")],
            },
            Say(&[
                ("Emil", "All right, then to rescue Tita......"),
                ("Emil", "Departure!"),
                (
                    "Emil",
                    "It looks like we crossed the dimensions safely......",
                ),
                ("R'lyeh", "Did we really cross dimensions just now......?"),
                ("R'lyeh", "I thought it would be more, you know......"),
                (
                    "R'lyeh",
                    "like the scenery and our bodies$Rwould go all squiggly,$Rbut it was quiet, not like I imagined.",
                ),
                ("Belial", "Right......$RIs this really the right place?"),
                (
                    "Emil",
                    "By what Titania Dragon told us,$Rit should be about right......",
                ),
                ("Emil", "Let's go down and take a look!"),
                ("Emil", "So this is the dimension where Tita is......"),
                (
                    "Emil",
                    "There are Tinies placed on the shore and such,$Rit looks like a nice, peaceful place!",
                ),
                ("Emil", "I imagined something more......"),
                (
                    "Emil",
                    "like a space with murky purple haze all around,$Ror a space where lots of people with pained expressions$Rare bound in chains......",
                ),
                ("Emil", "If she's been here, we can feel relieved."),
                ("Marsha", "True, it looks like a nice place♪"),
                (
                    "Marsha",
                    "Still...... maybe it's a place that deliberately gives you$Ra comfortable space like this$Rto erode your will to leave?",
                ),
                ("Emil", "Eeeeek~."),
                ("Marsha", "Ahaha♪$RI'm kidding♪"),
                ("Marsha", "Besides, we have$Rthe flying castle, right!"),
                ("Emil", "Marsha~......"),
                ("Emil", "That's too much of a joke!$RGeez!"),
                ("Emil", "Right? Titus?"),
                ("Titus", "I won't be fooled by a space like this......"),
                (
                    "Titus",
                    "If worse comes to worst, the flying castle......$RFor the way back, use this path as a landmark......$RMutter mutter......",
                ),
                ("Titus", "............"),
                ("Titus", "......................"),
                ("Titus", "Hm?$RDid you say something?"),
                ("Emil", "See~......$RMarsha said something weird, so look~!"),
                (
                    "R'lyeh",
                    "Oh my!?$RTitus is surprisingly a scaredy-cat too♪",
                ),
                ("Titus", "D-don't be ridiculous!"),
                (
                    "Titus",
                    "I'm simply not neglecting to double-check!$RI-I-I'm not scared at all!",
                ),
                ("Belial", "Honestly...... let's get going already!"),
                ("???", "Ahaha!$RYou guys are funny♪"),
                ("R'lyeh", "Belial, what are you saying?"),
                ("Belial", "I didn't say anything!"),
                (
                    "Belial",
                    "Who else talks in such a scatterbrained way$Rbut Emil?",
                ),
                ("Emil", "How cruel......$RScatterbrained......"),
                ("Emil", "I didn't say anything~."),
                (
                    "???",
                    "That's right!$RThe big brothers over there didn't say anything~.",
                ),
                ("???", "Over here, over here♪$RI'm over here♪"),
                (
                    "Belial",
                    "Hm?$RThe voice is coming from somewhere low......",
                ),
                ("Tiny", "Welcome!$RTo Tiny Island!"),
                ("Emil", "The Tiny talked!?"),
                ("Titus", "F-f-f-flying castle!?"),
                ("Titus", "T-t-t-the way back!?"),
                ("Titus", "Are we going to be trapped here!?"),
                ("Lily", "Oh, a talking Tiny!$RHow rare."),
                (
                    "Tiny",
                    "Don't be so creeped out~.$RA Tiny can talk if it wants to, can't it~.",
                ),
                (
                    "R'lyeh",
                    "Well......$RTrue, it's not like they're forbidden from talking, but......",
                ),
                (
                    "Marsha",
                    "That's right!$RIt's a different dimension, so there can be a talking Tiny!",
                ),
                (
                    "Marsha",
                    "So cute......$RToo cute...... I want to take it home......!",
                ),
                ("Marsha", "Ufufufu...... fufufufu......"),
                ("Emil", "Marsha...... your eyes are scary......"),
                ("Tiny", "No way~, I like it here♪"),
                (
                    "Tiny",
                    "By the way, big brothers,$Rwhat brings you to this \"Tiny Island\"?",
                ),
                ("Emil", "This place is called Tiny Island."),
                (
                    "Emil",
                    "Um......$RWe came here to look for a girl of the Titania race!",
                ),
                ("Tiny", "A girl of the Titania race?"),
                (
                    "Tiny",
                    "Oh!$RYou mean the girl who suddenly appeared by the lakeside?",
                ),
                ("Emil", "So she is here!!$RThank you!"),
                ("Emil", "Everyone, let's go toward the lakeside!"),
                ("Tiny", "See ya~."),
            ]),
        ],
    },
    // 22. 10010600: 湖畔のティタ Lakeside Tita (11000725)
    Step {
        events: &[LAKESIDE_TITA],
        beats: &[Say(&[
            ("Emil", "Tita......!"),
            ("Emil", "We finally met......!"),
            ("Titus", "Oh...... Tita......!!"),
            ("Tita", "............"),
            ("Tita", "......................"),
            ("Tita", "E......mil......?"),
            ("Tita", "Big...... Brother......?"),
            ("Tita", "Why are you here?"),
            (
                "Tita",
                "Have I prayed so much that I've finally started$Rseeing illusions......",
            ),
            ("Tita", "Even so......"),
            (
                "Tita",
                "Emil and Brother, and Marsha and R'lyeh I understand,$Rbut I don't think I've met the others......",
            ),
            (
                "Tita",
                "An illusion of people I don't know is rare, isn't it.$RHow curious......",
            ),
            ("Titus", "Tita......!$RAh, you are truly Tita......!"),
            (
                "Titus",
                "Tita, it's not an illusion.$RWe are all real!$RWe've come to you!",
            ),
            ("Tita", "Oh my!"),
            ("Tita", "What an illusion, talking to me so properly."),
            (
                "Titus",
                "My own sister, yet her airheadedness is astounding......",
            ),
            ("Emil", "Tita...... you're adapting too well......"),
            ("Tita", "Huh......?$RAre you...... real......?"),
            (
                "Emil",
                "Yeah...... we're not illusions!$RWe're all real......",
            ),
            ("Emil", "We came to pick you up...... Tita!"),
            (
                "Titus",
                "Come, let's go home, Tita.$RTogether with everyone!",
            ),
            ("Tita", "...............Yes♪$ROf course♪"),
            ("Tita", "Everyone!$RThank you so much!"),
            ("Emil", "Tita......"),
            ("Emil", "We made you wait such a long time."),
            ("Emil", "......I'm sorry......"),
            ("Tita", "......"),
            ("Tita", "............"),
            ("Tita", "......................"),
            ("Belial", "Hm?"),
            ("Belial", "She suddenly stopped responding.$RWhat happened?"),
            ("Emil", "Maybe she returned to her own body?"),
            ("Emil", "Let's go after her too!!"),
            (
                "Titus",
                "The place where Tita's body is kept$Ris a room called the Titania Transfer Room.",
            ),
            ("Titus", "It can be reached$Rthrough El Ciel's warp portal."),
            ("Titus", "Let's return to El Ciel right away!"),
        ])],
    },
    // 23. 10010610: Titania Transfer Room (no NPC: portal event, 11024000 145,228)
    Step {
        events: &[TRANSFER_PORTAL],
        beats: &[Say(&[
            ("Emil", "Tita!"),
            ("Tita", "Mm......"),
            ("Tita", "......$R............$R......................"),
            ("Tita", "......Emil......?$RBrother......?"),
            ("Tita", "......Oh!$RDid I...... manage to return?"),
            ("Titus", "I'm truly glad......$RI was so worried......!"),
            ("Tita", "Brother...... I am sorry.$RTita has now returned."),
            ("Emil", "You're really Tita, right?"),
            ("Emil", "You're really, truly Tita, right?"),
            ("Tita", "Yes, I am really, truly, genuinely Tita♪"),
            ("Tita", "Emil...... I'm glad we could meet again."),
            ("R'lyeh", "Great, great!$RNow we can relax♪"),
            ("Marsha", "We did it, Emil♪$RI'm so glad!"),
            (
                "Tita",
                "Everyone else...... too......$RThank...... you for...... helping...... E...mil......",
            ),
            ("Tita", "Than......k...... you...............$R......"),
            ("Tita", "............$R......................"),
            ("Emil", "Tita?"),
            ("Emil", "Tita!?$RWhat's wrong!?"),
            ("Lily", "Out of battery?"),
            ("R'lyeh", "Battery, really......"),
            ("R'lyeh", "But what on earth could have happened......?"),
            ("Emil", "Didn't she come back!?"),
            ("Emil", "Titus!$RDo you know anything!?"),
            ("Titus", "I don't know either!!"),
            ("Titus", "Tita!$RTita!!"),
            ("Titus", "What happened?$RPlease come back!"),
            ("Belial", "H-hey, Titus!$RCalm down a little!!"),
            ("Titus", "How can I stay calm......!"),
            ("Titus", "Tita...... why...... why is this happening......!"),
            ("Marsha", "Standing here won't help."),
            (
                "Marsha",
                "The Titania Dragon might know something!$RLet's go see it!",
            ),
        ])],
    },
    // 24. 10010620: Isolated Domain (no NPC: navi spot 11075000 15,7)
    // the Isolated Domain has no NPC of its own: the scene runs on the Guide to the Domain, its way in
    Step {
        events: &[GUIDE],
        beats: &[
            Say(&[
                ("Emil", "Titania Dragon!"),
                ("Titus", "Please help Tita!$RTita......Tita is......!!"),
                (
                    "R'lyeh",
                    "Honestly, Titus, calm down a little!$RYou're going to startle Titania Dragon!",
                ),
                ("Titus", "......!$RS-sorry......"),
                ("Titania Dragon", "No, it's fine."),
                (
                    "Titania Dragon",
                    "I can pretty much tell how she is now$Rfrom Big Sister Tita's presence.",
                ),
                (
                    "Titania Dragon",
                    "For a moment she seemed to return to the$Rpresence of Big Sister Tita that I know,$Rbut now her \"heart\" has gone astray again......",
                ),
                (
                    "Emil",
                    "Yes, that's right.$RCan't she be returned to her body anymore?",
                ),
                ("Titania Dragon", "Hmm......"),
                (
                    "Titania Dragon",
                    "Big Sister Tita's \"heart\" must also be wishing$Rto return to her body,$Rand since she got to meet you, Emil, and the others again,$Rthat wish should have grown even stronger......",
                ),
                (
                    "Titania Dragon",
                    "If she wishes that strongly,$RI don't think she would be unable to return.",
                ),
                (
                    "Titania Dragon",
                    "The only other thing I can think of is......",
                ),
                ("Titania Dragon", "......$R......$R......"),
                ("Titania Dragon", "Maybe......"),
                ("Titus", "Maybe!?"),
                ("Titus", "Maybe what?"),
                (
                    "Titus",
                    "We have come this close$Rto being reunited with Tita!",
                ),
                ("Titus", "Please, tell me, Titania Dragon!!"),
                ("Titania Dragon", "Whoa!!"),
                (
                    "Marsha",
                    "H-hey......Titus!$RReally, calm down a little!$RYou're scaring Titania Dragon!",
                ),
                (
                    "Titus",
                    "......S-sorry............$RI seem to have let the blood rush to my head......",
                ),
                ("Titania Dragon", "It's fine, I was only a little startled."),
                (
                    "Titania Dragon",
                    "Um, about Big Sister Tita,$Rher \"heart\" was away for such a long time$Rthat it takes time for it to settle in,$Rand while that happens, her energy runs out$Rand she may be going back again.",
                ),
                ("Belial", "Can't anything be done about that?"),
                ("Titania Dragon", "Hmm......"),
                (
                    "Titania Dragon",
                    "When Big Sister Tita's spirit enters her body,$Rif we build new spells, one to hold it in place and one to pour energy into it,$Rand cast them on Big Sister Tita's body,$RI think it would be fine......",
                ),
                ("Titus", "Oh!$RYou can do that!?"),
                (
                    "Titania Dragon",
                    "But to make those two spells,$Rwe need items to act as a medium.",
                ),
                ("Marsha", "Items to act as a medium?$RWhat do we need?"),
                (
                    "Titania Dragon",
                    "\"Paper,\" \"Wisp Dust,\" \"Water Dragon Fin,\" \"Animal Waste,\"$R\"Sporangium,\" and \"Fluffy Cotton,\" I think?$RWe need 50 of each of these.",
                ),
                (
                    "Titania Dragon",
                    "But I don't have them on hand right now......$RCould you bring them to me, if you don't mind?",
                ),
                ("Emil", "Of course!!"),
                (
                    "Emil",
                    "If everyone splits up and brings the medium items$Rfrom their own worlds, we should gather them quickly!",
                ),
                (
                    "Marsha",
                    "We can collect \"Paper\" and \"Wisp Dust\" in Emil's world.$RIt will be faster if Emil and I collect those.",
                ),
                (
                    "Titus",
                    "\"Sporangium\" and \"Fluffy Cotton\" can be gathered in the Titania world.$RLeave that to me.",
                ),
                (
                    "Belial",
                    "Then we collect \"Water Dragon Fin\" and \"Animal Waste\"$Rin the Dominion world, right?",
                ),
                ("Belial", "Let's put some spirit into it, R'lyeh, Lily!"),
                ("R'lyeh", "Hmph!$RLeave it to R'lyeh, it'll be easy!"),
                ("Lily", "......"),
                ("Lily", "Belial, I'm not going."),
                ("Belial", "What!!$RWhat's wrong!?"),
                (
                    "Lily",
                    "Belial, I will go with Titus$Rand help gather materials in the Titania world.",
                ),
                (
                    "Lily",
                    "Titus alone would surely have a hard time collecting them.$RI have seen the Titania world, so I think I can be of help.",
                ),
                ("Belial", "Lily......!"),
                ("Belial", "Got it, go help Titus out!"),
                ("Titus", "Sorry, I am in your debt, Lily."),
                (
                    "Marsha",
                    "Then the team of me and Emil will collect$R\"Paper\" and \"Wisp Dust\" in Emil's world.",
                ),
                (
                    "Marsha",
                    "The team of Belial and R'lyeh will collect$R\"Water Dragon Fin\" and \"Animal Waste\" in the Dominion world.",
                ),
                (
                    "Marsha",
                    "And lastly, the team of Titus and Lily will collect$R\"Sporangium\" and \"Fluffy Cotton\" in the Titania world.",
                ),
                (
                    "Marsha",
                    "That leaves <name>......$RWe'd like you to help one of the three teams.",
                ),
                ("Marsha", "Which team will you help?"),
            ]),
            Route {
                q: "Whom will you help?",
                opts: [
                    "Help Emil and Marsha",
                    "Help Belial and R'lyeh",
                    "Help Titus and Lily",
                ],
                replies: [
                    &[
                        (
                            "Emil",
                            "You're coming with us!$RIt's reassuring to have you with us.",
                        ),
                        (
                            "Marsha",
                            "Since you're coming with us, we'll put you hard to work!",
                        ),
                        ("Marsha", "......Just kidding♪"),
                        (
                            "Emil",
                            "Then, before collecting the items,$Rlet's gather once at my house in Downtown$Rand decide how to divide up the collecting.",
                        ),
                        ("Marsha", "Right, let's all do our best!"),
                    ],
                    &[
                        (
                            "Belial",
                            "You're coming with me?$RIt's reassuring to have you with me!",
                        ),
                        (
                            "R'lyeh",
                            "*whisper*$R(This way I can take it easy......lucky♪)",
                        ),
                        ("Belial", "Hm?$RR'lyeh, did you say something?"),
                        (
                            "R'lyeh",
                            "I said it's reassuring to have$RBelial and <name> with us♪",
                        ),
                        ("Belial", "You're a smooth talker......"),
                        (
                            "Belial",
                            "Then, before collecting the items,$Rlet's gather once at the Resistance headquarters in the Dominion world$Rand decide how to divide up the collecting.",
                        ),
                        ("R'lyeh", "Okaaay♪"),
                    ],
                    &[
                        ("Lily", "Ooh.$R<name> is$Rcoming along too."),
                        ("Lily", "Titus is a lucky man."),
                        ("Titus", "Not just Lily,$Rbut <name> too......"),
                        ("Titus", "Sorry, both of you......I am in your debt!"),
                        (
                            "Titus",
                            "Then, before collecting the items,$Rlet's gather once in the Titania Transfer Room$Rand decide how to divide up the collecting.",
                        ),
                        ("Lily", "Ooh.$RLet's all do our best."),
                    ],
                ],
            },
            Say(&[
                (
                    "Titania Dragon",
                    "So that settles where everyone is going, right?",
                ),
                (
                    "Titus",
                    "Yes!$RThen, once each of us has finished collecting, we meet back at this place!",
                ),
                (
                    "Titania Dragon",
                    "Everyone, off you go.$RI'm counting on you♪",
                ),
            ]),
        ],
    },
    // 25. 10010630: Emil's House (route 1)
    Step {
        events: &[EMIL_HOUSE],
        beats: &[
            Say(&[
                ("Emil", "Oh, <name>!"),
                (
                    "Marsha",
                    "You're here!$RNow, let's hold a strategy meeting for the item collecting!",
                ),
                (
                    "Emil",
                    "Titania Dragon told me$Rwe need lots of \"Paper\" and \"Wisp Dust.\"",
                ),
                (
                    "Emil",
                    "Let's collect \"Paper\" and \"Wisp Dust\"$Rtogether, you, Marsha and me.",
                ),
                (
                    "Emil",
                    "<name>,$RI'd like to ask you for 10 each of \"Paper\" and \"Wisp Dust,\"$Rwill that be all right?",
                ),
            ]),
            Ask {
                q: "Is that all right?",
                opts: &["It's fine, leave it to me!"],
                yes: &[
                    ("Emil", "Yes, thank you!$RI'm counting on you!"),
                    (
                        "Marsha",
                        "Personally, it's just the two of us, Emil and me, so slow is fine with me♪",
                    ),
                    ("Marsha", "If I said that, Tita would get mad at me......"),
                    ("Marsha", "Um, \"Paper\" and \"Wisp Dust,\" right."),
                    (
                        "Marsha",
                        "\"Paper\" is dropped by the Incubus at the Tower of Light and such,$R\"Wisp Dust\" by the Banshee in Moo-Moo Meadow and such♪",
                    ),
                    (
                        "Emil",
                        "Okay, then once we've collected the items,$Rlet's meet here again!",
                    ),
                ],
                no: &[],
            },
        ],
    },
    // 26. 10010640: Emil's House (route 1)
    Step {
        events: &[EMIL_HOUSE],
        beats: &[
            Need(
                &[(PAPER, 10), (WISP_DUST, 10)],
                &[
                    (
                        "Emil",
                        "Oh, <name>!$RMarsha and I have already finished collecting items♪",
                    ),
                    (
                        "Emil",
                        "\"Paper\" is dropped by the Incubus at the Tower of Light and such,$R\"Wisp Dust\" by the Banshee in Moo-Moo Meadow and such.",
                    ),
                    (
                        "Emil",
                        "Bring yours once you've finished collecting too.$RI'm counting on you♪",
                    ),
                ],
            ),
            Say(&[(
                "Emil",
                "Oh, <name>!$RMarsha and I have already finished collecting items♪",
            )]),
            Ask {
                q: "Hand over the items?",
                opts: &[
                    "Hand over 10 each of \"Paper\" and \"Wisp Dust\"",
                    "Not yet",
                ],
                yes: &[],
                no: &[(
                    "Emil",
                    "Bring yours once you've finished collecting too.$RI'm counting on you♪",
                )],
            },
            Hand(
                &[(PAPER, 10), (WISP_DUST, 10)],
                &[
                    (
                        "Emil",
                        "Oh, <name>!$RMarsha and I have already finished collecting items♪",
                    ),
                    (
                        "Emil",
                        "\"Paper\" is dropped by the Incubus at the Tower of Light and such,$R\"Wisp Dust\" by the Banshee in Moo-Moo Meadow and such.",
                    ),
                    (
                        "Emil",
                        "Bring yours once you've finished collecting too.$RI'm counting on you♪",
                    ),
                ],
            ),
            Say(&[
                (
                    " ",
                    "You handed over 10 each of \"Paper\" and \"Wisp Dust.\"",
                ),
                ("Emil", "We did it!$RNow we have everything!"),
                (
                    "Marsha",
                    "Thanks to <name>$Rhelping us, it was a real lifesaver!$RThank you♪",
                ),
                (
                    "Emil",
                    "Belial, Titus and the others$Rare probably finished collecting by now, too.$RLet's go back to Titania Dragon!",
                ),
            ]),
        ],
    },
    // 27. 10010650: Resistance HQ (route 2)
    // Belial and R'lyeh have no NPC at the HQ: their scenes run on the Resistance Leader
    Step {
        events: &[LEADER],
        beats: &[
            Say(&[
                ("R'lyeh", "There you are, <name>!"),
                (
                    "R'lyeh",
                    "Now then, Team R'lyeh will hold a strategy meeting$Rfor the item collecting operation!",
                ),
                ("Belial", "Looks like my brother's out......"),
                ("Belial", "Well, let's make free use of it for now."),
                (
                    "Belial",
                    "But about the item collecting,$R50 of each is a lot, really.",
                ),
                (
                    "R'lyeh",
                    "It really would be more efficient to split it up.",
                ),
                (
                    "Belial",
                    "Then let's divide up how many \"Water Dragon Fin\" and \"Animal Waste\"$Rme, R'lyeh and <name> bring back!",
                ),
                (
                    "Belial",
                    "I'll collect 20 of each.$RR'lyeh, 20 of each for you too.",
                ),
                ("Belial", "<name>,$Rcollect 10 of each."),
                ("Belial", "Let's go with that split!"),
                ("R'lyeh", "That's too many~......"),
                (
                    "Belial",
                    "I won't hear complaints.$RDon't dawdle, let's move out!",
                ),
                (
                    "R'lyeh",
                    "......Hey, Belial.$RI've been meaning to say this, but we've been so busy......",
                ),
                ("Belial", "Hm?$RWhat is it?"),
                ("R'lyeh", "......"),
                ("R'lyeh", "............"),
                ("R'lyeh", ".................."),
                ("Belial", "W-what is it!"),
                (
                    "R'lyeh",
                    "The fight against DEM......that decisive battle, do you remember it?",
                ),
                (
                    "Belial",
                    "Y-yeah.$RIt was the great counteroffensive the Resistance and every world carried out together.$RThere's no way I could forget.",
                ),
                (
                    "R'lyeh",
                    "I think the operation succeeded because Belial was there at the time.$RBecause Belial led everyone forward......",
                ),
                ("Belial", "N-no, I didn't really......"),
                (
                    "Belial",
                    "In the end, it was just that the devices R'lyeh and the Doctor made,$Rand the reinforcements from Emil's world were amazing.",
                ),
                (
                    "R'lyeh",
                    "No, that's not true.$RBelial stood at the front and inspired us,$Rand that was really reassuring for us.",
                ),
                (
                    "R'lyeh",
                    "I'm the one saying it, and I watched from right beside you the whole time!$RThere's no mistake♪",
                ),
                ("R'lyeh", "Right, <name>,$Ryou think so too, don't you?"),
                ("R'lyeh", "*Glare*$R(Say it's thanks to Belial)"),
            ]),
            Ask {
                q: "Do you think so?",
                opts: &["It's thanks to Belial."],
                yes: &[
                    (
                        "R'lyeh",
                        "See, <name>$Ris saying so too, so there's no mistake♪",
                    ),
                    (
                        "R'lyeh",
                        "......Belial.$RI won't say it twice, so listen well!",
                    ),
                    ("R'lyeh", "......$R............$R.................."),
                    ("R'lyeh", "Really......$Rthank you."),
                    ("Belial", "Wha......!!"),
                    (
                        "Belial",
                        "M-m-more importantly than that,$Rlet's hurry up and go collect the items!",
                    ),
                    ("Belial", "Um!$RWhat was it......$RSlaying the DEM Dragon?"),
                    ("Belial", "No! Collecting items!"),
                    ("Belial", "Was the number I collect 50?"),
                    ("Belial", "No no!$RThat would be all of it!"),
                    ("Belial", "Since everyone's collecting......"),
                    ("Belial", "Ah!$RIsn't it hot in this room?"),
                    ("Belial", "Um!$RHow many was it?"),
                    ("R'lyeh", "Belial said he'd collect 35 of each♪"),
                    ("Belial", "Oh! Is that so!$RThat's right!$RIt's 35 for me!"),
                    ("Belial", "Right!$RLet's go collect them right away!!"),
                    ("R'lyeh", "Hee hee hee......$RI managed to cut my quota♪"),
                    ("R'lyeh", "Belial really is so simple♪"),
                    ("R'lyeh", "W-what is it!$R<name>, what's with that look!"),
                    (
                        "R'lyeh",
                        "Even if it was a pretext to cut my quota,$Rit's not entirely a lie, so it's fine!",
                    ),
                    ("R'lyeh", "Hm? Huh?"),
                    (
                        "R'lyeh",
                        "Oh, it doesn't mean anything deep, nothing deep at all!!",
                    ),
                    ("R'lyeh", "A-ahem!"),
                    (
                        "R'lyeh",
                        "S-so then,$R<name>,$Rcollect 5 each of \"Water Dragon Fin\" and \"Animal Waste\"$Rand bring them back!",
                    ),
                    (
                        "R'lyeh",
                        "\"Water Dragon Fin\" is dropped by the Ikuchi,$Rand \"Animal Waste\" by the Crimson Bat!",
                    ),
                    (
                        "R'lyeh",
                        "Once you've finished collecting, we meet here!$RGot it?",
                    ),
                    ("R'lyeh", "Now then, let's goooo!"),
                ],
                no: &[],
            },
        ],
    },
    // 28. 10010660: Resistance HQ (route 2)
    // Belial and R'lyeh have no NPC at the HQ: their scenes run on the Resistance Leader
    Step {
        events: &[LEADER],
        beats: &[
            Say(&[
                ("Belial", "Haa......haa......!"),
                (
                    "Belial",
                    "Collecting alone was really$Ra back-breaking amount, but......",
                ),
                ("Belial", "I managed to get it all collected!"),
                ("R'lyeh", "Wow!$RAs expected of Belial♪"),
                (
                    "Belial",
                    "I'm absolutely not falling for that trick again......!",
                ),
                (
                    "R'lyeh",
                    "Ahaha♪$RDon't worry, it's fine!$RI've finished collecting too!",
                ),
            ]),
            Need(
                &[(WATER_DRAGON_FIN, 5), (ANIMAL_WASTE, 5)],
                &[
                    (
                        "R'lyeh",
                        "<name>,$Rbring 5 each of \"Water Dragon Fin\" and \"Animal Waste\" too~!",
                    ),
                    (
                        "R'lyeh",
                        "\"Water Dragon Fin\" is dropped by the Ikuchi,$Rand \"Animal Waste\" by the Crimson Bat,$Rso please do that♪",
                    ),
                    (
                        "Belial",
                        "I'm going to rest for a while,$Rso bring them once you've finished collecting......",
                    ),
                    ("Belial", "I'll be waiting."),
                ],
            ),
            Say(&[("Belial", "How's it going on your end, <name>?")]),
            Ask {
                q: "Hand over the items?",
                opts: &[
                    "Hand over 5 each of \"Water Dragon Fin\" and \"Animal Waste\"",
                    "Not yet",
                ],
                yes: &[],
                no: &[
                    (
                        "Belial",
                        "I'm going to rest for a while,$Rso bring them once you've finished collecting......",
                    ),
                    ("Belial", "I'll be waiting."),
                ],
            },
            Hand(
                &[(WATER_DRAGON_FIN, 5), (ANIMAL_WASTE, 5)],
                &[
                    (
                        "R'lyeh",
                        "<name>,$Rbring 5 each of \"Water Dragon Fin\" and \"Animal Waste\" too~!",
                    ),
                    (
                        "R'lyeh",
                        "\"Water Dragon Fin\" is dropped by the Ikuchi,$Rand \"Animal Waste\" by the Crimson Bat,$Rso please do that♪",
                    ),
                    (
                        "Belial",
                        "I'm going to rest for a while,$Rso bring them once you've finished collecting......",
                    ),
                    ("Belial", "I'll be waiting."),
                ],
            ),
            Say(&[
                (
                    " ",
                    "You handed over 5 each of \"Water Dragon Fin\" and \"Animal Waste.\"",
                ),
                ("Belial", "Oh!$RIsn't that everything?"),
                ("R'lyeh", "Right, it looks like we have it all now."),
                ("R'lyeh", "Then let's go back to Titania Dragon♪"),
            ]),
        ],
    },
    // 29. 10010670: Titania Transfer Room (route 3)
    Step {
        events: &[TRANSFER_PORTAL],
        beats: &[
            Say(&[
                ("Lily", "Ooh!$R<name> is here."),
                ("Titus", "You finally came."),
                (
                    "Titus",
                    "While you were on your way here,$RI moved Tita's body to my room.$RI thought she wouldn't be at ease here.",
                ),
                (
                    "Titus",
                    "Even so, you were slow!$RWe have already collected most of it!",
                ),
                (
                    "Lily",
                    "Titus collected at an amazing speed,$Rbut Lily helped a little too♪",
                ),
                (
                    "Titus",
                    "Lily does exactly what she is told,$Rso the item collecting went much faster.",
                ),
                ("Lily", "Was that praise from Titus just now?"),
                (
                    "Lily",
                    "Titus always has a sullen face,$Rso it's hard to tell.",
                ),
                ("Titus", "One word too many."),
                ("Titus", "Oh, sorry."),
                (
                    "Titus",
                    "As agreed, I had Lily help me,$Rbut we are still a little short on items.$RI plan to go out collecting once more.",
                ),
                ("Titus", "I would really like$R<name> to help too."),
            ]),
            Ask {
                q: "What will you do?",
                opts: &["Help"],
                yes: &[
                    ("Titus", "Yes, thank you."),
                    ("Titus", "Let me see......"),
                    (
                        "Titus",
                        "<name>,$RI would like you to collect$R10 each of \"Sporangium\" and \"Fluffy Cotton.\"",
                    ),
                    (
                        "Titus",
                        "\"Sporangium\" is dropped by the Matanga,$Rand \"Fluffy Cotton\" by the Balloon Piggy.",
                    ),
                    (
                        "Titus",
                        "With Tita's \"heart\" at stake, we cannot spare even one second.$RLet's go!",
                    ),
                    ("Lily", "Item collecting mission, start."),
                ],
                no: &[],
            },
        ],
    },
    // 30. 10010680: Titania Transfer Room (route 3)
    Step {
        events: &[TRANSFER_PORTAL],
        beats: &[
            Say(&[
                ("Titus", "<name>,$Ryou're back."),
                ("Titus", "Lily and I have collected our share of the items!"),
            ]),
            Need(
                &[(SPORANGIUM, 10), (FLUFFY_COTTON, 10)],
                &[
                    (
                        "Titus",
                        "\"Sporangium\" is dropped by the Matanga,$Rand \"Fluffy Cotton\" by the Balloon Piggy.",
                    ),
                    (
                        "Titus",
                        "We will wait here, so hurry up and collect them and come back.",
                    ),
                ],
            ),
            Ask {
                q: "Hand over the items?",
                opts: &[
                    "Hand over 10 each of \"Sporangium\" and \"Fluffy Cotton\"",
                    "Not yet",
                ],
                yes: &[],
                no: &[(
                    "Titus",
                    "We will wait here, so hurry up and collect them and come back.",
                )],
            },
            Hand(
                &[(SPORANGIUM, 10), (FLUFFY_COTTON, 10)],
                &[
                    (
                        "Titus",
                        "\"Sporangium\" is dropped by the Matanga,$Rand \"Fluffy Cotton\" by the Balloon Piggy.",
                    ),
                    (
                        "Titus",
                        "We will wait here, so hurry up and collect them and come back.",
                    ),
                ],
            ),
            Say(&[
                (
                    " ",
                    "You handed over 10 each of \"Sporangium\" and \"Fluffy Cotton.\"",
                ),
                ("Titus", "That makes exactly enough!"),
                ("Lily", "Item collecting mission, complete."),
                ("Titus", "Good, let's hurry back to Titania Dragon!"),
            ]),
        ],
    },
    // 31. 10010690: Isolated Domain (no NPC)
    // the Isolated Domain has no NPC of its own: the scene runs on the Guide to the Domain, its way in
    Step {
        events: &[GUIDE],
        beats: &[Say(&[
            ("Titania Dragon", "Oh, you're back!"),
            ("Titania Dragon", "That was much faster than I expected!"),
            ("Titus", "Of course!$RWe are close to restoring Tita!"),
            ("Titus", "Everyone, hand over the items you collected."),
            (
                " ",
                "Everyone handed over the items$Rthey had collected to Titania Dragon.",
            ),
            ("Titania Dragon", "Mm♪$RThis much should be enough!"),
            ("Titania Dragon", "Everyone! Thank you♪"),
            (
                "Titus",
                "With this, the new spells will be completed, right?",
            ),
            ("Titus", "Please, save Tita!!"),
            ("Titania Dragon", "H-hey, calm down, Titus!"),
            (
                "Titania Dragon",
                "I still have to build the new spells from here,$Rso it looks like it will take a little more time......",
            ),
            (
                "Titania Dragon",
                "So, could you come to the El Ciel tower$Rafter a while?",
            ),
            ("R'lyeh", "The El Ciel tower?"),
            ("R'lyeh", "Weren't you supposed to stay here?"),
            (
                "Titania Dragon",
                "Until now, this world was closed off,$Rso it was no problem at all to use the power to manage the world from here.",
            ),
            (
                "Titania Dragon",
                "But just like Emil and the others became able to come,$Rthe Titania world is now once again building up$Rexchange with other worlds.",
            ),
            (
                "Titania Dragon",
                "So I seem to need to use much more of the managing power than before.$RFor that reason, I'll be moving to El Ciel from now on.",
            ),
            ("Marsha", "S-so that's what happened......"),
            (
                "Titania Dragon",
                "But I'm happy, because I can be close to$Reveryone in the Titania world♪",
            ),
            (
                "Titania Dragon",
                "Besides, I do want everyone in the Titania world$Rto get along with people from other worlds too.",
            ),
            (
                "Titania Dragon",
                "If I can be the spark for that,$RI'll gladly use my power.",
            ),
            (
                "Titania Dragon",
                "Oh, we got off topic,$Rbut I'll build the spells in the El Ciel tower.$RI'll tell the guards about you,$Rso feel free to come into the tower.",
            ),
            ("Emil", "Got it,$RWe'll visit the El Ciel tower later!"),
            ("Titus", "Tita......"),
            (
                "Titus",
                "I wish you could do it right now,$Rbut I suppose it takes time to make it come out better......$RLet's not rush and wait here.",
            ),
            ("Titus", "Titania Dragon, I'm counting on you."),
            ("Titania Dragon", "Yes, leave it to me!"),
            ("Titania Dragon", "Then, see you next at the El Ciel tower♪"),
        ])],
    },
    // 32. 10010700: El Ciel tower lobby -> Titania Dragon's room (90000395)
    Step {
        events: &[TOWER_LOBBY],
        beats: &[Say(&[
            (
                "Titania Dragon",
                "Oh, welcome!$RI've finished building the new spells!",
            ),
            ("Titus", "Oh!$RIt is finally done!?"),
            ("Titus", "Then call Tita back here at once!"),
            ("Titania Dragon", "Hmm......I'm sorry......"),
            (
                "Titania Dragon",
                "Even with these new spells,$RI can't make her cross dimensions and return......",
            ),
            (
                "Titania Dragon",
                "These spells supply the energy needed$Rto bring the heart back in a steady way$Rand help it settle into the body.",
            ),
            (
                "Titania Dragon",
                "So you'll need to go to see$RBig Sister Tita once more.",
            ),
            (
                "Titania Dragon",
                "After that, if I can build in the \"Heart Fragments\" into the spells,$RI think it will be fine......",
            ),
            (
                "Titus",
                "I see......\"Heart Fragments\"......$RI doubt this is all of them, but please use what we have collected so far.",
            ),
            (
                " ",
                "Titus handed the \"Heart Fragments\" to Titania Dragon.",
            ),
            (
                "Titus",
                "Titania Dragon......and everyone,$RI am sorry to have shown you only my agitated side......",
            ),
            ("R'lyeh", "Honestly......you!$RYou're the oldest one here!"),
            ("R'lyeh", "Really, what are you doing!"),
            ("Titus", "Ugh......I have no words to answer that......"),
            ("Emil", "Okay!"),
            (
                "Emil",
                "Then, while Titania Dragon builds in$Rthe \"Heart Fragments,\"$Rlet's go to Tiny Island once more$Rand go pick up Tita!",
            ),
            ("Titus", "Tita, I have come to pick you up once again!"),
            ("Tita", "......$R......$R......"),
            ("Tita", "Hmm......"),
            (
                "Tita",
                "......Oh my?$RThis place looks so familiar,$Rso I've gone back again, haven't I♪",
            ),
            (
                "Emil",
                "Your \"heart\" and body were apart for so long,$Rso it was hard for the \"heart\" and body to settle together.",
            ),
            (
                "Emil",
                "That's why your \"heart\" went back to its original place, apparently.",
            ),
            ("Tita", "Oh my, oh my, how embarrassing of me♪"),
            (
                "Emil",
                "So, we had Titania Dragon$Rmake spells that make it easier for the \"heart\" and body to settle together.",
            ),
            (
                "Emil",
                "You should be able to return to your original body now!",
            ),
            (
                "Tita",
                "How reassuring!$RThen, shall I go back to my body right away♪",
            ),
            ("Tita", "Oh?"),
            ("Emil", "Huh?"),
            ("Titus", "Hmm?$RWhat is going on?"),
            (
                "Tita",
                "Could the spell Titania Dragon cast$Rnot have taken hold yet?",
            ),
            ("Tita", "I'll try once more♪"),
            ("Titus", "Could it be......$RThe spells......have failed?"),
            (
                "Titania Dragon",
                "Ah......$RAh......ah......$RCan you......hear me......?",
            ),
            ("Emil", "What!?$RThat voice......Titania Dragon?"),
            (
                "Titania Dragon",
                "--That voice is Emil, right?$RLooks like it got through properly, good, good♪",
            ),
            ("Emil", "W-where are you?$RDid you follow us here?"),
            ("Titania Dragon", "Of course not♪"),
            (
                "Titania Dragon",
                "Actually, when you left my room,$RI secretly attached one of my thought threads to you.",
            ),
            (
                "Titania Dragon",
                "So I can send my voice, at least, through this thread♪",
            ),
            ("R'lyeh", "That's handy♪"),
            (
                "R'lyeh",
                "We have radios in our world too,$Rbut the quality isn't good......teach me that trick!",
            ),
            (
                "Titania Dragon",
                "U-um......I think that would probably be impossible?",
            ),
            (
                "R'lyeh",
                "What did you say!$RDon't look down on R'lyeh-sama!!",
            ),
            ("Titania Dragon", "I'm not looking down on you......"),
            (
                "Titania Dragon",
                "It's just that this power requires the technique to release$Ran enormous amount of energy, enough to blow El Ciel away,$Rin a thin and steady stream. In other words, it's really difficult.",
            ),
            ("R'lyeh", "......"),
            ("R'lyeh", "............"),
            ("R'lyeh", ".................."),
            ("R'lyeh", "I-I guess that's really impossible......"),
            (
                "Titania Dragon",
                "--Anyway.$RThrough this thread, some strange energy$Rother than Emil's and the others' is flowing in......",
            ),
            (
                "Titania Dragon",
                "The closer it gets to Big Sister Tita,$Rthe stronger that strange energy reaction becomes......",
            ),
            (
                "Titania Dragon",
                "In other words, I think this energy is being$Rreleased toward Big Sister Tita.",
            ),
            (
                "Titania Dragon",
                "If so, more than whether we have enough \"Heart Fragments,\"$Rwe first have to cut off the cause, or Big Sister Tita$Rwon't be able to return.",
            ),
            ("Titus", "What!?$RWhat is that doing to Tita......!!"),
            (
                "Titus",
                "Titania Dragon, can you not sense the source of that energy?",
            ),
            (
                "Titania Dragon",
                "The existence giving off this energy$Rseems to be feelings for Big Sister Tita.$RThanks to that, I found it easily♪",
            ),
            ("Emil", "As expected of Titania Dragon!"),
            ("Emil", "So, where is it?$RThe source of that energy."),
            (
                "Titania Dragon",
                "It seems to be in a different dimension from the one you are in.",
            ),
            (
                "Titania Dragon",
                "I think you can go there by flying castle like before.$ROf course, I'll guide you to that dimension......",
            ),
            (
                "Titania Dragon",
                "But......if you go, I think you should make proper preparations.$RThe one there can release energy enough to cross dimensions.$RIf you try to take back Tita, whom such an opponent holds dear,$Rit will surely come to a fight......",
            ),
            ("Emil", "Understood."),
            ("Emil", "Everyone, make your preparations and gather here."),
        ])],
    },
    // 33. 10010710: 湖畔のティタ Lakeside Tita (11000725)
    // the mystery man story field follows: the pages after the fight play at the next talk
    Step {
        events: &[LAKESIDE_TITA],
        beats: &[
            Say(&[
                (
                    "Emil",
                    "<name>,$Rwe're heading now to the source of the energy that is holding Tita captive.",
                ),
                (
                    "Emil",
                    "Titania Dragon also said there might be a strong enemy.$RAre you really ready?",
                ),
            ]),
            Ask {
                q: "Are you ready?",
                opts: &["I'm fine", "Wait a little longer"],
                yes: &[
                    (
                        "Emil",
                        "Okay, got it.$RThen everyone, board the flying castle!",
                    ),
                    ("Emil", "Let's set off to save Tita!"),
                ],
                no: &[(
                    "Emil",
                    "Okay, got it.$RThen call out to me again once you're ready♪",
                )],
            },
            Say(&[
                ("Emil", "This seems to be the place."),
                ("Titus", "So the one holding Tita captive is here......!"),
                ("Marsha", "Ah! Look!$RThere's someone over there......!"),
                (
                    "R'lyeh",
                    "--Which means that guy is the one pulling on Tita!!",
                ),
                ("Titus", "Hey!$RYou there!!"),
                ("Mystery Man", "Huh!?$RM-me?"),
                ("Titus", "There is no one here but you!"),
                ("Mystery Man", "Oh come on......did I do something?"),
                (
                    "Titus",
                    "Did something, he says? Don't play innocent!!$RI know that you are the one$Rbinding Tita's heart!",
                ),
                ("Titus", "Release Tita this instant!!"),
                (
                    "Mystery Man",
                    "Haa......that's a matter between me and Tita-chan,$Rit has nothing to do with you, does it?",
                ),
                (
                    "Titus",
                    "How can it have nothing to do with me!!$RI am telling you not to do strange things to my precious sister!!",
                ),
                (
                    "Mystery Man",
                    "Oh dear......so you're Tita-chan's big brother......$RWell, that's a blunder on my part......",
                ),
                (
                    "Mystery Man",
                    "Let me introduce myself properly, Big Brother!$RI've always been on friendly terms with Tita-chan!",
                ),
                (
                    "Mystery Man",
                    "Hehehehehe......I'm just a greenhorn, but please keep me in mind from now on.",
                ),
                (
                    "Titus",
                    "I have no obligation to be called 'Big Brother' by you!",
                ),
                (
                    "Titus",
                    "Besides, you are not on friendly terms with Tita!!!",
                ),
                ("Emil", "Titus......calm down a little more......"),
                ("Titus", "Be quiet!!"),
                (
                    "Titus",
                    "As far as I am concerned, you are no different from him!!",
                ),
                ("Emil", "W-wait, me......"),
                ("Marsha", "Hey, Titus!$RYou're going too far!!"),
                (
                    "Titus",
                    "Hmph!!$RThe one who put my precious sister in that state is right in front of us!",
                ),
                (
                    "Mystery Man",
                    "Ehehehehe......a falling out among friends?$RI was alone here, so I envy a falling out among friends.",
                ),
                (
                    "Mystery Man",
                    "But I think there are things you can and can't say, you know......",
                ),
                ("Mystery Man", "Right?$RBig. Bro. ther♪"),
                (
                    "Titus",
                    "Be quiet!!!$RShut up and let go of my sister right now!!",
                ),
                ("Mystery Man", "Ooh, scary♪"),
                (
                    "Mystery Man",
                    "Anyway, you keep going on and on about your sister, so noisy♪",
                ),
                (
                    "Mystery Man",
                    "Big Brother, you tell me not to bind her,$Rbut aren't you the one who binds Tita-chan more than anyone?",
                ),
                ("Titus", "--!!?"),
                ("Titus", "Y-you......let you keep talking and--!!"),
                (
                    "Belial",
                    "Titus, calm down!$RDon't fall for a cheap provocation!!",
                ),
                (
                    "Titus",
                    "If it has come to this, I will make you let go of Tita by force!",
                ),
                ("Mystery Man", "Gwaaaaaah......!!!"),
                ("Emil", "D-did we get him......?"),
                ("Mystery Man", "Gh......"),
                ("Mystery Man", "Kekekekekekekekekekekeke!!!!"),
                ("Mystery Man", "You did it!"),
                (
                    "Mystery Man",
                    "You did it! You did it! You did it! You did it! You did it! You did it!",
                ),
                (
                    "Mystery Man",
                    "You did it! You did it! You did it! You did it! You did it! You did it!$RYou did it! You did it! You did it! You did it! You did iiiit!!!!",
                ),
                (
                    "Mystery Man",
                    "Payback! Payback! Payback! Payback! Payback!!!$RPaybaaaaaaaaaaaaaaaaaaaaaack!",
                ),
                (
                    "R'lyeh",
                    "S-something's wrong with him......!$RHis power is greater than a moment ago......!!",
                ),
                (
                    "Belial",
                    "Don't tell me......he absorbed Titus's attack just now!?",
                ),
                ("Titus", "W-what!?"),
                (" ", "--Please, do not hurt each other any more."),
                ("Emil", "Tita!?"),
                ("Tita", "It seems I was pulled here by this person's power."),
                (
                    "Mystery Man",
                    "Ti......ta......chan......$RTita-chan......came for me......",
                ),
                ("Emil", "Dangerous!$RStay back, Tita!"),
                ("Tita", "No, I will not stay back.$RIt is all right."),
                (
                    "Tita",
                    "Surely, this dimension has simply eaten away at his spirit.$RI can feel that a kind heart still remains deep inside.",
                ),
                ("Tita", "Say, why are you holding me here?"),
                (
                    "Mystery Man",
                    "Hehe......hehehe......!$RTita-chan is talking to me......!",
                ),
                (
                    "Mystery Man",
                    "Hehehe......hehehehehehe......!$RTita-chan really is kind!",
                ),
                ("Mystery Man", "Tita-chan, you remember$Rme, don't you?"),
                (
                    "Mystery Man",
                    "I was......originally an insect.$REveryone found me creepy and hated me.",
                ),
                (
                    "Mystery Man",
                    "That kind of insect......$RYou can pretty much imagine what kind, right?",
                ),
                (
                    "Mystery Man",
                    "Then one day,$RI wandered into Tita-chan's room.",
                ),
                (
                    "Mystery Man",
                    "I was used to being hated,$Rand used to being mistreated.",
                ),
                (
                    "Mystery Man",
                    "--But you were different.$RYou held my body, as small as a human hand,$Rand gently put me outside.",
                ),
                (
                    "Mystery Man",
                    "After that, I went to look at your room every day.",
                ),
                (
                    "Mystery Man",
                    "I watched every day,$Rbut my feelings never reached Tita-chan.",
                ),
                (
                    "Mystery Man",
                    "I came to think it was all because of this form!",
                ),
                (
                    "Mystery Man",
                    "Every time I saw you, my feelings for Tita-chan and$Rmy wish to become human grew bigger and bigger and bigger.",
                ),
                (
                    "Mystery Man",
                    "In the middle of that, a warrior passing nearby found me.$RBefore I knew it, I was here.",
                ),
                ("Mystery Man", "But I was delighted when I saw my form!"),
                (
                    "Mystery Man",
                    "I can't see my own face, but I had become able$Rto walk on two legs, which I had longed for so much!",
                ),
                ("Mystery Man", "Now, Tita!!$RStay here with me!"),
                ("Mystery Man", "Come on! Hurry, come over here!"),
                ("Tita", "--No.$RI cannot go there."),
                ("Mystery Man", "Wha!?"),
                (
                    "Tita",
                    "I must return to where I belong.$RSo I cannot stay in this dimension with you......",
                ),
                (
                    "Tita",
                    "The depth of your affection,$Rthat someone cared for me so much......I will not forget it.",
                ),
                ("Tita", "Please, won't you understand?"),
                ("Mystery Man", "Why!"),
                (
                    "Mystery Man",
                    "Why! Why! Why! Why! Why!$RWhy! Why! Why! Why! Why! Why!",
                ),
                ("Mystery Man", "Damn it!"),
                (
                    "Mystery Man",
                    "Damn it! Damn it!! Damn it!!!$RDamn it! Damn it!! Damn it!!! Damn it!!!!",
                ),
                (
                    "Mystery Man",
                    "If it comes to this, I'll lock all of you$Rin this dimension!!",
                ),
            ]),
        ],
    },
    // 34. 10010720: Tower lobby -> Titus's lab (90000395)
    // opens with the end of the mystery man fight in the other dimension
    Step {
        events: &[TOWER_LOBBY],
        beats: &[Say(&[
            ("Mystery Man", "Guuuh!!"),
            ("Emil", "We did it......!"),
            ("Titus", "--!?$RThese are \"Heart Fragments\"!?"),
            (
                "Emil",
                "Surely the power of this person's feelings$Rdrew Tita's \"Heart Fragments\" to him......",
            ),
            (" ", "The \"Heart Fragments\" were absorbed into Tita."),
            (
                "Tita",
                "My \"heart\" is filling up more than ever before......$RThis feeling, it has been so long......",
            ),
            ("Mystery Man", "Guh......"),
            (
                "Mystery Man",
                "I got the two-legged form,$Rand even gathered the \"Heart Fragments\"......and it's still no good......",
            ),
            (
                "Marsha",
                "It's painful when your feelings don't get through......$RI understand that so well......",
            ),
            (
                "Marsha",
                "But you know, isn't it not a matter of appearance, but of the state of the heart?",
            ),
            (
                "Tita",
                "You have such great affection$Rthat you can think of someone across dimensions.",
            ),
            (
                "Tita",
                "I think it is wonderful$Rto be able to express your feelings so honestly.",
            ),
            ("Tita", "Thank you for thinking of me$Rso much."),
            ("Tita", "--But."),
            (
                "Tita",
                "I must go to where I should be.$RYou must go to where you should be.$RI think the best thing is to return to our true places.",
            ),
            (
                "Mystery Man",
                "Kuh......please......please......!$RDon't say that......!",
            ),
            ("Mystery Man", "I don't want to......I don't want to......"),
            (
                "Tita",
                "I am sorry......$RPlease let me return to where I must go back to.",
            ),
            ("R'lyeh", "Aaah! That's it, I can't take it anymore!!"),
            ("R'lyeh", "Yeah, you are creepy!$RAs creepy as it gets!!"),
            ("Belial", "H-hey, R'lyeh!?"),
            ("R'lyeh", "--But!!"),
            (
                "R'lyeh",
                "Feelings for a person crossing dimensions is amazing!$RListening to this story, I honestly thought it was amazing!",
            ),
            (
                "R'lyeh",
                "If you lose your spirit, what am I supposed to praise you for!$RThe person you cared for across dimensions$Rcame here herself to ask you to let go!",
            ),
            (
                "R'lyeh",
                "You!$RAre you saying you can't grant the wish of the person you love?",
            ),
            (
                "R'lyeh",
                "If you really care for Tita,$Rat least at the end, look cool properly!!",
            ),
            ("Mystery Man", "......$R............"),
            ("Mystery Man", "..................Got it......"),
            (
                "Mystery Man",
                "If you put it that way, all I can do is let go......",
            ),
            (
                "Mystery Man",
                "Tita-chan......$RI know it isn't cool,$Rafter going this far,$Rbut I'll stop pulling on your heart now.",
            ),
            ("Mystery Man", "Even though it's lonely......"),
            ("Tita", "Thank you."),
            (
                "Mystery Man",
                "Titus, I'm sorry for saying awful things to you too.$RPlease take care of Tita-chan.",
            ),
            (
                "Titus",
                "Hmph!!$ROf course, even without you telling me, as long as I draw breath,$RI will not let any unknown man come near her!",
            ),
            ("Titus", "Including that one called Emil over there!"),
            ("Emil", "What!? Me too......!?"),
            ("Mystery Man", "Ahaha, rough for you too, Emil......"),
            (
                "Mystery Man",
                "......Well then, I'll be going now......$RTita-chan, goodbye.",
            ),
            ("Tita", "Goodbye, please take care."),
            ("Titus", "......He is gone."),
            ("Titus", "Phew, we can rest easy now......right."),
            ("Titus", "Now, Tita, come back to your body."),
            ("Tita", "Yes, Brother♪"),
            ("Emil", "So Tita will be back to normal now......!"),
            ("Emil", "Okay, let's go to Titus's laboratory!"),
            (
                "Titus",
                "Tita......there's nothing to worry about anymore.$RNow, come back home in peace.",
            ),
            (
                "Tita",
                "Phew......this fits better than before, doesn't it? ♪",
            ),
            (
                "Emil",
                "Tita......this time you're really back for good, right?",
            ),
            ("Tita", "Yes ♪$REmil, I'm home."),
            ("Emil", "Thank goodness......thank goodness......!"),
            ("Emil", "Then let's go keep our promise to Titania Dragon!"),
            ("Tita", "A promise?"),
            (
                "Emil",
                "Yeah!$RTitania Dragon wanted to see you too!$RI promised I'd bring you to him once you came back ♪",
            ),
            ("Tita", "Oh my!"),
            (
                "Tita",
                "That Titania Dragon ♪$RHe never changes, does he? ♪",
            ),
            ("Emil", "Then let's go see Titania Dragon!"),
            (
                "Emil",
                "Titania Dragon!$RTita's back! I brought her like I promised ♪",
            ),
            ("Titania Dragon", "Big sis Tita!$RWelcome back!"),
            ("Tita", "Titania Dragon, I'm home ♪"),
            (
                "Tita",
                "The reason I was able to come back$Ris thanks to you, Titania Dragon ♪",
            ),
            ("Tita", "Thank you so very much."),
            ("Titania Dragon", "Hehehehe ♪"),
            (
                "Titania Dragon",
                "I'm glad I could help you, big sis Tita!$RDo you think I paid you back a little?",
            ),
            ("Tita", "Paid me back?"),
            ("Titania Dragon", "Yeah."),
            (
                "Titania Dragon",
                "When I couldn't go outside anymore, I was in this shape myself,$Rand it was such a shock, and the important people were so considerate$Rthat they hardly ever talked with me......",
            ),
            (
                "Titania Dragon",
                "──That's when big sis Tita$Rstarted looking after me.",
            ),
            ("Titania Dragon", "Your smile back then saved me so much ♪"),
            ("Tita", "Oh my!$RThat's all it was?"),
            (
                "Tita",
                "I never thought of it as looking after you.$RI was simply looking forward to seeing you ♪",
            ),
            (
                "Titania Dragon",
                "But now you're going off on adventures$Rwith Emil and the others......aren't you?",
            ),
            (
                "Tita",
                "Yes!$RI'll go on lots of adventures to make up for the time I was away ♪",
            ),
            ("Tita", "......Oh, oh my........."),
            ("Titus", "Wh──at!?"),
            ("Emil", "Tita, are you okay!?"),
            (
                "Tita",
                "Yes......$RThis feeling is different from the earlier ones......so I think I'm all right.",
            ),
            ("Tita", "It's just that I've suddenly gotten so tired......"),
            (
                "Tita",
                "......I'm sorry, everyone.$RIt's been so long since I moved my body,$RI seem to tire very easily......",
            ),
            ("Titus", "Then you'd better recover properly, hadn't you?"),
            (
                "Tita",
                "In this state, I don't think I can go on adventures.",
            ),
            (
                "Tita",
                "......I finally got to meet everyone, and now I have to recuperate......",
            ),
            ("Emil", "Rest up well and get better soon, okay!"),
            ("Tita", "Yes, you're right."),
            (
                "Tita",
                "......Titania Dragon, let's talk a lot$Rto make up for the time we couldn't talk ♪",
            ),
            ("Titania Dragon", "Yeah ♪"),
            ("Tita", "Um......Emil........."),
            ("Emil", "Hm?"),
            (
                "Tita",
                "I'm sure you'll head out on adventures again, though......",
            ),
            ("Tita", "......Please come visit me once in a while?"),
            ("Emil", "Yeah.$RI'll definitely come!"),
            (
                "Tita",
                "Hehe, if you come to see me,$RI'll have something to look forward to even in bed ♪",
            ),
            ("Tita", "Well then, everyone, until we meet again."),
        ])],
    },
    // 35. 10010730: Tower lobby -> Titus's lab (90000395)
    Step {
        events: &[TOWER_LOBBY],
        beats: &[
            Say(&[
                ("Emil", "Hi, Tita, I came to visit!$RHow are you feeling?"),
                ("Tita", "Emil, and everyone too! Welcome ♪"),
                ("Tita", "My body is all better now ♪ I'm in great shape."),
                ("Tita", "Look, see? ♪"),
                ("R'lyeh", "Haha, you really look fully recovered!"),
                ("Tita", "Yes! Now I can go on adventures with all of you ♪"),
                (
                    "Emil",
                    "All right! Then let's head out on an adventure right away!",
                ),
                ("Belial", "......"),
                ("Belial", ".........$RIt just occurred to me......"),
                ("R'lyeh", "What!? Are you going to spoil such a nice mood?"),
                ("Belial", "No......I don't mean to spoil it......"),
                (
                    "Belial",
                    "Look, the Dominion Dragon told us, remember?$R\"What you seek lies in the world of light.\"",
                ),
                (
                    "Belial",
                    "If that meant Tita, then we've happily$Rgotten what we were seeking――Tita――back.$RWhich means......",
                ),
                (
                    "Emil",
                    "――Ah, I see.$RWe've already achieved our goal......",
                ),
                (
                    "Tita",
                    "Does that mean I can't go on adventures with everyone......?",
                ),
                ("Titus", "Oh......Tita......please don't be so sad......!"),
                (
                    "Titus",
                    "Hey Emil, isn't there some purpose for an adventure?",
                ),
                (
                    "Emil",
                    "Whaaat!? You can't just say that out of nowhere......!",
                ),
                ("Titus", "Honestly......"),
                ("Titus", "<name>, do you have any good ideas?"),
            ]),
            Ask {
                q: "Do you have any good ideas?",
                opts: &["Let's go ask Titania Dragon"],
                yes: &[
                    (
                        "Emil",
                        "I see! Titania Dragon might really$Rgive us a good goal for an adventure!",
                    ),
                    ("Titus", "All right, then let's go to Titania Dragon!"),
                ],
                no: &[],
            },
        ],
    },
    // 36. 10010740: Tower lobby -> Titania Dragon's room (90000395)
    Step {
        events: &[TOWER_LOBBY],
        beats: &[Say(&[
            ("Titania Dragon", "Oh, everyone, welcome ♪"),
            (
                "Titania Dragon",
                "Big sis Tita, you look like you're in good shape too!",
            ),
            ("Tita", "Yes, that's thanks to you, Titania Dragon ♪"),
            (
                "Emil",
                "By the way, Tita's heart has come back, but there's still$Ra Tita on Tiny Island. Why is that?",
            ),
            (
                "Titania Dragon",
                "That's probably something like big sis Tita's lingering thoughts.",
            ),
            (
                "Titania Dragon",
                "So it doesn't mean her heart is still left$Ron Tiny Island, so don't worry ♪",
            ),
            (
                "Emil",
                "Th-thank goodness......I thought every time she disappeared$RI'd have to keep going all the way there......",
            ),
            (
                "Titania Dragon",
                "Haha ♪ Anyway, now we can finally go on adventures together ♪",
            ),
            (
                "Emil",
                "Yes, that's right, but......$RRight now we have no purpose for an adventure......and we don't know what to do.",
            ),
            ("Emil", "Titania Dragon, is there anything fun we could do?"),
            (
                "Titania Dragon",
                "Hmm, until I came to the El Ciel tower,$RI was in that cramped room the whole time......$RHmm......",
            ),
            ("Titania Dragon", "......$R............"),
            (
                "Titania Dragon",
                "............Maybe this is a good opportunity......",
            ),
            ("Emil", "Did he think of something?"),
            (
                "Titania Dragon",
                "Yeah.$REmil......you've been busy with the Dominion world$Rand with Tita until now.",
            ),
            (
                "Titania Dragon",
                "Isn't it about time you went on an adventure$Rto recover your own......your own memories?",
            ),
            (
                "Emil",
                "Something about me......$RMy past, from before I met everyone......huh.",
            ),
            (
                "Emil",
                "It's true, I've been so busy all this time$Rthat I still haven't remembered anything......",
            ),
            ("Emil", "Does Titania Dragon know something?"),
            (
                "Titania Dragon",
                "I think there are things I know that Emil doesn't.",
            ),
            (
                "Marsha",
                "(......Titania Dragon knows an Emil that we don't know?)",
            ),
            ("Emil", "I......"),
            ("Emil", "I want to know! About myself!"),
            ("Marsha", "......Emil."),
            ("Marsha", ".........$R.............."),
            ("Emil", "......Marsha?"),
            (
                "Marsha",
                "――No, it's nothing.$RI just felt a little scared, that's all......",
            ),
            ("Emil", "Scared?"),
            (
                "Marsha",
                "It's......strange, isn't it. There's no reason for it......",
            ),
            (
                "Marsha",
                "It's just that if Emil remembers everything,$RI feel like Emil wouldn't be Emil anymore......",
            ),
            ("Emil", "Marsha......"),
            (
                "Emil",
                "It's okay. No matter what happens, no matter what past I have, I'm still me.",
            ),
            ("Marsha", "I see......you're right!"),
            (
                "Marsha",
                "It's fine, don't mind me.$RIf Emil says he wants to know about himself, we'll help too.",
            ),
            ("Marsha", "Right! Everyone?"),
            (
                "R'lyeh",
                "Of course!$RYou helped us with the Dominion world too,$Rso now it's our turn to help you ♪",
            ),
            (
                "Belial",
                "Yeah, it might seem like a cheap way to repay you,$Rbut I'll lend a hand too!",
            ),
            ("Lily", "Emil is a comrade. I'll help too."),
            (
                "Titus",
                "......Only for what happened with Tita,$RI can't help but be grateful to Emil.$RI'll help as well.",
            ),
            ("Tita", "My adventure can't begin without Emil ♪"),
            ("Emil", "Everyone......thank you."),
            ("Titania Dragon", "Looks like it's settled."),
            (
                "Titania Dragon",
                "I can't teach you much directly,$Rbut there's a place I'd like you to go first.",
            ),
            ("Titus", "A place you want us to go?"),
            (
                "Titania Dragon",
                "Yeah. When you entered the Titania world,$Ryou must have seen a place where a huge hole was gaping open.$RI'd like you to go there first.",
            ),
            (
                "Lily",
                "A hole......that place where the flow of energy is distorted?",
            ),
            ("Titania Dragon", "You figured it out well, that's right."),
            ("Marsha", "But if so, isn't it dangerous to get close?"),
            (
                "Titania Dragon",
                "No, as long as you don't go inside the hole, it's safe to get near.",
            ),
            (
                "Emil",
                "Oh, so it's safe to get close.$RIf that's the case, let's go take a look right away!",
            ),
            ("Titania Dragon", "Yeah, have a safe trip ♪"),
            (
                "Emil",
                "This is what Titania Dragon was talking about, right?",
            ),
            (
                "Emil",
                "I still can't believe a place like this exists in the world......",
            ),
            ("Titania Dragon", "......Looks like you've arrived!"),
            (
                "R'lyeh",
                "So, how does a place like this have anything to do with Emil?",
            ),
            (
                "Titania Dragon",
                "It's not directly related, but......$RBut Emil's adventure began here.",
            ),
            ("Emil", "It began?"),
            (
                "Titania Dragon",
                "――Yeah.$RThis is the scar left by something called the \"Whale\" eating it......",
            ),
            ("Marsha", "A whale? It eats the ground!?"),
            (
                "Titania Dragon",
                "Saying it eats the ground is not quite right.",
            ),
            (
                "Titania Dragon",
                "The \"Whale\" eats space itself.$RThat's why this hole became a void of nothingness.",
            ),
            (
                "Belial",
                "A whale that eats space......I've never heard of such a creature.",
            ),
            (
                "Titania Dragon",
                "The DEM world seems to have suffered a lot, but the Titania world$Rwas held back with damage only to this place.",
            ),
            (
                "Titania Dragon",
                "The DEM world, which suffered enormous damage from the \"Whale\",$Rthought that if things went on like this they'd have no place to live,$Rso they began invading other worlds.",
            ),
            (
                "Belial",
                "So that's how it was......$RThat's why the war between DEM and the Dominion broke out.",
            ),
            ("Titania Dragon", "Yeah, that's right."),
            (
                "Titus",
                "Still, such a preposterous story......even I, a Titanian, am hearing it for the first time.",
            ),
            (
                "Titania Dragon",
                "The important people decided to keep it secret$Rbecause everyone would panic.",
            ),
            (
                "Titus",
                "I see......so, did they manage to defeat this \"Whale\"?",
            ),
            (
                "Titania Dragon",
                "When I came to the Titania world, I tried hard to stop it too,$Rbut I got beaten back......$RAnd having used up all my strength, I ended up in this form......",
            ),
            (
                "Titania Dragon",
                "The Whale is still alive, but it's sealed now, so it's fine.",
            ),
            (
                "R'lyeh",
                "Huh......but if it could be sealed, that's a good thing, isn't it?",
            ),
            ("Titania Dragon", "......That's not good at all."),
            (
                "Titania Dragon",
                "The one who sealed the \"Whale\" is Emil Dragon.",
            ),
            (
                "Marsha",
                "Emil Dragon......the dragon who guards the Emil world, right?",
            ),
            (
                "Titania Dragon",
                "Yeah. Emil Dragon, the strongest of the world guardians,$Rbecame the keystone of the seal inside the \"Whale\",$Rand that's how its activity is barely held down.",
            ),
            ("Titania Dragon", "If only I had been stronger......"),
            ("R'lyeh", "Ah......that's, um......sorry......"),
            (
                "Titania Dragon",
                "......No, don't worry about me, it's fine.",
            ),
            (
                "Titania Dragon",
                "More importantly, Emil, listen carefully.",
            ),
            (
                "Titania Dragon",
                "Meeting Emil Dragon, who is inside that \"Whale\",$Rwill be the key to knowing yourself.",
            ),
            (
                "R'lyeh",
                "That \"Whale\" is sealed and quiet, right?$RThen let's go take a look! Titania Dragon, you can$Rdo it, right? ♪",
            ),
            ("R'lyeh", "We're coming to your room now, so thanks!"),
            ("Titania Dragon", "――Huh!?  Wha! Wait a min──ute!!"),
            ("R'lyeh", "Let's go ♪ Let's go ♪"),
        ])],
    },
    // 37. 10010750: Tower lobby -> Titania Dragon's room (90000395)
    Step {
        events: &[TOWER_LOBBY],
        beats: &[
            Say(&[
                ("R'lyeh", "We're back ♪ Okay! Send us off!"),
                (
                    "Titania Dragon",
                    "You can't just say that suddenly, I can't do it～......$RLike with big sis Tita, I can send you by connecting$Rto someone bound to you by a strong bond, though?",
                ),
                (
                    "Titania Dragon",
                    "But I don't think there's anyone at that devoured ECO Town$Rwho you all knew......",
                ),
                (
                    "Marsha",
                    "Huh, but <name>......$RI think you went to ECO Town, didn't you?",
                ),
                (
                    "Titania Dragon",
                    "What, you've been to ECO Town!?$RIf there's someone you became close with there,$Rmaybe I can send you to ECO Town......!",
                ),
                (" ", "<name> told them about meeting$RHerschel in ECO Town."),
                ("Tita", "Herschel......!$RThat can't be......Father......!"),
                (
                    "Titus",
                    "Come to think of it, you said before that you'd met the old man.",
                ),
                (
                    "Titus",
                    "To think it would connect like this, of all places......",
                ),
                (
                    "Titania Dragon",
                    "If he's your father, that bond is enough to send you, I think.",
                ),
                (
                    "Tita",
                    "Titania Dragon, please do it!$RI want to see Father one more time......!",
                ),
                (
                    "Titania Dragon",
                    "Yeah, understood......but I don't know the state$Rof ECO Town now either. Be careful when you get there, okay?",
                ),
                ("Emil", "Yeah, got it, Titania Dragon!"),
                (
                    "Titania Dragon",
                    "Then here we go. Everyone, close your eyes.",
                ),
                ("Emil", "This is......ECO Town?"),
                ("Marsha", "What a beautiful sandy beach......!"),
                ("Tita", "Ah......!"),
                ("Tita", "Look, Brother! That man over there......!"),
                ("Titus", "Yeah......let's go see!"),
                ("Herschel", "Hm, it's quite lively today......"),
                ("Titus", "Old man......"),
                ("Tita", "Father......?"),
                ("Herschel", "Wha──!!!?"),
                (
                    "Herschel",
                    "You two......can it be......Titus and Tita......?",
                ),
                (
                    "Titus",
                    "To think that after searching so hard without finding you,$Rwe'd find you so easily in such an unexpected way......",
                ),
                (
                    "Herschel",
                    "Wh-why are Titus and Tita here......?$R......No, but in this world that can't be......",
                ),
                ("Tita", "Father, what's the matter?"),
                (
                    "Herschel",
                    "This world is an isolated dimension.$RChanges happening here have been unthinkable until now.",
                ),
                (
                    "Herschel",
                    "Let alone my son and daughter coming to visit, that's too convenient.",
                ),
                (
                    "Titus",
                    "I see......you can't believe our very existence......",
                ),
                (
                    "Titus",
                    "I'd like you to somehow believe us, but how on earth......",
                ),
                (
                    "Herschel",
                    "I don't want to doubt something with the faces of my son and daughter, either......$RBut I've been in this place so long$Rthat I can't simply believe you.",
                ),
                ("Herschel", "However, if you two are not illusions......"),
                (
                    "Herschel",
                    "――I'd like to see a keepsake from the old days again after so long.",
                ),
                (
                    "Tita",
                    "A keepsake from the old days......Brother, do you have any idea?",
                ),
                ("Titus", "......Sorry, I have no clue......"),
                (
                    "Titus",
                    "But if we go back to El Ciel, there should be quite a few$Rpeople who were on friendly terms with the old man.",
                ),
                (
                    "Tita",
                    "In that case, if we ask around in El Ciel, we might find out something ♪",
                ),
                (
                    "Emil",
                    "Then let's go back to El Ciel once.$RLet's split up and ask lots of people.",
                ),
                (
                    "Titus",
                    "Right, that might be best.$RI'll check the places I can think of myself.",
                ),
                (
                    "Titus",
                    "<name>, Tita has just recovered from illness.$RCould you stay with Tita?",
                ),
            ]),
            Ask {
                q: "Could you stay with Tita?",
                opts: &["Leave Tita to me"],
                yes: &[
                    ("Tita", "<name>, I'm counting on you ♪"),
                    (
                        "Emil",
                        "Okay, then let's look for the keepsake in El Ciel!$RWhen we've gathered everything, we'll meet at Titania Dragon's place!",
                    ),
                ],
                no: &[],
            },
        ],
    },
    // 38. 10010760: ニアナ Niana (11002424)
    Step {
        events: &[NIANA],
        beats: &[Say(&[
            ("Tita", "Miss Niana, it's been a while ♪"),
            (
                "Niana",
                "Well, Tita dear, it's been a while! What brings you here today?",
            ),
            (
                "Tita",
                "I'm looking for a keepsake of Father's.$RMiss Niana has known Father for a long time,$Rso I thought you might have something ♪",
            ),
            (
                "Niana",
                "A keepsake of Herschel's? Let me think......$RHmm............$R......",
            ),
            (
                "Niana",
                ".........Oh, now that you mention it, this is from long ago,$Rbut Herschel once donated some clothes to me.$RHand-me-downs from his own children, since they wouldn't wear them anymore.",
            ),
            ("Tita", "Oh my! Could they be my and Brother's clothes?"),
            (
                "Niana",
                "I gave them to a boy who lives in lower El Ciel,$Rbut I wonder if he still has them...... Could you go ask him?",
            ),
            ("Tita", "Understood! Miss Niana, thank you ♪"),
            ("Tita", "Then <name>,$Rlet's go to lower El Ciel together ♪"),
        ])],
    },
    // 39. 10010770: 前途多難な少年 Boy with a Difficult Road Ahead (11002307)
    // the "Received the clothes" line is left out: the code gives no such item
    Step {
        events: &[BOY],
        beats: &[
            Say(&[
                (
                    "Boy with a Difficult Road Ahead",
                    "Phew～!!$RLooking down from here always makes me go all woozy......",
                ),
                ("Tita", "Hello ♪ What are you doing?"),
                (
                    "Boy with a Difficult Road Ahead",
                    "Hm? Hehehe, this is a ritual to become an adult......",
                ),
                (
                    "Boy with a Difficult Road Ahead",
                    "Ohhhh, I'm getting woozy......!$RI can't say what from, but I'm getting woozy......!",
                ),
            ]),
            Ask {
                q: "What will you do?",
                opts: &["Talk about Herschel's keepsake"],
                yes: &[
                    (
                        "Boy with a Difficult Road Ahead",
                        "The clothes of Herschel's that Niana gave me......?",
                    ),
                    (
                        "Boy with a Difficult Road Ahead",
                        "......Ah, I might have gotten them!$RThey seem to be clothes made by some famous person, and it'd be a waste,$Rso I've kept them carefully.",
                    ),
                    (
                        "Tita",
                        "I'm sorry to ask, but could you give those clothes to us?",
                    ),
                    (
                        "Boy with a Difficult Road Ahead",
                        "Hmm, well, I got them for free anyway, so sure!",
                    ),
                    ("Tita", "Thank you so much ♪"),
                    (
                        "Tita",
                        "I don't know if this will really be enough, though......$RLet's go back to Titania Dragon once ♪",
                    ),
                ],
                no: &[],
            },
        ],
    },
    // 40. 10010780: Tower lobby -> Titania Dragon's room (90000395), Emil
    Step {
        events: &[TOWER_LOBBY],
        beats: &[
            Say(&[
                ("Emil", "Oh, <name>!$RSo? Did you find anything?"),
                (
                    "Titus",
                    "I couldn't find anything that seemed connected to the old man......$RSorry.",
                ),
                (
                    "Tita",
                    "Brother, <name> and I$Rwent looking and found something ♪",
                ),
                (
                    " ",
                    "Handed over the children's clothes donated by Herschel.",
                ),
                ("Titus", "Oh, as expected of <name> and my sister!"),
                (
                    "Titus",
                    "But these clothes......what a memory.$RThese are clothes the old man made for me when I was little, aren't they?$RWhere on earth did you get such a thing......no, never mind that now.",
                ),
                (
                    "Titania Dragon",
                    "Looks like you're ready.$RI've figured out where the dimension of the ECO Town you visited is,$Rso you can go by the flying castle. I'll guide you ♪",
                ),
                ("Emil", "Thank you, Titania Dragon!"),
                (
                    "Emil",
                    "Then everyone, let's go to the flying castle! Let's set off right away!",
                ),
                ("Tita", "Father, we're back ♪"),
                (
                    "Herschel",
                    "Hm......you came again?$RBeing shown illusions of my son and daughter over and over is hard to bear......",
                ),
                (
                    "Titus",
                    "It's all right, old man. We're not illusions.$RAs proof......look at this.",
                ),
                (" ", "Showed Herschel the clothes of memory."),
                ("Herschel", "Th-this is......! It can't be, how......"),
                (
                    "Tita",
                    "Father, do you believe now that we're not illusions$Rbut the real ones?",
                ),
                ("Herschel", "......$R.........$R............"),
                (
                    "Herschel",
                    "......Yes, I believe you.$RTitus, Tita......you've grown.",
                ),
                ("Tita", "Father......!"),
                (
                    "Herschel",
                    "Haha......if I'd stayed trapped in this world like this,$Ryou two would have ended up older than me......",
                ),
                (
                    "Herschel",
                    "But coming to a place like this......surely you didn't$Rcome just to look for me?",
                ),
                (
                    "Herschel",
                    "Now that I know you're the real ones, I won't spare my help.",
                ),
                ("Emil", "Thank you, actually......"),
                (" ", "Emil told him about the Whale and Emil Dragon"),
                (
                    "Herschel",
                    "A whale that eats space itself......$RIt is a preposterous story, but it does explain why$Rthis place alone became a closed-off dimension.",
                ),
                ("Emil", "What do you mean?"),
                (
                    "Herschel",
                    "One day, ECO Town was struck by a strange phenomenon.$RAll the residents here, myself included, without exception$Rbecame unable to leave ECO Town.",
                ),
                (
                    "Herschel",
                    "But the residents of ECO Town don't even seem to care,$Rand just keep repeating the same things day after day.",
                ),
                (
                    "Herschel",
                    "I thought ECO Town had been thrown into some other dimension,$Rand that the residents had gone strange because of its effects.",
                ),
                (
                    "Herschel",
                    "And this idea......turned into certainty when you appeared here$Rin the flying castle that crosses dimensions.",
                ),
                (
                    "Herschel",
                    "And to top it off, a whale......I have no choice but to believe it.",
                ),
                (
                    "Titus",
                    "Come to think of it, when <name> told us earlier,$Rthey said something about Whale Rock or the like.",
                ),
                (
                    "Herschel",
                    "Yes. South of this town there's a place I call \"Whale Rock\".$RAs the name says, it's a giant rock shaped like a whale.",
                ),
                (
                    "Herschel",
                    "But before the dimension was split off, there was no such giant rock$Rin ECO Town......",
                ),
                (
                    "R'lyeh",
                    "In other words, \"Whale Rock\" is the very whale that ate space,$Rand Emil Dragon might be inside it......is that it?",
                ),
                (
                    "Herschel",
                    "Exactly. But that Emil Dragon is there......is$Rjust my guess.",
                ),
                ("Herschel", "Will you still go to \"Whale Rock\"?"),
            ]),
            Ask {
                q: "Will you still go to \"Whale Rock\"?",
                opts: &["Go to Whale Rock"],
                yes: &[
                    ("Emil", "Yes, I......want to know about myself......"),
                    (
                        "Herschel",
                        "......Understood. \"Whale Rock\" is a place I've been investigating all along.$RThere's surely a lot I can tell you.",
                    ),
                    ("Emil", "Thank you, that's a big help!"),
                    ("Titus", "Oh right, <name>."),
                    ("Titus", "About these clothes, would you take them?"),
                    (
                        "Titus",
                        "We brought them originally to make the old man believe us.$RThey've already served that purpose.",
                    ),
                    (
                        "Titus",
                        "They're too small for me to wear, but if tailored,$Ryou could wear them. Please put them to good use.",
                    ),
                    (
                        "Tita",
                        "I hear a granny named Marie, who is good at sewing,$Ris staying around the southeast of lower El Ciel ♪",
                    ),
                    ("Titus", "Oh! As expected of my sister!"),
                    (
                        "Titus",
                        "Then I'll leave the clothes with this Marie.$RPlease pick them up later.",
                    ),
                    (
                        "Herschel",
                        "Then I'll head to \"Whale Rock\" ahead of you.$RWhen you're ready, come to \"Whale Rock\".",
                    ),
                ],
                no: &[],
            },
        ],
    },
    // 41. 10010790: ハーシェル Herschel (11001906)
    // the abyss story field runs the rest: its scenes are the field's
    Step {
        events: &[HERSCHEL],
        beats: &[
            Say(&[
                ("Herschel", "Oh, you came."),
                (
                    "Herschel",
                    "Let me confirm, your goal is to meet \"Emil Dragon,\" who is sealing$Rthe whale from the inside, and hear about Emil's memories......$Rthat's right, isn't it?",
                ),
                ("Emil", "Yeah, that's right."),
                (
                    "Herschel",
                    "However, this is an extremely dangerous place......$RIt's still fine here, but from here on, powerful monsters$Rare roaming around.",
                ),
                (
                    "Herschel",
                    "......This is my last warning. Are you truly prepared to go on?",
                ),
                ("Emil", "Powerful......monsters......"),
                ("Emil", "......$R.................."),
                (
                    "Marsha",
                    "Honestly! Why are you making such a serious face!$RIf you're holding back on our account at this point, I'll get angry, you know?",
                ),
                (
                    "Belial",
                    "Right. If Emil says he's going, we'll stick with you to the end.$RWe owe you that much......and even setting that aside.",
                ),
                (
                    "R'lyeh",
                    "Nothing ventured, nothing gained, as they say.$RIf we tucked our tails and went home just because it's dangerous, we'd never get anywhere, right?",
                ),
                ("Lily", "Emil is a comrade. I'm going too."),
                (
                    "Titus",
                    "Emil, you took Tita back from the clutches of evil.$RNow I'll lend my strength to take your memories back.$REven if you refuse.",
                ),
                (
                    "Tita",
                    "I finally got to go on adventures, too ♪$RIf it's an adventure for Emil's sake, there's no adventure$RI could work harder at ♪",
                ),
            ]),
            Ask {
                q: "What will you do?",
                opts: &["I'll help Emil too"],
                yes: &[
                    (
                        "Emil",
                        "Marsha......Belial......R'lyeh......Lily......Titus......$RTita......<name>......!",
                    ),
                    ("Emil", "Everyone......thank you."),
                    ("Emil", "I'm going, I won't hesitate anymore!"),
                    ("Herschel", "Looks like it's decided."),
                    (
                        "Herschel",
                        "Then at least let me guide you as far as I know.$RAs your father, I should do a little family service.",
                    ),
                    ("Tita", "Father, I'm counting on you ♪"),
                    ("Herschel", "Hahaha! Rely on your father even more, Tita!"),
                    (
                        "Herschel",
                        "Ah, but Tita has grown up so beautifully......!",
                    ),
                    (
                        "Herschel",
                        "Oh right, you know ECO Town has a hot spring, don't you?$RThat hot spring has an effect that gives you energy.$RBy all means go take a bath, Tita! Heh heh......",
                    ),
                    ("Titus", "Old man......your face is going slack......"),
                    (
                        "Titus",
                        "You aren't thinking of peeking at Tita's bath, are you?$RIf you are, this time you won't live to see another day......!",
                    ),
                    ("Herschel", "Ha......hahaha......wh-what nonsense......"),
                    ("Herschel", "......Titus, your eyes aren't smiling......?"),
                    (
                        "Herschel",
                        "As Titus has grown, his feelings for Tita have also$Rgrown bigger than anyone's......Your father is worried......",
                    ),
                    ("Titus", "Hmph, that's none of your worry, old man."),
                    ("Emil", "A-ahaha......$RW-well then, let's go!!"),
                ],
                no: &[],
            },
        ],
    },
    // 42. 10010800: エミルドラゴン Emil Dragon (11001789)
    Step {
        events: &[EMIL_DRAGON],
        beats: &[Say(&[
            ("Emil", "You're......Emil Dragon......?"),
            (
                "Emil Dragon",
                "Oh, you finally made it! I got tired of waiting!$RI sensed a presence at the entrance and wondered if it might be you, and sure enough.$RAfter not a word for years, what in the world brings you here?",
            ),
            (
                "Emil Dragon",
                "......Well, trivial matters aside ♪ Good to have you back.",
            ),
            ("Tita", "Back......what do you mean by that?"),
            (
                "Emil Dragon",
                "Hm? What, Emil, haven't you told them anything?",
            ),
            (
                "Emil",
                "......Huh? Whaa? I don't follow what you're saying......",
            ),
            (
                "Emil Dragon",
                "Hey now, there's no need to be so flustered.$RI never ordered you to hide your identity in the first place,$Rand you were free to tell them, you know?",
            ),
            (
                "Emil",
                "W-wait a second!$RTell them what? I don't remember anything from before Marsha rescued me......",
            ),
            ("Emil Dragon", "Huh? What does that mean?"),
            (
                "R'lyeh",
                "Emil collapsed in the Frozen Mine shielding Tita$Rfrom Death's attack.",
            ),
            (
                "Titus",
                "And Tita revived him, not even caring if it shattered her heart......$RThat's what happened. And yet this guy......!",
            ),
            ("Belial", "That's not Emil's fault, though......"),
            (
                "Marsha",
                "After I saved Emil, by the time he woke up$REmil had already lost his memory.",
            ),
            (
                "Emil Dragon",
                "Haah......I see, no wonder I didn't hear a word from you.",
            ),
            (
                "R'lyeh",
                "Don't make us do all the talking and nod along by yourself!$RWho are you to Emil, anyway!",
            ),
            (
                "Emil Dragon",
                "Ah, sorry, but before I answer that question, let me peek$Rat this guy's memories for a moment.",
            ),
            (
                "Emil Dragon",
                "I have a duty to know the state of the outside world$Rsince he lost his memory.",
            ),
            ("Emil", "That means, um......?"),
            (
                "Emil Dragon",
                "Ah, it's only a moment and doesn't hurt at all. Just relax.",
            ),
            ("Emil Dragon", "..................$R............$R......"),
            (
                "Emil Dragon",
                "Hm, I see.$R..................$R............$R......",
            ),
            (
                "Emil Dragon",
                "──Wha, whoa, damn it!$RYou've met the Dominion Dragon!?",
            ),
            (
                "Emil Dragon",
                "Heh heh heh......and to think he sensed my scent and blasted you away,$Rthat guy is as shy as ever ♪",
            ),
            ("Lily", "Hm? I think that was a clear rejection......"),
            (
                "Emil Dragon",
                "Oh come on, there's no way that happens with him.$RYou know what they say, saying no really means yes, right?",
            ),
            ("Lily", ".................."),
            (
                "Emil Dragon",
                "Now then......I've got a rough grasp of the situation.$RAnyway, it's good that the outside world hasn't been$Raffected by the Whale yet.",
            ),
            ("Emil Dragon", "But......you really came at a good time."),
            ("Belial", "A good time?"),
            (
                "Emil Dragon",
                "Lately the Whale's power has been growing stronger.$RIf we don't take action soon, it'll become irreversible.",
            ),
            (
                "Emil Dragon",
                "But since I'm the keystone of the barrier, I can't leave here.",
            ),
            (
                "Emil Dragon",
                "So it means a lot that Emil, my avatar, and you who can move$Rhave come here at a time like this!",
            ),
            ("Emil", "I'm......Emil Dragon's avatar?"),
            ("Emil Dragon", "Ah......right, you've lost your memory."),
            (
                "Emil Dragon",
                "I'd rather not use such a forceful method, but......$RDon't hold it against me.",
            ),
            ("Emil", "Wh-what, what!?"),
            ("Emil", "......$R............$R.................."),
            ("Emil", "──N-no way......! Then I, because......!"),
            ("Marsha", "E-Emil......?"),
            ("R'lyeh", "Wh-what's wrong, Emil?"),
            ("Emil", "Waaaaaaaaaaaah!!!"),
            ("Marsha", "E-Emil!?"),
            ("Marsha", "Emil Dragon! What did you do to Emil!?"),
            (
                "Emil Dragon",
                "What did I do......I just made him remember everything.",
            ),
            (
                "Emil Dragon",
                "I expected it to go this far, and normally he should be$Rallowed to remember slowly, but......",
            ),
            (
                "Emil Dragon",
                "But if we don't hurry the whole world could be in danger.$RWe don't have time to wait around leisurely right now.",
            ),
            (
                "Emil Dragon",
                "Well, if you're worried, go after him and stay by his side until he calms down.",
            ),
            ("Marsha", "What did you say......!?"),
            ("Marsha", "Let's go! We can't leave Emil alone!"),
            ("Marsha", "Emil!"),
            ("Emil", "......Why, how......how could this......"),
            ("Tita", "Emi......l?"),
            ("Belial", "Hey, Emil!?"),
            ("Titus", "Vanished......? What's going on!?"),
            (
                "Lily",
                "Mm, I don't know.$RBut at least no vital signs of Emil can be found nearby.",
            ),
            ("Tita", "Brother, Emil......!"),
            (
                "Titus",
                "Tita, I understand how you feel, but calm down first.",
            ),
            (
                "R'lyeh",
                "If Emil is Emil Dragon's avatar, maybe we can ask$REmil Dragon and find out something?",
            ),
            (
                "Titus",
                "I see, you're right.$RLet's go back to Emil Dragon once.",
            ),
            ("Marsha", "Emil Dragon! Emil......Emil......!"),
            (
                "Emil Dragon",
                "H-hey now......coming back with such a look on your face,$Rwhat on earth happened?",
            ),
            ("Titus", "Emil vanished, as if swallowed by the darkness."),
            ("Emil Dragon", "Wha............!!"),
            (
                "Belial",
                "Is Emil safe?$RIf Emil is your avatar, can't you tell something?",
            ),
            ("Emil Dragon", "......Right, I can sense he's alive."),
            (
                "Emil Dragon",
                "If what you say is true, probably the power filling this space$Rresonated with Emil's soul, which lost its mental balance,$Rand sent him somewhere else.",
            ),
            ("Emil Dragon", "......But if so, that might be a bit bad."),
            ("Lily", "What do you mean, bad?"),
            (
                "Emil Dragon",
                "At worst, he's swallowed by evil power and running wild.$RHe might be in a dangerous state, out of his mind.",
            ),
            (
                "Titus",
                "In that case, we'll knock him back to his senses if we have to.$RCan't you tell where exactly he is?",
            ),
            (
                "Emil Dragon",
                "Unfortunately, it seems he's shut his heart completely.$RWhile Emil's heart is closed, I can't find out his exact location,$Rbut......I can tell his rough position.",
            ),
            (
                "Marsha",
                "You can tell? Hurry up and tell us, Emil Dragon!$RIf anything happens to Emil......!",
            ),
            ("Emil Dragon", "Hey now, calm down a little......geez."),
            (
                "Emil Dragon",
                "All right, I'll follow his presence, so wait a moment.",
            ),
            ("Emil Dragon", "......$R............$R.................."),
            ("Emil Dragon", "..................Hm? This is......"),
            ("Titus", "Did you find something?"),
            (
                "Emil Dragon",
                "Yeah......I sense his presence somewhere in the east of the Emil world.",
            ),
            ("R'lyeh", "The east?"),
            (
                "Marsha",
                "That means around Far East City!$RLet's go take a look right away!",
            ),
            ("Tita", "Emil Dragon! Thank you ♪"),
            (
                "Emil Dragon",
                "H-hey, wait!!$RWhat impatient people......I wasn't finished talking.",
            ),
            ("Emil Dragon", "<name>, at least you listen carefully."),
            (
                "Emil Dragon",
                "I said I sense Emil's presence in the east earlier, but$Rit also feels like he's slowly heading west from there.",
            ),
            (
                "Emil Dragon",
                "You might pass each other.$RBut there should be eyewitness accounts or some clues in the east,$Rso investigate thoroughly.",
            ),
            ("Emil Dragon", "Sorry, but I'm counting on you."),
        ])],
    },
    // 43. 10010810: ピエール Pierre (11000793)
    Step {
        events: &[PIERRE],
        beats: &[Say(&[
            (
                "Marsha",
                "Excuse me, you there, there's something I'd like to ask you,$Rif that's all right?",
            ),
            ("Pierre", "Hm? What is it?"),
            (
                "Tita",
                "We're looking for a boy with brown hair.$RHe wears green clothes, and his name is Emil.",
            ),
            (
                "Pierre",
                "Brown hair and green clothes......?$RAh, you must mean the boy who was here until a moment ago......",
            ),
            ("R'lyeh", "I knew he came here!"),
            (
                "Pierre",
                "Yeah, he looked awfully troubled about something......",
            ),
            (
                "Pierre",
                "He came in all of a sudden and said he wanted to look at the animals here,$Rso I told him that looking was fine, and he just stared at them blankly.",
            ),
            ("Pierre", "Only......"),
            ("Titus", "Did he do something?"),
            (
                "Pierre",
                "No, well...... he kept watching for so long, and there was something frightening about his mood......",
            ),
            (
                "Pierre",
                "It may sound exaggerated, but I got genuinely worried that he might$Rharm the animals here.",
            ),
            (
                "Pierre",
                "So I asked him, \"Not that you're in the way, but would you mind wrapping up now?\"$RAnd then--",
            ),
            (
                "Pierre",
                "\"Even if they think they're free...... even if they think it's their own decision......$R　They're fenced in by invisible bars and controlled by someone, I guess......$R　The Petit Crawlers, the Cocco, all of them.\"",
            ),
            (
                "Pierre",
                "He said that and wandered off unsteadily.$RWith a sad look on his face......",
            ),
            (
                "R'lyeh",
                "A troubled face, staring at animals......$RThat's a seriously dangerous state of mind......",
            ),
            (
                "Tita",
                "Is it?$RWhy is just looking at animals a dangerous state of mind?",
            ),
            (
                "R'lyeh",
                "I don't really know why either, but in stories in books and stuff,$Rwhen something sad happens, looking at little kids playing innocently or$Rat animals is the standard pattern, you know♪",
            ),
            (
                "Belial",
                "Hey, hey...... you sure are calm about this......",
            ),
            ("R'lyeh", "What are you saying!"),
            ("R'lyeh", "Of course I'm worried too, obviously!"),
            (
                "R'lyeh",
                "But listen...... if we all get overwrought and overthink things,$Rdo you think we could face Emil and talk to him with a smile when we meet him?",
            ),
            (
                "R'lyeh",
                "Before we fret, let's put our energy into finding Emil♪",
            ),
            ("Lily", "Yes, you are right."),
            ("Marsha", "Emil......"),
            ("Marsha", "Um...... do you have any idea where Emil went?"),
            (
                "Pierre",
                "He said, \"If I stay outside I'll just keep thinking about all sorts of things, so I'll go somewhere I can be alone......\"$RThat's what he said.",
            ),
            (
                "Tita",
                "A place where Emil can be alone would be Emil's house, wouldn't it?",
            ),
            (
                "Marsha",
                "He said he was just here a moment ago, right?$RThen if we hurry to Emil's house now,$Rwe might catch up with him!",
            ),
            ("Belial", "Then there's no time to lose. Let's go!"),
        ])],
    },
    // 44. 10010820: Emil's House (map event 30002004)
    // the rampaging Emil story field follows: the pages after the fight play at the next talk
    Step {
        events: &[EMIL_HOUSE],
        beats: &[
            Say(&[
                ("Marsha", "Emil!!"),
                ("Emil", "......$R......"),
                ("Emil", "......Oh...... it's you all......"),
                ("Tita", "Emil, you're safe♪$RI was so worried......"),
                ("Emil", "Worried?"),
                ("Emil", "......Enough already!"),
                (
                    "Emil",
                    "You're all just pretending to be worried, aren't you?",
                ),
                ("Emil", "Don't bother me anymore!!"),
                ("Titus", "Emil!!"),
                ("Belial", "That guy......!"),
                (
                    "Belial",
                    "If we chase him now, we should catch him around Acronia Plains!",
                ),
                (
                    "Belial",
                    "He was in the east a moment ago...... so if he's going anywhere,$Rit's north, west or south...... Let's split up and search!",
                ),
                ("Belial", "Tita and Titus, go check the northern plains!"),
                ("Belial", "R'lyeh and Lily, you two take the west!"),
                ("Belial", "Marsha, <name> and I will head south!"),
                ("R'lyeh", "Okay! Leave it to us!"),
                ("Emil", "Everyone......"),
                (
                    "Emil",
                    "They must have come because they were worried about me......",
                ),
                ("Emil", "No, that's not it......!"),
                ("Emil", "Because I...... I am--"),
                ("Marsha", "Emil!!"),
                ("Belial", "Caught up with you, Emil!"),
                ("Emil", "Belial......!"),
                ("Emil", "......Just leave me alone already!!"),
                (
                    "Belial",
                    "I can't grant that. How could I leave a comrade alone when he's down!",
                ),
                (
                    "Belial",
                    "If you run, I'll restrain you by force if I have to!!",
                ),
                ("Emil", "Comrade......? Comrade, you say?"),
                ("Emil", "Don't brandish such hollow words at me!"),
                ("Emil", "If it's by force...... then bring it on!!"),
                ("Belial", "Ngh......! Emil!!"),
                ("Belial", "Gwaaaaaaah!!!"),
                ("Marsha", "Belial!!"),
                ("Marsha", "Stop it! Emil!!"),
                ("Belial", "Uuh...... Emi...... l......"),
                ("Marsha", "......Belial?"),
                ("Marsha", "Belial! Hold on!!"),
                ("Emil", "Ah......Belial......!"),
                ("Emil", "What have I done......!"),
                ("Emil", "A, aaah......!"),
                ("Emil", "U, uuh, waaaaaaaah!!!"),
                ("Marsha", "Emil......!"),
                ("Marsha", "Please, <name>! Stop Emil!!"),
            ]),
            Ask {
                q: "Please!",
                opts: &["Fight Emil"],
                yes: &[("Emil", "Waaaaaaaah!!!")],
                no: &[],
            },
        ],
    },
    // 45. 10010830: エミル Emil (11004763)
    // opens with the end of the rampaging Emil fight (the plains, then Emil's house)
    // the log swaps the replies of this menu: the first option is the one that sets out
    // the whale story field runs the rest; its closing scene plays at the next talk
    Step {
        events: &[EMIL_UPTOWN],
        beats: &[
            Say(&[
                ("Emil", "I, I......am-----"),
                ("Marsha", "Emil...... he seems to have passed out......"),
                (
                    "Belial",
                    "Ngh...... ow, ow...... to think I'd get taken down by a sneak attack.",
                ),
                (
                    "Marsha",
                    "But now we should be able to talk calmly.$RThank you, Belial, <name>.",
                ),
                (
                    "Belial",
                    "Well, I was only knocked out...... it's almost all$R<name>'s doing.",
                ),
                (
                    "Belial",
                    "For now, let's carry Emil to his house while he's down.$RWe have to report to the others and meet up with them.",
                ),
                ("Emil", "......$R......Uuh......"),
                ("Marsha", "Emil......!$REveryone! Emil woke up!!"),
                ("Emil", "......Ugh, my body hurts......!"),
                (
                    "Emil",
                    "How cruel, everyone...... I knew it, comrades are......!",
                ),
                (
                    "Belial",
                    "Emil...... you haven't come back to your senses yet......",
                ),
                (
                    "Tita",
                    "Fighting him with force surely won't work.$REmil is doubting even his bond with us right now......",
                ),
                ("Tita", "......Emil!$RPlease remember the bond we share!"),
                ("Emil", "My bond...... with Tita and the others......"),
                ("R'lyeh", "That's right, Emil!"),
                (
                    "R'lyeh",
                    "Everyone who has helped you until now, us included,$Rall liked you, Emil!",
                ),
                (
                    "R'lyeh",
                    "If you deny yourself now,$Ryou'd be betraying all the people you've met who came to like you!",
                ),
                (
                    "R'lyeh",
                    "No matter what happens, no matter what anyone says to you,$Rthe Emil you've been all along is the real Emil!!",
                ),
                (
                    "Belial",
                    "What do you want to do yourself, Emil?$RI bet you want to go on adventures together with everyone$Rlike before, don't you?",
                ),
                (
                    "Belial",
                    "If so, the answer is simple.$RYou just have to go back to being the Emil who adventured with us all this time, right?$RThis party doesn't even get started without Emil......$RI've always thought so.",
                ),
                ("Belial", "Let's go on adventures together again, Emil!!"),
                (
                    "Lily",
                    "I liked the Emil you have been until now.$RI...... still have little experience, so I do not understand people's hearts.$RBut I do understand this much.",
                ),
                (
                    "Lily",
                    "I like Emil, Emil likes everyone.$REveryone likes Emil.",
                ),
                ("Lily", "Is that......not enough?"),
                (
                    "Lily",
                    "Then let us think together. About what is needed. And$RI would like to be taught too, by the always kind Emil.",
                ),
                (
                    "Titus",
                    "You seem to be troubled that everything you said and did$Rwas planted in you by Emil Dragon.$RBut is there anyone whose words and actions are truly independent?",
                ),
                (
                    "Titus",
                    "People are always influenced by something: society, parents, friends.$RAnd it is in that influenced state that they act.",
                ),
                (
                    "Titus",
                    "And is there really much difference between that and your having acted$Rwith the root of your words and deeds planted by Emil Dragon?",
                ),
                (
                    "Titus",
                    "It may well be a shock that what you thought was your own thinking$Rturned out not to be, but I want you to remember$Rthat there is also a way of thinking like$Rthe one I just described.",
                ),
                ("Titus", "So...... come to your senses, Emil."),
                (
                    "Marsha",
                    "I think I was able to meet Emil precisely because Emil was given$Ra mission by Emil Dragon!$RIf Emil had walked a completely different path, we$Rmight never have met!",
                ),
                (
                    "Marsha",
                    "And...... I met Emil, and we had fun adventures......",
                ),
                (
                    "Marsha",
                    "So please!$RGo back to being the Emil you were! Let's adventure together again!",
                ),
                (
                    "Tita",
                    "You can say anything you like.$REven if Emil goes reckless, do whatever Emil thinks is right$Runtil you are satisfied!",
                ),
                (
                    "Tita",
                    "We will be by your side. Even if you hate it, we will be by your side♪$RJust as Emil kept going until he saved me, this time$RI will support Emil!",
                ),
                ("Tita", "So......-----"),
                (
                    "Tita",
                    "Please go back to the Emil everyone liked, cheerful and$Ra little unreliable!",
                ),
                ("Emil", "E...... everyone......!"),
                (
                    "Emil",
                    "I see...... that's how it was......$RThe me I've been all along was fine.",
                ),
                (
                    "Emil",
                    "Everyone...... thank you!$RIt feels like I've been having a bad dream for a long time......",
                ),
                (
                    "Emil",
                    "Once things settle down, I have to go apologize$Rto the people other than you all that I troubled, too......!",
                ),
                (
                    "Tita",
                    "That's right♪$RBut before that, let's calm Emil himself down first♪",
                ),
                ("Emil", "I couldn't accept what Emil Dragon told me......"),
                (
                    "Emil",
                    "It felt as if everything I'd done until now had been denied......$Rlike that......",
                ),
                (
                    "Emil",
                    "When I thought about that, I started to wonder about my ties with everyone too......$RMaybe I only thought I'd made friends on my own, but I hadn't......$Rthings like that......",
                ),
                (
                    "Emil",
                    "Before I knew it, I couldn't even trust all of you anymore......",
                ),
                (
                    "Emil",
                    "......But you know, what you all said made me realize!$RThat it's okay for there to be many versions of me!$RThe me made only to watch over Emil World, and$Rthe me after I lost my memory and met you all, all of them are the real me!",
                ),
                (
                    "Emil",
                    "And if I can protect the world where everyone who accepted me like that lives,$RI'll protect it with everything I have!",
                ),
                (
                    "Emil",
                    "Let's go! We can't let the whale's menace spread any further across the world!!",
                ),
                (
                    "Belial",
                    "Well said, Emil!$RThat's what a leader is all about!",
                ),
                ("Emil", "Being called a leader is embarrassing, Belial."),
                (
                    "Emil",
                    "Belial...... I'm sorry for doing something so awful to you.",
                ),
                ("Belial", "Don't worry about it."),
                (
                    "Titus",
                    "Defeating the whale...... we are about to accomplish such a grand feat.$RThen we must make our preparations thorough.",
                ),
                (
                    "Emil",
                    "Yeah, you're right.$RIt's that whale, so we truly don't know what will happen inside.",
                ),
                (
                    "Emil",
                    "Everyone, when you're ready, let's gather in Uptown!",
                ),
                ("Emil", "Ah, <name>!"),
                (
                    "Emil",
                    "We're going back to Emil Dragon now to go defeat the whale!$RWe truly don't know what will happen, so we have to be fully prepared......",
                ),
                (
                    "Emil",
                    "Are you ready yet, <name>?$RWe'll set out when you're ready!",
                ),
            ]),
            Ask {
                q: "Are you ready?",
                opts: &["Go defeat the whale!", "I'm not ready yet......"],
                yes: &[("Emil", "Got it! Then let's go!!")],
                no: &[(
                    "Emil",
                    "Got it, call out to me when you're ready.$RI'll be waiting!",
                )],
            },
        ],
    },
    // 46. 10010840: Emil's House (map event 30002004), Marsha
    // opens with the closing scene of the whale field (the Abyssal End, then the Mouth Abyss)
    Step {
        events: &[EMIL_HOUSE],
        beats: &[
            Say(&[
                ("Emil", "Haa...... haa......!"),
                ("Tita", "D, did we do it......?"),
                (
                    "Veritable Hastur",
                    "Kukuku, not bad at all.$RIt seems I let my guard down a little too much.",
                ),
                (
                    "Veritable Hastur",
                    "I underestimated Emil Dragon's power.$RThis way it doesn't look like it will be any more fun......",
                ),
                (
                    "Veritable Hastur",
                    "I shall withdraw for this time.$RBe glad of your good luck!$RNext time, on a more entertaining stage...... that is.",
                ),
                ("Veritable Hastur", "Hahahahahaha!"),
                ("Titus", "......He seems to be gone."),
                (
                    "Lily",
                    "No hostile reactions in the vicinity. It seems he has vanished.",
                ),
                (
                    "Marsha",
                    "\"Next time on a more entertaining stage,\" huh......$RThat means he'll come again, doesn't it......",
                ),
                (
                    "Belial",
                    "He left behind nothing but a splendid sore-loser line.",
                ),
                (
                    "Belial",
                    "Well, next time he shows up, let's give him a proper beating too!",
                ),
                (
                    "Emil Dragon",
                    "You all did well.$RWith that guy gone, it seems the whale has returned to its original state.$RI can sense the whale's calm presence.",
                ),
                (
                    "Emil Dragon",
                    "......Now then, the Hastur business threw us into a flurry, but$Rour goal of sealing it hasn't changed.",
                ),
                ("Emil Dragon", "Come on, Emil, let's do it!"),
                ("Emil", "Yeah!"),
                ("Emil", "......Huh......?"),
                ("Emil", "I can't seem to bring out my power well......"),
                (
                    "Emil",
                    "I must have used too much power when fighting Hastur......",
                ),
                (
                    "Marsha",
                    "Then can the whale no longer be sealed like this?",
                ),
                ("Emil Dragon", "No, there is one way."),
                (
                    "Emil Dragon",
                    "That is for Emil himself to return into me.$RIf you come back into me, including the life energy you hold,$Rthe whale can be sealed without a problem.",
                ),
                (
                    "Titus",
                    "Wait. If that happens, what becomes of Emil himself?",
                ),
                (
                    "Emil Dragon",
                    "What becomes of him, you ask...... Well, since he'll be returned$Rinto me, he'll be gone from this world, of course.",
                ),
                (
                    "Marsha",
                    "No way! Vanishing...... I won't accept that......!$RIsn't there...... isn't there any other way?",
                ),
                ("Emil Dragon", "There isn't."),
                ("Tita", "Emil will be gone...... what should we do......"),
                ("Titus", "Hmph! So what if Emil is gone......"),
                ("Titus", "......Tch......!"),
                (
                    "Belial",
                    "If there were something we could do, I'd gladly take his place......",
                ),
                ("Lily", "Emil will be gone?"),
                (
                    "Lily",
                    "Emil will...... disappear...... just simulating it feels as though$RLily's life energy is decreasing.",
                ),
                (
                    "R'lyeh",
                    "Emil Dragon! You're a dragon, so try harder!$RSqueeze out some insane power and don't let Emil disappear!!",
                ),
                ("Emil", "Whoa...... what!?"),
                (
                    "Emil Dragon",
                    "This is bad...... it's good that the whale calmed down, but$Rit looks like it's about to start moving again!",
                ),
                ("Emil", "......$R......"),
                ("Emil", "......$RUnderstood!$RI'll return into Emil Dragon!"),
                (
                    "Marsha",
                    "Emil......! No, that's not okay! You can't just disappear......!!",
                ),
                (
                    "Emil",
                    "Marsha, I've decided. I...... will protect the world where everyone who accepted me lives.$RI said I'd do anything for that.",
                ),
                ("Marsha", "Emil......!!"),
                ("Emil", "......$R......$R......"),
                ("Emil", "Marsha."),
                (
                    "Emil",
                    "Ever since I lost my memory, you've been so caring toward me......",
                ),
                (
                    "Emil",
                    "Thank you.$RBecause I met you, I think I became who I am now.",
                ),
                ("Emil", "From now on too, please stay the Marsha I know♪"),
                ("Marsha", "Emil...... that's not what I want to hear......!"),
                ("Emil", "Tita."),
                (
                    "Emil",
                    "When I was struck down by Death, you saved me without a thought for your own safety$R...... thank you so much.",
                ),
                (
                    "Emil",
                    "Thanks to you, I got to meet all kinds of people.$RNow...... it's your turn to meet all kinds of people.",
                ),
                (
                    "Emil",
                    "I think this world is still full of mysteries.$RFrom now on, go on lots of fun adventures with everyone♪",
                ),
                ("Tita", "Emil......!!"),
                ("Emil", "R'lyeh."),
                (
                    "Emil",
                    "Your energy always cheered everyone around you up.$RI think it's thanks to that cheerfulness that everyone could keep looking forward and adventure.",
                ),
                (
                    "Emil",
                    "Thank you for teaching me how important it is to stay cheerful and bright.",
                ),
                (
                    "Emil",
                    "From now on, please sharpen your naming sense more♪",
                ),
                (
                    "R'lyeh",
                    "W, what are you saying, Emil......! We're just getting started!",
                ),
                ("Emil", "Belial."),
                (
                    "Emil",
                    "You were like the big brother of this party.$RI know you've always quietly worried about us, R'lyeh and Lily.",
                ),
                (
                    "Emil",
                    "Thank you.$RI'm sure R'lyeh or Lily will run wild again, so$Rwhen that happens, stop them like you always do♪",
                ),
                (
                    "Emil",
                    "I wish I could have become a cool, strong guy like you, Belial......",
                ),
                ("Belial", "Emil...... you're serious......"),
                ("Emil", "Titus."),
                ("Emil", "You never did come to like me in the end, did you♪"),
                ("Emil", "But you know!"),
                ("Emil", "Being scolded by you wasn't so bad."),
                (
                    "Emil",
                    "When you got worked up about Tita, I felt that you were being honest with me,$Rand it made me happy, like we were really comrades.",
                ),
                (
                    "Emil",
                    "You sometimes go too far because you care so much about Tita, but",
                ),
                ("Emil", "please keep protecting Tita from now on too."),
                ("Titus", "......Emil, you......"),
                ("Emil", "Lily."),
                (
                    "Emil",
                    "You are truly pure, and like the little sister of the party,$RI was healed by you a lot♪",
                ),
                (
                    "Emil",
                    "In the adventures ahead, I think many problems you can't understand will come up.",
                ),
                (
                    "Emil",
                    "But you have comrades you can trust.$RIf you work hard together with everyone and solve the problems one by one,$RI'm sure the day will come when you understand people's hearts.",
                ),
                ("Emil", "So...... do your best♪"),
                ("Lily", "Is Emil......not among them? Emil......!!"),
                ("Emil", "<name>."),
                (
                    "Emil",
                    "Since we first met in Far East, you've really$Rgotten strong...... I'm sure I can't compare to you anymore.",
                ),
                ("Emil", "By now, you're someone the party can't do without♪"),
                (
                    "Emil",
                    "I think your adventures from here on will have lots of hardships.",
                ),
                (
                    "Emil",
                    "I...... can no longer be of help, but......$RYou have Marsha and Belial...... and the many comrades you've met on$Ryour adventures. If you are ever truly in trouble, I want you to remember those comrades.$RThey'll surely lend you their strength♪",
                ),
                (
                    "Emil",
                    "Please use that power of yours...... for the sake of everyone in the world♪",
                ),
                ("Emil", "Well then, everyone."),
                ("Emil", "Thank you so much for everything until now."),
                ("Emil", "......Goodbye."),
                ("Emil", "Emil Dragon! Here I come!!"),
                ("Emil Dragon", "Yeah! Come, Emil!"),
                ("Marsha", "Emiiiiiiil!!"),
                ("Tita", "Emil......"),
                (
                    "Emil Dragon",
                    "Hm...... this much energy returned should be enough.$RNow then, I'll begin the sealing!",
                ),
                ("R'lyeh", "......Huh!?$REmil Dragon vanished too......!?"),
                (
                    "R'lyeh",
                    "It seals only the whale and the guardian of the world is gone,$Rwhat is that supposed to mean......",
                ),
                ("Titus", "But it seems the sealing succeeded."),
                (
                    "Tita",
                    "Yes, the presence that was agitated until a moment ago seems to have settled.$RI think it means the whale has become docile.",
                ),
                (
                    "Lily",
                    "The life energy emission in this space has dropped below 30%.$RWith this amount, I do not think it can move much.",
                ),
                ("Lily", "So this is what sealing means."),
                (
                    "Belial",
                    "......There doesn't seem to be anything we can do by staying here.",
                ),
                (
                    "Titus",
                    "Right...... but let's report how things turned out to Father.$RHe should still be at the entrance of this Whale Rock.",
                ),
                ("Marsha", "......"),
                ("Herschel", "Oh, it's you all!"),
                (
                    "Herschel",
                    "It was noisy inside the whale a moment ago, but it suddenly quieted down.$RDid something happen?",
                ),
                ("Tita", "Father...... Emil and Emil Dragon......"),
                (
                    " ",
                    "Tita told him what had happened to Emil and Emil Dragon.",
                ),
                (
                    "Herschel",
                    "Hmm......$RSo someone called Hastur was controlling the whale......$RTo think there was someone who could control such a being......",
                ),
                ("Herschel", "And what became of that Hastur?"),
                ("Titus", "We managed to drive him off, but he escaped."),
                ("Herschel", "I see."),
                (
                    "Tita",
                    "Father, Hastur has been driven off and the whale is calm!$RWon't you come back to the Titania World with us?",
                ),
                (
                    "Herschel",
                    "Going back to my original world alone, leaving ECO Town and the others behind......$Rdoesn't sit right.",
                ),
                (
                    "Herschel",
                    "Besides, if something happens here, I'm the only one who can move.$RSo I'll stay here.$RSorry...... Tita......",
                ),
                ("Tita", "Father......"),
                (
                    "Herschel",
                    "If anything happens with the whale, I'll deal with it.$RYou can go back to your world with peace of mind.",
                ),
                ("Titus", "......For now, let's return to our world......"),
                ("Marsha", "Then I think I'll go to Emil's house......"),
                ("R'lyeh", "Marsha......"),
                ("R'lyeh", "......Um...... are you okay......?"),
                (
                    "Marsha",
                    "I'm fine!$RI don't have time to be crushed over something like this!",
                ),
                ("Marsha", "I wonder what kind of adventure awaits next!!"),
                (
                    "Marsha",
                    "Oh right, I have to get ready for lots of things!$RI need to stock up on Heal Potions too♪　And then--",
                ),
                ("R'lyeh", "......"),
                ("R'lyeh", "*whisper*$R(<name>, I have a favor to ask......)"),
                (
                    "R'lyeh",
                    "*whisper whisper*$R(Stay with Marsha for a while)",
                ),
                (
                    "R'lyeh",
                    "*whisper whisper whisper*$R(Okay? Whatever you do, don't say anything like trying to cheer her up, got it?)",
                ),
            ]),
            Ask {
                q: "I'm counting on you for Marsha, okay?",
                opts: &["Understood."],
                yes: &[
                    ("R'lyeh", "*whisper*$R(Yeah, thanks♪)"),
                    ("Belial", "Hm? R'lyeh, what are you whispering about?"),
                    ("R'lyeh", "Nothing!"),
                    (
                        "R'lyeh",
                        "Let's ignore Belial, who has no delicacy, and go!",
                    ),
                    ("Belial", "......"),
                    ("Belial", "What!? H, hey, wait up!!"),
                ],
                no: &[],
            },
            Say(&[
                ("Marsha", "Oh, if it isn't <name>!"),
                ("Marsha", "What am I doing, you ask?"),
                (
                    "Marsha",
                    "I'm cleaning up so that it's ready whenever Emil comes home♪",
                ),
                (
                    "Marsha",
                    "Come on, move aside, move aside. I'm about to sweep the floor!",
                ),
                (" ", "A few days later"),
                ("Marsha", "Today, I'll sort out his belongings for him♪"),
                (
                    "Marsha",
                    "Look, there are heavy things too, so you help me out!",
                ),
                (" ", "A few more days later"),
                ("Marsha", "Honestly, Emil left this place such a mess!"),
                ("Marsha", "Hehehe, really, what am I going to do with him♪"),
                (" ", "A few more days later"),
                ("Marsha", "It's gotten pretty clean♪"),
                ("Marsha", "......$R......"),
                ("Marsha", "......$REmil......"),
                (
                    "Marsha",
                    "Why you...... why did it have to be you alone who was sacrificed......$RI--",
                ),
                ("R'lyeh", "Marsha! Are you here!?"),
                (
                    "Marsha",
                    "R, R'lyeh?$RWhat is it, rushing in like that......",
                ),
                (
                    "R'lyeh",
                    "What is it? You ask!!$RHow many days have you been coming here to clean!",
                ),
                (
                    "Marsha",
                    "But Emil...... we don't know when he'll come back......",
                ),
                (
                    "R'lyeh",
                    "About that, we got word from Tita!$RIt seems the Titania Dragon figured something out!",
                ),
                ("R'lyeh", "About Emil and Emil Dragon!!"),
                ("Marsha", "R, really!?　Let's go right now!"),
                (
                    "R'lyeh",
                    "Of course!$RThe other members have already gone ahead!",
                ),
                ("R'lyeh", "Come on, <name>, you're coming too!"),
                ("Titania Dragon", "Hey! Long time no see♪"),
                (
                    "R'lyeh",
                    "I'd love to enjoy the reunion, but I'm going to ask straight out!$RWhat's happened to Emil...... to Emil Dragon, right now?",
                ),
                (
                    "Titania Dragon",
                    "Since that incident, I hadn't been able to sense Emil Dragon's presence,$Rbut recently, little by little, I've started to be able to$Rsense it again!",
                ),
                ("Belial", "Does that mean Emil Dragon has revived?"),
                (
                    "Titania Dragon",
                    "It's not that he vanished to begin with, he used so much power that he$Rjust fell to a level you can't perceive.",
                ),
                ("Titus", "So that's how it was."),
                (
                    "Titania Dragon",
                    "I suppose he couldn't afford to keep any power in reserve back then.$RNow that the whale is sealed, I think he's become able to$Rgather power little by little.",
                ),
                ("Tita", "What will happen to Emil!?"),
                (
                    "Titania Dragon",
                    "I can't tell that far, I'm afraid...... sorry.",
                ),
                (
                    "R'lyeh",
                    "So we can't make progress unless we meet Emil Dragon!",
                ),
                (
                    "R'lyeh",
                    "Come on, Titania Dragon!$RSend us to Emil Dragon!",
                ),
                (
                    "Titania Dragon",
                    "Geez, you're rough on people...... or rather, on dragons.",
                ),
                ("Titania Dragon", "But okay, I'll send you there♪"),
                ("Marsha", "Emil......"),
                ("R'lyeh", "Come on, come on, let's go♪"),
                ("Marsha", "Emil Dragon! You're safe!"),
                ("Emil Dragon", "Yo, it's you all."),
                (
                    "Emil Dragon",
                    "That time was dangerous......$RTo think I'd fall to a level even I couldn't perceive.",
                ),
                (
                    "Emil Dragon",
                    "Well, being a dragon, I don't vanish, of course!",
                ),
                ("R'lyeh", "What about Emil!? What will happen to Emil!?"),
                (
                    "Emil Dragon",
                    "Well, now that my power has come back this far, I don't know how much power I can hand over,$Rbut I can create him.",
                ),
                ("Tita", "Please do, Emil Dragon!"),
                (
                    "Emil Dragon",
                    "Why are you all so fixated on something like that?$RHe's a different kind of being from you in the first place......$RWell, if you're fine with something like that, I'll make you as many as you like.",
                ),
                ("Emil", "Hello."),
                ("Marsha", "Emil!?"),
                ("Tita", "Wonderful♪ You've come back!"),
                ("Emil", "Hello. I am Emil. Nice to meet you."),
                ("R'lyeh", "Hm? Something's off, isn't it?"),
                ("Emil", "Hello. I am Emil. Nice to meet you."),
                ("Tita", "Emil? What has happened to you?"),
                ("Emil", "Hello. I am Emil. Nice to meet--"),
                ("Marsha", "Hey, Emil Dragon! What's the meaning of this!!"),
                (
                    "Emil Dragon",
                    "What!? What do you mean...... you all asked me to make Emil,$Rso I made him for you!",
                ),
                ("Marsha", "This isn't Emil at all!!"),
                (
                    "Emil Dragon",
                    "To me, I don't feel much difference between the Emil now and the$REmil before......",
                ),
                (
                    "Titus",
                    "From the standpoint of a guardian, perhaps the feeling of being attached$Rto each individual being is hard to understand.",
                ),
                ("Tita", "No way......"),
                (
                    "Emil Dragon",
                    "Fine, I get it! I'll just make him in the previous state, right!",
                ),
                (
                    "Emil Dragon",
                    "There! Is this good enough?$RIt seems some of his sense of self remained even after he returned into me.$RI threw in those memories as a bonus.",
                ),
                ("Emil", "U...... un......"),
                ("Marsha", "Emil!!"),
                ("Emil", "Ah......!"),
                ("Emil", "Tita! Marsha! Everyone!"),
                ("Emil", "I'm home!"),
                ("Tita", "Emil, welcome back♪"),
                ("Belial", "Emil! Good to have you back!"),
                ("R'lyeh", "Honestly! You're late coming home, Emil!"),
                ("Lily", "Welcome back, Emil."),
                (
                    "Titus",
                    "I wasn't waiting for you, but it's no fun without you around.",
                ),
                ("Titus", "......Welcome back, Emil."),
                ("Marsha", "Emil Dragon, thank you!"),
                (
                    "Emil Dragon",
                    "I have to keep sealing the whale, and I don't know when$Rthat Hastur guy might come back, so$RI have to stay here.",
                ),
                (
                    "Emil Dragon",
                    "So this time for real, go see the world in my place, Emil.$RDon't you ever lose your memory again!",
                ),
                (
                    "Emil",
                    "Yeah! Emil Dragon, I'll go see the whole world!$RI have to check the whale's influence all over the world in your place!",
                ),
                (
                    "Emil Dragon",
                    "<name>, you did well$Ralong with Emil and the others.$RThis is a reward from me, take it.",
                ),
                (" ", "Received \"Emil Dragon's Feather Ornament.\""),
                ("Emil", "Marsha!"),
                ("Emil", "Tita!"),
                ("Emil", "Belial!"),
                ("Emil", "R'lyeh!"),
                ("Emil", "Titus!"),
                ("Emil", "Lily!"),
                ("Emil", "<name>!"),
                ("Emil", "My adventure is far from over!!"),
                ("Emil", "Let's go! Everyone!"),
            ]),
        ],
    },
];
