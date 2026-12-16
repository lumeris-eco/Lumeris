//! The dialog of Twilight of Ruin, one constant per scene (`$R` = line break, `<name>` = the PC). Pages inside
//! a story field are left out: the field shows its own talks.

use crate::main_story::Page;

/// One beat of a scene.
pub enum Beat {
    /// One page: the speaker's title and the text.
    T(&'static str, &'static str),
    /// A menu: option 1 goes on; any other option plays its reply and ends the scene there.
    Ask(&'static str, &'static [&'static str], &'static [Page]),
    /// A menu whose option 1 plays its reply and brings the menu back; option 2 goes on.
    Again(&'static str, &'static [&'static str], &'static [Page]),
}

use Beat::{Again, Ask, T};

/// Step #1: Emil in Uptown, then Hastur in the Carmine Brick Ruins.
pub const EMIL_UPTOWN: &[Beat] = &[
    T("Emil", "Oh, <name>!$RI was just looking for you!"),
    T(
        "Emil",
        "Actually, I got a call from Emil Dragon through a thought-thread.",
    ),
    T(
        "Emil",
        "Apparently something not so good is happening in the Emil World,$Rand he wants us to help resolve it.",
    ),
    T(
        "Emil",
        "But...maybe because it was a thought-thread from another dimension,$REmil Dragon's words kept cutting out,$Rand I couldn't hear the important part......",
    ),
    T(
        "Emil",
        "So I'm going to go see Emil Dragon now$Rand ask him about the details.$RWill you come with me?",
    ),
    Ask("Go together?", &["Of course!"], &[]),
    T("Emil", "Thank you! With you along, I feel much better♪"),
    T(
        "Emil",
        "We're going to have Titania Dragon send us$Rto Emil Dragon.",
    ),
    T("Emil", "Well, it was R'lyeh's idea, though, ahaha......"),
    T(
        "Emil",
        "So everyone has already headed to El Ciel.$RLet's set out right away too!",
    ),
    T(
        "Emil",
        "If you like, I can take you to the Tower Island that Reaches the Heavens in my airship right now.$RWhat do you say? Want to come along?",
    ),
    Ask(
        "What will you do?",
        &[
            "Have him take you to the Tower Island that Reaches the Heavens",
            "Have him take you later",
        ],
        &[("Emil", "Okay, got it.$RThen talk to me when you're ready.")],
    ),
    T("Emil", "Okay, got it♪$RThen let's get going!"),
    T(
        "???",
        "So this is Carmine Brick......$RAncient remains left behind by the 'High Emil,'$Rwho once held great power, huh.",
    ),
    T(
        "???",
        "Kukuku, I took over an adventurer's body to get out of the whale,$Rbut I never thought I'd reach a place like this.",
    ),
    T(
        "Hastur",
        "But it should surely be here......$RThe secret of the infinite power of this world...the 'Power of Feelings'......",
    ),
    T(
        "Hastur",
        "The 'Power of Feelings'...if I get it, I'll grow even stronger.$RFor the revival of the whale...no, for the revival of Cthulhu...!",
    ),
    T(
        "Hastur",
        "Kukuku, just wait...Guardians who stand in the way of my plan.$RAlong with the world you protect, I will, with my own hands...!",
    ),
];

/// Step #2: Marsha on the tower island, then Hastur finds the egg mural.
pub const MARSHA: &[Beat] = &[
    T("Marsha", "Oh, <name>!$RAnd Emil too!"),
    T("Marsha", "Honestly, you're late! I got tired of waiting."),
    T("Emil", "S-sorry, Marsha.$RYou waited for us on purpose?"),
    T(
        "Marsha",
        "Of course.$RHow did you plan to get to El Ciel without my ship?",
    ),
    T("Emil", "I-I guess that's true, I forgot."),
    T(
        "Marsha",
        "Honestly......Since you two were so slow,$RI already sent Belial, Lily and R'lyeh ahead to El Ciel.$RThey're probably meeting up with Titus and Tita by now.",
    ),
    T("Emil", "What!?"),
    T(
        "Emil",
        "Then we'd better hurry too!$RWe can't keep everyone waiting.",
    ),
    T(
        "Marsha",
        "That's right, R'lyeh is so impatient,$Rshe gets angry right away if you keep her waiting.",
    ),
    T(
        "Marsha",
        "Now, you two get on the ship! We're leaving right away!",
    ),
    Ask(
        "Are you ready?",
        &["Go to El Ciel", "Wait a moment"],
        &[("Marsha", "Understood.$RPlease be quick about it.")],
    ),
    T("Hastur", "Hm......this mural is......"),
    T(
        "Hastur",
        "Power of Feelings......accumulation......egg......?",
    ),
    T(
        "Hastur",
        "......................$R.................$R...............",
    ),
    T(
        "Hastur",
        "......I see, a device that accumulates the Power of Feelings.$RIf I can get my hands on this device,$RI'll be able to use an enormous Power of Feelings too.",
    ),
    T(
        "Hastur",
        "The revival of Cthulhu...that day may be near......",
    ),
    T("Hastur", "Kukuku......! Hahahahahaha......!"),
];

/// Step #3: Hastur mends the egg in the Egg Room.
pub const EGG_ROOM: &[Beat] = &[
    T("Hastur", "So this is the place......"),
    T(
        "Hastur",
        "Is this the device that accumulates the Power of Feelings......?",
    ),
    T(
        "Hastur",
        "It seems broken, but I can sense a faint flow of power......$RSo it is indeed the right one.",
    ),
    T("Hastur", "But damage of this degree, with my power---!!"),
    T(
        " ",
        "Hastur's power overflows, and the broken egg$Ris restored before one's eyes......",
    ),
    T(
        "Hastur",
        "Kukuku, it's activated......!$RWhat tremendous power...I can feel my body filling up......!",
    ),
    T(
        "Hastur",
        "More......give me more power!!$RHahaha......! Hahahahahaha......!",
    ),
];

/// Step #4: everyone meets in the Titania Dragon's chamber.
pub const DRAGON_CHAMBER: &[Beat] = &[
    T("R'lyeh", "Ah!! You two finally made it!"),
    T(
        "R'lyeh",
        "How long are you going to keep us waiting, honestly!",
    ),
    T("Emil", "S-sorry, R'lyeh......"),
    T(
        "Belial",
        "Don't worry, <name>, Emil.$RR'lyeh is just exaggerating.",
    ),
    T("Tita", "<name>, Emil,$RI've been waiting for you♪"),
    T("Titus", "<name>, I've been waiting for you."),
    T(
        "Titus",
        "But Emil! I wasn't waiting for you at all.$RYou might try something with Tita at any moment, there's no telling!",
    ),
    T(
        "Lily",
        "Titus isn't honest.$RHe kept saying \"Where are Emil and the others!\" all this time.$RWasn't he really looking forward to it?",
    ),
    T("Titus", "No, that's not what I meant!"),
    T(
        "Marsha",
        "R-right...I think Titus here$Rwas just angry, like \"How long are you going to keep us waiting!\"",
    ),
    T("Titus", "Yes, exactly that!"),
    T(
        "Lily",
        "Is that so? It's tiresome, having to interpret everything.",
    ),
    T("Emil", "A-ahaha......sorry for keeping you all waiting."),
    T("Titania Dragon", "Looks like everyone is here."),
    T(
        "Titania Dragon",
        "While waiting for Emil, I heard the story from everyone.$RYou received a message from Emil Dragon through a thought-thread?",
    ),
    T("Emil", "Yes, but we couldn't hear the important part......"),
    T("R'lyeh", "So we want to go to Emil Dragon's place......"),
    T(
        "R'lyeh",
        "We figured Titania Dragon would generously send us there, so$Rthat's why we all gathered here!",
    ),
    T(
        "Titania Dragon",
        "You really do use me however you like, don't you, all of you......",
    ),
    T(
        "Titania Dragon",
        "Well, since he's calling for you directly, it's probably$Rsomething quite serious...all right, I'll send you.",
    ),
    T("R'lyeh", "As expected! You really understand♪"),
    T("Tita", "Thank you very much, Titania Dragon♪"),
    T("Emil", "All right, then let's set out for Emil Dragon!"),
];

/// Step #5: the Emil Dragon asks for the purification, then Hastur and the broken egg.
pub const EMIL_DRAGON: &[Beat] = &[
    T("Emil", "Emil Dragon!"),
    T("Emil Dragon", "Oh, Emil!$RYou all made it here, good."),
    T(
        "R'lyeh",
        "Calling us out of the blue like that,$Ris it really so urgent?",
    ),
    T("Emil Dragon", "Yeah, urgent...super urgent."),
    T(
        "Belial",
        "When the guardian of the world says it's urgent,$Rit feels like no ordinary matter......",
    ),
    T(
        "Emil Dragon",
        "It's no ordinary matter.$RSpecifically, Emil, Marsha.$RYour world is in a bad spot.",
    ),
    T("Marsha", "Our world...you mean the Emil World!?"),
    T(
        "Emil Dragon",
        "Yes.$RActually, for a little while now, all over the Emil World,$RI've been sensing a presence similar to the miasma inside the whale.",
    ),
    T("Titus", "The miasma inside the whale......?"),
    T(
        "Titus",
        "Father said it too, but if you keep taking it in,$Rdoes it make you go strange, like the people of ECO Town?",
    ),
    T("Tita", "Father's body changed because of it, too......"),
    T(
        "Emil Dragon",
        "The presence sensed in the Emil World is only the faintest bit.$REven if you take in some, you won't turn out like the people of ECO Town,$Rand it probably won't affect the human body.$R......Though that's strictly by the whale's standards.",
    ),
    T("Emil", "What do you mean?"),
    T(
        "Emil Dragon",
        "The whale's miasma that appeared in the Emil World$Ris very thin compared to the miasma here.",
    ),
    T(
        "Emil Dragon",
        "At this level, your behavior won't go strange like the people of ECO Town,$Rand your body won't change like Titus and Tita's father.",
    ),
    T(
        "Emil Dragon",
        "But that's strictly in comparison with the miasma inside the whale.",
    ),
    T(
        "Emil Dragon",
        "If this miasma leaks into the Emil World, I can't even imagine$Rhow its effects might mutate.",
    ),
    T("Emil", "The miasma might mutate......?"),
    T(
        "R'lyeh",
        "The whale's original miasma doesn't affect the human body in small amounts,$Rbut after touching the atmosphere of the Emil World, it might change into$Rsomething so powerful that even a small amount affects people...that's what you mean, right?",
    ),
    T("Emil Dragon", "Exactly."),
    T("Marsha", "That's terrible! We have to do something!!"),
    T(
        "Emil Dragon",
        "Calm down, Marsha.$RIt's not yet certain that the miasma will mutate$Rand throw the Emil World into disorder.",
    ),
    T(
        "Emil Dragon",
        "But to keep that worst case from happening, I want you all$Rto travel around the Emil World and purify the miasma.",
    ),
    T("Belial", "Purify the miasma......?$RIs that even possible?"),
    T(
        "Emil Dragon",
        "I wouldn't say it if I didn't expect it to be possible.",
    ),
    T(
        "Emil Dragon",
        "Purifying the miasma...is done using the 'Power of Feelings' that overflows in the world.",
    ),
    T("Lily", "Power of Feelings? What is that?"),
    T(
        "Marsha",
        "I've heard of it.$RIt's energy born from wishing strongly...if I remember right.$RAnd monsters can use that power to take$Rhuman form, right?",
    ),
    T("Titus", "That's right."),
    T(
        "Titus",
        "The \"Alma\" in the world$Rare monsters who took human form using the Power of Feelings.",
    ),
    T(
        "Emil Dragon",
        "You've all seen glimpses of the 'Power of Feelings' yourselves, you know?",
    ),
    T(
        "Emil Dragon",
        "For example, Tita, your heart being able to return to your original world$Rwas because your strong will to go back to your original world took effect.$RThat, too, is one form of the Power of Feelings.",
    ),
    T(
        "Emil",
        "Then, if we wish strongly, like \"Miasma, disappear!\",$Rthe miasma will vanish from the Emil World, right?",
    ),
    T(
        "Emil Dragon",
        "Not quite.$RThe 'Power of Feelings' is, in a sense, power born from wishing strongly.$RIt's unreasonable to wish for something shapeless like miasma to vanish.",
    ),
    T(
        "Emil Dragon",
        "So rather than \"erase the miasma,\" you control the Power of Feelings$Rto \"return things to a state without miasma.\"",
    ),
    T(
        "Titus",
        "In other words, we go to a place filled with miasma,$Rpicture the place before the miasma filled it, and strengthen our feelings$Rto return it to that time. Is that it?",
    ),
    T(
        "Emil Dragon",
        "Quite the understanding you have.$RThat's right.",
    ),
    T(
        "Emil Dragon",
        "However, power strong enough to affect the real world,$Rwe can create it, but we can't easily control it.$REven if it's only to purify a small amount of miasma.",
    ),
    T(
        "Emil Dragon",
        "If anyone could control that kind of energy......$RAmong you, it would probably be only <name>.",
    ),
    T(
        "Belial",
        "So we're making <name> alone$Rcarry such a heavy burden......$RI hate how powerless I am......",
    ),
    T(
        "Emil Dragon",
        "You're not powerless, there are things you can do too.",
    ),
    T(
        "Emil Dragon",
        "Like I said before, it's hard to generate power strong enough$Rto affect the real world.",
    ),
    T(
        "Emil Dragon",
        "So all of you together will generate the Power of Feelings.$RThen <name> will control it$Rand purify the miasma.",
    ),
    T("Lily", "Wait."),
    T(
        "Lily",
        "If <name> alone$Rcontrols such a strong power, will their body be all right?",
    ),
    T(
        "Emil Dragon",
        "Certainly, the burden on the body will be great.$RBut this is the only means we have right now.",
    ),
    T(
        "Emil Dragon",
        "......<name>.$RIt'll be hard work for you...but will you take it on?",
    ),
    Ask("What will you do?", &["I'll do anything!"], &[]),
    T(
        "Emil Dragon",
        "Sorry, and thank you, I owe you one.$RWill the rest of you take it on too?",
    ),
    T("Emil", "Of course!"),
    T("Emil", "Right, everyone?"),
    T(
        "Marsha",
        "Yes, of course!$RIt's our world, we'll protect it no matter what!",
    ),
    T(
        "Belial",
        "Heh! <name>, who has it the hardest,$Rsays they'll do it, so there's no way we won't, right?",
    ),
    T(
        "R'lyeh",
        "Saving the Dominion World and saving the Emil World too,$Rthat's truly a hero among heroes!",
    ),
    T("R'lyeh", "Hmph, I'm fired up!"),
    T("Titus", "R'lyeh, you're getting carried away."),
    T("Titus", "But of course, I'll cooperate too."),
    T(
        "Tita",
        "I'll cooperate too!$RThis time it's a big adventure in the Emil World!",
    ),
    T(
        "Lily",
        "I don't know whether I can generate the 'Power of Feelings'......",
    ),
    T(
        "Lily",
        "But if it's to save the world from crisis, I'll help too.",
    ),
    T("Emil Dragon", "Heh heh, then I'll gladly count on you!"),
    T(
        "Emil Dragon",
        "The places where the miasma concentration needs checking right now$Rare around Tonka and the Far East.$RThese two have a denser miasma concentration than other regions.$RPlease go check and purify them as soon as possible.",
    ),
    T(
        "Emil Dragon",
        "Next, Morg and thereabouts is a place to watch out for,$Rbut there's no need to rush there yet.",
    ),
    T(
        "Emil Dragon",
        "Considering the burden on <name>,$Rplease use your judgment on the spot regarding purification.",
    ),
    T("Emil", "Tonka, the Far East, and Morg, understood♪"),
    T(
        "Emil",
        "<name>, which do you think we should go to first,$RTonka or the Far East?",
    ),
    Ask("What will you do?", &["Let's go to Tonka"], &[]),
    T("Emil", "Tonka it is, then let's set out right away!"),
    T(
        "Marsha",
        "For Tonka, let's go from Acropolis City.$RIf we take the Border Express in Uptown,$Rwe'll be in Tonka in no time♪",
    ),
    T(
        "Emil Dragon",
        "When you've finished checking the Emil World, come report back, just in case.",
    ),
    T(
        "Emil Dragon",
        "Well, if Titania Dragon sends you, it'll be quick♪",
    ),
    T(
        "Emil",
        "A-ahaha......I hope Titania Dragon doesn't get angry.",
    ),
    T(
        "Tita",
        "It's all right, Titania Dragon is kind,$Rand he wouldn't get angry over something like that♪",
    ),
    T(
        "R'lyeh",
        "Then Team R'lyeh's$R'Operation: Purify the Emil World's Miasma with the Power of Feelings$Rand Become Heroes While We're At It' begins now!",
    ),
    T(
        "Lily",
        "Amazing, the operation name isn't an abbreviation of anything.$RAnd the ulterior motive is plain to see.",
    ),
    T("Belial", "This is your first time seeing it, Lily......"),
    T(
        "Belial",
        "Well, this is R'lyeh's normal operation,$Rdon't mind it.",
    ),
    T(
        "Emil Dragon",
        "Then, all of you, I'm counting on you for the Emil World!",
    ),
    T("Emil", "Yeah! Everyone, let's set out right away!"),
    T("Hastur", "Gu...! Ngh......!"),
    T("Hastur", "What tremendous power...but...guuh!"),
    T(
        "Hastur",
        "Wh-what is this......this memory floating into my head......!",
    ),
    T("Hastur", "I don't know it...I don't know this......!"),
    T("Hastur", "Who is......this......brat......!!"),
    T(
        "Hastur",
        "Stop it......don't force me to see such things!!!",
    ),
    T(
        " ",
        "Because of Hastur's violent feelings of rejection,$Rthe Power of Feelings flowing from the egg ran backward,$Rand with a violent noise the egg shattered.",
    ),
    T("Hastur", "Haa......haa......!"),
    T("Hastur", "The accumulation device broke......"),
    T(
        "Hastur",
        "A makeshift repair couldn't withstand this torrent of power......",
    ),
    T(
        "Hastur",
        "But if I had kept absorbing that power,$RI don't know what would have happened...should I say I was saved?",
    ),
    T(
        "Hastur",
        "......Still, I managed to absorb a considerable amount of power.",
    ),
    T("Hastur", "But it's not enough yet...still not enough......"),
    T(
        "Hastur",
        "To release Emil Dragon's seal$Rand further revive Cthulhu...I need more power yet!!",
    ),
    T("Hastur", "......................"),
    T(
        "Hastur",
        "Come to think of it, this adventurer...was of the Titania race.",
    ),
    T(
        "Hastur",
        "I hear the Titania race created a world without conflict.",
    ),
    T(
        "Hastur",
        "But for that, there must have been some external force involved......",
    ),
    T(
        "Hastur",
        "Let's peek into this adventurer's memories and find out the truth of that power......",
    ),
];

/// Step #6: Tita calms the frightened man in Uptown.
pub const FRIGHTENED_MAN: &[Beat] = &[
    T(
        "Man Frightened by Something",
        "U...uuu......could it be...something like that......",
    ),
    T(
        "Tita",
        "Ah......$REmil, wait a moment, please.$RThere's someone over there who's trembling terribly!",
    ),
    T(
        "Titus",
        "Tita, you're not going to check on that guy, are you?",
    ),
    T(
        "Titus",
        "No way!$RYou can't just go up to some man of unknown origin!",
    ),
    T(
        "Titus",
        "Honestly, Emil alone is enough to wear me out, and now other men---",
    ),
    T("Tita", "I'll go see how he is!"),
    T("Emil", "Ah, Tita!"),
    T(
        "Titus",
        "---In other words, as her brother I'm worried about my sister......",
    ),
    T(
        "Marsha",
        "Come on, Titus, stop muttering to yourself, let's go!",
    ),
    T("Titus", "Wh-what!?"),
    T(
        "Tita",
        "Excuse me, you seem to be trembling the whole time,$Rwhat's the matter?",
    ),
    T("Man Frightened by Something", "U...uu...who are you......?"),
    T(
        "Tita",
        "I'm Tita, an adventurer!$RIf you have any trouble, won't you tell me?",
    ),
    T(
        "Man Frightened by Something",
        "Uu...actually, I...ran away......",
    ),
    T("Tita", "You ran away?"),
    T(
        "Man Frightened by Something",
        "Just a little while ago, I was$Rtrading baobab wood in Tonka City......",
    ),
    T(
        "Marsha",
        "(whispering)$R(Baobab wood...isn't it nearly extinct on Maimai Island,$Rand felling it is banned by the Forest Guild......?)",
    ),
    T("Belial", "(whispering)$R(Shh, let's listen to him now)"),
    T(
        "Man Frightened by Something",
        "But even when the meeting time came, my trading partner didn't show up......$RI thought it was strange.",
    ),
    T(
        "Man Frightened by Something",
        "So I waited a while, and then that person came, but......$RHe was...all wobbly, you know.",
    ),
    T(
        "Man Frightened by Something",
        "When I rushed over asking \"Are you all right?\", he......started writhing in pain......",
    ),
    T(
        "Man Frightened by Something",
        "And then he turned into some weird monster!!",
    ),
    T("Titus", "He turned into a monster......!?"),
    T(
        "Man Frightened by Something",
        "A weird humanoid monster......$RIt was so creepy...I didn't understand anything,$Rso I hurried and fled here on the Tonka Express......",
    ),
    T(
        "Man Frightened by Something",
        "It must be divine punishment for the bad things I've done...m-maybe I'll$Rturn like that too......!!!",
    ),
    T(
        "Man Frightened by Something",
        "When I think that...I...I......!",
    ),
    T("Man Frightened by Something", "Waaaaaaah!!"),
    T("Tita", "Please calm down!"),
    T("Man Frightened by Something", "......!!"),
    T(
        "Tita",
        "I don't know what bad things you've done.$RBut you regret having done bad things now, don't you?",
    ),
    T(
        "Tita",
        "Then you'll be fine.$RThat you can feel guilt is surely proof that your heart is still clean.",
    ),
    T(
        "Tita",
        "If you confess to the Knights and atone for your sins, God will surely forgive you!$RYou won't receive divine punishment, and you won't become a monster.",
    ),
    T("Tita", "So...please be at ease♪"),
    T("Man Frightened by Something", "L-little miss......!"),
    T(
        "Man Frightened by Something",
        "I...I feel like I've calmed down, just a little......!",
    ),
    T(
        "Man Frightened by Something",
        "Got it, little miss! I'm washing my hands of the dirty business, starting now!",
    ),
    T(
        "Man Frightened by Something",
        "I've still got a mountain of things I want to do.$RI'm not about to become a monster!",
    ),
    T(
        "Tita",
        "Hee hee, I'm relieved you seem to have your spirits back♪",
    ),
    T(
        "Man Frightened by Something",
        "Yeah! Thank you, little miss.$RFrom now on I'll live an honest life!",
    ),
    T("Man Frightened by Something", "Well, goodbye!"),
    T("Belial", "......He's gone, it seems."),
    T("Emil", "H-hey, Titus...that story just now......"),
    T(
        "Titus",
        "You mean the story that \"a person turned into a monster\"?$RNormally it would be a story hard to believe, but......",
    ),
    T(
        "Titus",
        "There's a possibility it's the same situation as when Father transformed into a monster.$RThe effects of the \"whale's miasma\" that Emil Dragon mentioned$Rmay already be appearing......",
    ),
    T(
        "Marsha",
        "No way......!$RAccording to Emil Dragon, there'd be no effect right away......!",
    ),
    T(
        "Lily",
        "But Emil Dragon also said this.$R\"The miasma might mutate into something powerful$Rthat affects the human body even in small amounts.\"",
    ),
    T(
        "Lily",
        "In other words, it's a fully conceivable possibility.",
    ),
    T(
        "R'lyeh",
        "T-that's terrible! We have to head to Tonka City right now!",
    ),
    Ask("What will you do?", &["Hurry to Tonka City!"], &[]),
    T("Emil", "Y-yes, you're right!"),
    T("Tita", "Setting out for Tonka City!"),
];

/// Step #7, up to the fight in front of the Pino statue: the Tonka Express, the two fights in Tonka.
pub const TONKA: &[Beat] = &[
    T(
        "Tonka Express Attendant",
        "High-speed Flying Garden, the Tonka Express!$RHeading for Tonka? It leaves from right here~♪",
    ),
    T("???", "......"),
    T("Woman's Scream", "Kyaaa!!!!"),
    T("Emil", "T-that scream just now!?"),
    T(
        "Belial",
        "Geez, looks like we don't even get a break from the trip!",
    ),
    T("Belial", "Let's go!!"),
    T("Emil", "Ah! That's...!?"),
    T("Tita", "Brother, that humanoid monster is......!"),
    T(
        "Titus",
        "Yes, it looks the same as Father when he transformed......!",
    ),
    T(
        "Belial",
        "Then if we beat it, it'll go back to normal, right!",
    ),
    T("R'lyeh", "Honestly!"),
    T(
        "R'lyeh",
        "Stop chatting so casually and move!$RSomeone is being attacked!!",
    ),
    T("Emil", "Haaa!!"),
    T("Transformed Emil Race", "......!!"),
    T("Marsha", "Are you all right!"),
    T(
        "Sheila",
        "Y-yes......!$RBut suddenly, a person turned into a monster......!!",
    ),
    T("Sheila", "What on earth is going on!?"),
    T("Belial", "Tch! Two more showed up......!"),
    T(
        "Lily",
        "Belial, there are eight hostile signatures at this location.$RThree are here right now, and three more in the factory area to the northeast.$RAnd two are near the Pino statue to the south.",
    ),
    T("Marsha", "So that means the Flying Garden dock is safe!"),
    T(
        "Marsha",
        "Ma'am, leave this to us and take shelter$Rat the Flying Garden dock!",
    ),
    T("Sheila", "Y-yes......! But what about you......!"),
    T(
        "Titus",
        "We are adventurers. We will turn the people who became monsters back.",
    ),
    T(
        "Titus",
        "Please evacuate and don't worry. It's dangerous for you to stay here.",
    ),
    T("Sheila", "I-I understand! Please help them......!"),
    T(
        "Marsha",
        "Now then...... Getting her to safety is good, but what do we actually do!?$RThere are still more people who turned into monsters elsewhere, right!?",
    ),
    T("Belial", "Let's split up and take the monsters down!"),
    T(
        "Belial",
        "Me, R'lyeh and Lily will handle the three here!$RTitus, Tita and Marsha, take the three in the factory area!",
    ),
    T(
        "Belial",
        "<name> and Emil,$RI'm counting on you for the two monsters to the south!!",
    ),
    T("Belial", "That works for you, <name>?"),
    Ask("Head south?", &["Got it!"], &[]),
    T(
        "Emil",
        "Right, let's split up and turn the monsters back into people!",
    ),
    T(
        "Titus",
        "Our goal is to purify the miasma.$ROnce each of you has driven off your monsters, gather in front of the Pino statue in the south$Rand we will purify the miasma!",
    ),
    T("Belial", "Got it! Everyone, see you later!"),
    T("Belial", "Let's go, Lily, R'lyeh!"),
    T("Titus", "We're going too!"),
    T("Tita", "Understood, ma'am!"),
    T("Emil", "Ah! <name>, there they are!"),
    T("Emil", "A woman is in danger! Hurry!"),
    T("Anais", "Miranda! Please, come back to your senses!"),
    T("Transformed Miranda", "Woooooooo!!"),
    T("Anais", "Miranda......!"),
    T("Emil", "Look out!"),
    T("Emil", "Haaaa!!"),
    T("Anais", "Ah...... Miranda!!"),
    T("Miranda", "Ugh......"),
    T(
        "Miranda",
        "......Oh my, what am I...... doing in a place like this......?",
    ),
    T(
        "Miranda",
        "My head has been aching since morning...... and just when it got terrible, then......",
    ),
    T("Anais", "Thank goodness, you're back to normal......!!"),
    T("Emil", "Haha, I'm glad neither of you seems hurt♪"),
    T(
        "Anais",
        "Thank you so much!$RI don't know how to thank you......!",
    ),
    T(
        "Emil",
        "No need to thank us at all!$RIt's dangerous here, so you two should go to the Flying Garden dock---",
    ),
    T("Emil", "W-what!? What was that sound!?"),
    Ask("What was that sound?", &["Head toward the sound"], &[]),
    T("Emil", "<name>!? W-wait a moment--!"),
    T(
        "Emil",
        "Ah, you two, take shelter at the Flying Garden dock! It's safe there!",
    ),
    T("Emil", "<name>! Wait up!!"),
    T(
        "Titania Adventurer",
        "......Ugh, magic doesn't work on it......!?$RI never expected to get caught up in something like this......!",
    ),
    T("Transformed Emil Race", "Woooooooo!!"),
    T("Titania Adventurer", "T-this might be bad......!?"),
    T("Titania Adventurer", "H-huh......?"),
    T(
        "Titania Adventurer",
        "N-no way...... You protected me......!?",
    ),
    T("Transformed Emil Race", "Woooooooo!!"),
    T("Emil", "<name>, look out!!!"),
    T("Transformed Emil Race", "Wooooooo......!"),
    T("Emil", "<name>! Are you all right!?"),
    Ask("Are you all right?", &["I'm fine, I can fight!"], &[]),
    T(
        "Emil",
        "Thank goodness...... you're not badly hurt......!$RHere it comes!!",
    ),
];

/// Step #7 after the fight.
pub const TONKA_CLEARED: &[Beat] = &[
    T("Transformed Emil Race", "Wooooooo......!"),
    T("Emil", "Phew...... We managed somehow."),
    T("Emil", "Ah, <name>! Are you all right!?"),
    T("Emil", "Oh, a-are you all right too?"),
    T("Titania Adventurer", "Um......! I'm fine......"),
    T(
        "Titania Adventurer",
        "<name> was the one who$Rprotected me......!!",
    ),
    Ask("Are you all right?", &["Say it's just a scratch"], &[]),
    T("Emil", "R-really?$RBut let's treat that wound later!"),
    T("Belial", "Heeey, Emil!"),
    T("Emil", "Ah, Belial, everyone!!"),
    T(
        "Titus",
        "We managed to turn all of them back from monsters to people on our side.",
    ),
    T("Belial", "No problems on our side either!"),
    T("Belial", "Right, Lily?"),
    T(
        "Lily",
        "All hostile signatures in this area have vanished.$RIt is safe to assume every monster has been turned back into a person.",
    ),
    T("R'lyeh", "But this is no time to relax......"),
    T(
        "R'lyeh",
        "Even while we stand here, there might be people$Rsuffering from the miasma!",
    ),
    T("Marsha", "Come on, let's purify the miasma quickly!"),
    T("Titus", "Hm? Wait a moment!"),
    T(
        "Titus",
        "<name>...... you're hurt.$RAre you really going to purify the miasma in that condition?",
    ),
    Ask("Are you all right?", &["Say it's no problem"], &[]),
    T(
        "Belial",
        "Well, I know you're not so frail$Rthat a wound like that would stop you...... but don't overdo it, okay?",
    ),
    T(
        "Marsha",
        "Right, if the wound hurts, don't hesitate to tell us, okay?",
    ),
    T(
        "Titus",
        "All right, let's finish purifying the miasma while there's still time.",
    ),
    T("Lily", "Yay."),
];

/// Step #8: the purification of Tonka.
pub const EMIL_TONKA: &[Beat] = &[
    T(
        "Emil",
        "Everyone, are you in position?$RThen we'll now purify the miasma of Tonka City!",
    ),
    T("Emil", "First, everyone, close your eyes."),
    T(
        "Emil",
        "And picture it.$RThe lively, bustling Tonka City as it used to be......",
    ),
    T(
        "Emil",
        "And wish strongly.$RThat this Tonka City, now overflowing with miasma,$Rreturns to the vibrant Tonka City it was before......!",
    ),
    T(
        " ",
        "The Tonka City that Emil and the others pictured flowed into them......!",
    ),
    T("Titus", "Th-this is......!!"),
    T(
        "Tita",
        "The Power of Feelings is gathering...... is that it?",
    ),
    T(
        "Emil",
        "<name>......$RYou should be able to sense it now, this Power of Feelings.$RWish strongly to release this power.",
    ),
    T(
        " ",
        "<name> strongly felt the Power of Feelings$Rsent from Emil and the others,$Rthe wish to restore the vibrant Tonka City$Rof old.$R<name> wished strongly$Rto release that power.",
    ),
    T(
        " ",
        "The Power of Feelings that had wrapped around <name>$Rrose into the air and faded away......",
    ),
    T("Belial", "The light is gone......"),
    T("Belial", "Is the purification done......?"),
    T("Titus", "I can't tell...... but......"),
    T(
        "Tita",
        "Yes, I feel such a warmth, ma'am.$RThe unpleasant feeling that was flooding the place a moment ago has vanished somewhere, ma'am.",
    ),
    T(
        "Lily",
        "I can no longer sense that abnormality I also felt.",
    ),
    T("Marsha", "Emil......?"),
    T(
        "Emil",
        "Yeah...... I can't feel that horrible presence anymore,$Rthe one like being inside that whale.",
    ),
    T("Emil", "The miasma purification was a success!"),
    T("R'lyeh", "Phew, that was easier than expected."),
    T("R'lyeh", "Maybe even I could do this--"),
    T(
        "R'lyeh",
        "......wait, <name>!?$RYou're totally...... wobbly! Are you all right?",
    ),
    Ask("Are you all right?", &["Just a little tired......"], &[]),
    T(
        "Emil",
        "You used such a strong Power of Feelings,$Rso of course it's a heavy burden on your body......",
    ),
    T("Titus", "Indeed, Emil Dragon said as much too."),
    T(
        "Titus",
        "Then we'll head for the Far East$Rafter letting <name> rest.",
    ),
    T("Marsha", "Right, let's do that."),
    T(
        "R'lyeh",
        "<name>, let's head to the Tonka Flying Garden dock$Rwhenever you're ready!",
    ),
    T("Belial", "Yeah, let's take a break here for now."),
];

/// Step #9: the Titania Adventurer (Sharon) at the Flying Garden dock.
pub const TITANIA_ADVENTURER: &[Beat] = &[
    T("Titania Adventurer", "Ah......!!"),
    T("Emil", "Ah, you're...... And the townspeople too?"),
    T(
        "Tonka Mayor",
        "We heard that you were the ones who$Rturned the people who became monsters back.",
    ),
    T(
        "Tonka Mayor",
        "We simply had to thank you, the heroes of our town.",
    ),
    T(
        "Tonka Mayor",
        "On behalf of everyone in town, let me express our gratitude.$R......Thank you.",
    ),
    T("Sheila", "Really, you were so cool, all of you!!"),
    T(
        "Miranda",
        "I seem to have caused you trouble too...... Thank you, dear.",
    ),
    T("Anais", "Thank you so much! Our heroes!!"),
    T("Emil", "W-we really didn't do anything special......!!"),
    T(
        "Tonka Mayor",
        "We were thinking of holding a party for you heroes, partly as thanks......$RWhat do you say?",
    ),
    T("R'lyeh", "A party!?"),
    T("R'lyeh", "Yes! Absolutely, we'll go!!!"),
    T("Belial", "R'lyeh, calm down......"),
    T(
        "Emil",
        "A party, they say!$R<name>, what do you want to do?",
    ),
    Ask("I want to go, but......", &["Let's hurry on for now"], &[]),
    T("Emil", "R-right...... Every moment counts right now......"),
    T(
        "Titus",
        "......Mayor, it is a kind invitation, but we will accept only the sentiment.",
    ),
    T(
        "Titus",
        "A commotion like the one earlier may be happening elsewhere too.$RWe have a duty to go and stop it.",
    ),
    T("Tonka Mayor", "I see......$RThen it can't be helped......"),
    T(
        "Tonka Mayor",
        "But if you change your mind, please tell us anytime.$RTonka City will always welcome you.",
    ),
    T("Sheila", "Come back anytime, you heroes!"),
    T(
        "Storytelling Granny",
        "May fortune smile on your adventures......$RHeh heh heh.",
    ),
    T("Tonka Mayor", "Then we shall take our leave, heroes."),
    T("R'lyeh", "Hehehe~...... Heroes, they said~......♪"),
    T(
        "R'lyeh",
        "It's a pity we couldn't go to the party,$Rbut a hero has to act like one and go save the world!",
    ),
    T("R'lyeh", "Ah, being a hero is hard work♪"),
    T(
        "Marsha",
        "Well, I'm not R'lyeh, but it doesn't feel bad, does it♪",
    ),
    T(
        "Emil",
        "So...... who are you? You're not from Tonka City, are you?",
    ),
    T(
        "Titania Adventurer",
        "Ah, yes! Sorry for not introducing myself!$RI'm...... um...... Sharon.$RI'm a Wizard adventurer.",
    ),
    T(
        "Sharon",
        "I wanted to talk with <name> and with Emil......-san$R......!",
    ),
    T(
        "Sharon",
        "Um, thank you so much for saving me$Rwhen I was in danger earlier!",
    ),
    T(
        "Sharon",
        "That person...... I mean, that monster, had really strong magic resistance,$Rand my magic couldn't even scratch it......",
    ),
    T("Sharon", "I was truly in danger, thank you so much!"),
    T(
        "Emil",
        "Ah, yeah, it's nothing, we didn't really save you......$RRight, <name>?",
    ),
    Ask("It was nothing......", &["Don't worry about it"], &[]),
    T("Sharon", "Y-yes, thank you."),
    T(
        "Emil",
        "By the way, how do you know my name?$RIt's a bit late to ask, but I don't think either of us, me or <name>,$Rever introduced ourselves to you......",
    ),
    T("Sharon", "Eh!? Ah, no, um......!"),
    T(
        "Sharon",
        "I-I heard all of you talking!$RA-and also, I saw everything!$RThe light you all produced wrapped around the whole of Tonka City,$Rand that moment when it filled with a warm presence!",
    ),
    T(
        "Sharon",
        "So skilled, expert adventurers like you can use powers like that......$RI was so moved, somehow!",
    ),
    T("R'lyeh", "Hehn~♪$RWell, maybe I really am that impressive!"),
    T("Sharon", "A-and, um...... I have a request......"),
    T(
        "Sharon",
        "Could you please let me join$REmil......-san's party!",
    ),
    T("Emil", "Whaaat!?"),
    T(
        "Sharon",
        "This incident made me realize$Rthat I'm still an inexperienced adventurer......",
    ),
    T(
        "Sharon",
        "I want to become a strong adventurer like all of you!$RPlease!",
    ),
    T("Tita", "My, my, goodness me......!"),
    T(
        "Belial",
        "I know that wish to become stronger all too well......",
    ),
    T("Belial", "But...... what do you say, Emil?"),
    T("Emil", "......"),
    T("Emil", "Sharon...... I understand how you feel."),
    T("Emil", "But I'm sorry...... I can't add you to the party."),
    T(
        "Emil",
        "We have a duty to prevent things like what just happened.$RThere's a chance you'd end up fighting those transformed people$Rthat you faced...... too.",
    ),
    T(
        "Emil",
        "I can't drag you in the way you are now into something that dangerous.",
    ),
    T("Emil", "......I'm sorry."),
    T(
        "Marsha",
        "Right, that monster...... was definitely beyond ordinary strength.$RIt could be dangerous for a novice adventurer to face one.",
    ),
    T("Sharon", "......I see."),
    T(
        "Sharon",
        "You're right, if an inexperienced person like me tagged along,$RI'd only hold you all back!",
    ),
    T("Sharon", "......I understand, I'll give up this time!"),
    T(
        "Tita",
        "If we ever go on a different adventure, we'd love to adventure together, ma'am!",
    ),
    T(
        "Titus",
        "Right, once this matter is settled, adventuring together would be fine.",
    ),
    T(
        "Belial",
        "Yeah! I'll even tell you about my recommended training dungeons!",
    ),
    T(
        "Sharon",
        "Yes! I'll be counting on you then!$RGood luck with your adventure, everyone!",
    ),
    T("Sharon", "Well then, excuse me."),
    T(
        "Belial",
        "Still, that was unexpected.$REmil turning down a party invitation from someone.",
    ),
    T(
        "R'lyeh",
        "Right, Emil, who's kind to everyone without a second thought$Rfor certain someone's feelings, turning down an invitation is rare, isn't it.",
    ),
    T("Emil", "......"),
    T("Lily", "What is it, Emil? You look troubled."),
    T(
        "Emil",
        "......No...... what is it......$RI don't know myself......",
    ),
    T(
        "Emil",
        "But when I look at her...... somehow my heart gets restless......",
    ),
    T("Titus", "Y-your heart gets restless......?"),
    T(
        "Emil",
        "Yeah, I don't really know why......$RLike, being near her makes my chest tight...... or something?",
    ),
    T("Marsha", "Whaaat!?"),
    T("R'lyeh", "W-wait, that means......"),
    T(
        "Marsha",
        "N-no, Emil! That sort of thing...... is absolutely not allowed!",
    ),
    T("Emil", "Eh, w-what?"),
    T(
        "Titus",
        "I don't mind at all, Emil.$RThis way you'll probably stop pestering Tita, too.",
    ),
    T("Titus", "In fact it's a happy thing, I'll cheer you on."),
    T("Marsha", "Titus, could you be quiet for a moment?"),
    T("Titus", "......Sorry."),
    T("Lily", "Belial, why has Marsha suddenly gotten angry?"),
    T("Belial", "Women have their reasons......"),
    T("Emil", "S-stop it already! What is going on!?"),
];

/// Step #10: Dionys on Cape Isto.
pub const DIONYS: &[Beat] = &[
    T("Dionys", "Ugh...... What on earth was that......"),
    T(
        "Tita",
        "E-excuse me! That injury...... what happened, please?",
    ),
    T(
        "Dionys",
        "Hm? Oh, this wound?$RI ran into a strange monster in the grassland just ahead.",
    ),
    T(
        "Dionys",
        "It was a humanoid monster, see......$RIt gave me a bad feeling, so I challenged it, meaning to take it down right there.",
    ),
    T(
        "Dionys",
        "But...... embarrassing as it is, it beat me back......$RI barely managed to run this far.",
    ),
    T("Titus", "A humanoid monster!?"),
    T("Marsha", "Emil......!"),
    T("Emil", "Yeah......!"),
    T("Emil", "Um, do you know where that monster went?"),
    T("Dionys", "Ah, probably toward Far East City, but......"),
    T(
        "Dionys",
        "Wait, don't tell me you're going to chase after that monster?",
    ),
    T(
        "Dionys",
        "Don't! Even I couldn't land a blow on it......$RLeave this to the Green Shield Army!",
    ),
    T("Marsha", "But we can't just leave it alone!"),
    T("Dionys", "......Well, true, we can't leave it alone."),
    T(
        "Dionys",
        "But if you're going after it, take me with you!$RI have a score to settle with that monster...... and besides, Far East is$Rmy hometown too.",
    ),
    T("Dionys", "I can't stay quiet when the town is in danger."),
    T(
        "Lily",
        "But that wound is serious. It must be hard even to move.",
    ),
    T("Dionys", "Heh! A wound like this is just a scratch --"),
    T("Dionys", "......Ow, ow, ow!"),
    T("Belial", "H-hey, hey, don't push yourself too hard......"),
    T(
        "Tita",
        "Don't worry, please! We are adventurers, you see!$RWe will take care of that monster ourselves!",
    ),
    T(
        "R'lyeh",
        "That's right. Leave this to us, and you should tend to your wounds.",
    ),
    T("Dionys", "You guys......!"),
    T(
        "Dionys",
        "Got it. I owe you one...... I'm counting on you to look after the town!",
    ),
    T("Emil", "Yeah! Everyone, let's hurry!"),
];

/// Step #11, up to the fight in the plaza.
pub const FAREAST: &[Beat] = &[
    T("Sharon", "Oh...... <name>!$RAnd Emil, and everyone too!"),
    T("Emil", "Sharon! Why are you here?"),
    T(
        "Sharon",
        "Um, I stopped by Far East in the middle of a quest, but......",
    ),
    T("Sharon", "T-that doesn't matter right now!"),
    T(
        "Sharon",
        "The monster I saw in Tonka City came into the town from the grassland!$RA-and then suddenly, other people turned into monsters too......!",
    ),
    T("Emil", "S-so it's true......!"),
    T("Man's Scream", "Waaaaaah! Help meeeeeee!!!"),
    T("Marsha", "......!!"),
    T(
        "Marsha",
        "That voice...... it came from the direction of the East Dungeon!?",
    ),
    Ask(
        "You heard a scream",
        &["Head toward the East Dungeon!"],
        &[],
    ),
    T("Emil", "Right! Everyone, let's go!"),
    T(
        "East Guard",
        "H-hey, hey, what's going on with this......!!",
    ),
    T("Emil", "Are you all right!?"),
    T("East Guard", "W-who are you people?"),
    T(
        "Titus",
        "We are adventurers.$RNow, what exactly happened here?",
    ),
    T(
        "East Guard",
        "A-ah......$RThe adventurers who went into the East Dungeon and$Rthe townspeople suddenly turned into monsters!",
    ),
    T("R'lyeh", "Just as I feared......!"),
    T("Lily", "......!!"),
    T("Lily", "Belial...... this is bad......"),
    T("Belial", "What is it, Lily?"),
    T(
        "Lily",
        "In this town's plaza...... one more hostile reading has appeared.$RIt is attacking a villager right now.",
    ),
    T(
        "Titus",
        "One more...... you say!?$RYou mean someone has Transformed into a monster!?",
    ),
    T("Lily", "Most likely."),
    T("Titus", "Tch......!"),
    T(
        "Titus",
        "Emil, <name> and I$Rwill defeat the monster in the town plaza!$RBelial, R'lyeh, Marsha, Tita, Lily! We leave this place to you!",
    ),
    T("Belial", "You got it!"),
    T("Tita", "Leave it to us, please!"),
    T(
        "Sharon",
        "I-I'm going to the plaza too!$RI want to be$Rof help to <name>!",
    ),
    T(
        "Titus",
        "Sharon...... I am proud of a Titania like you,$Rwho works so hard for people of other races.",
    ),
    T("Titus", "All right, come with us."),
    T("Sharon", "Yes!"),
    T(
        "Town Council Chairman",
        "What is happening......!$RWhat is happening here......!",
    ),
    T(
        "Town Council Chairman",
        "Is it a calamity, a calamity......!?",
    ),
    T("Transformed Emil Race", "Wooooooooaaaah!!"),
    T("Titus", "Look out, old man!"),
    T(
        "Titus",
        "Tch...... as I thought, magic has little effect......!",
    ),
    T("Emil", "Chairman, are you all right!!"),
    T(
        "Town Council Chairman",
        "I-I'm fine......!$RBut the people of Far East...... that monster......!!$RA calamity, a calamity......!?",
    ),
    T(
        "Emil",
        "We'll defeat this monster and turn them back into a person!$RChairman, please get the villagers to a safe place!",
    ),
    T(
        "Town Council Chairman",
        "U-understood!$RDon't you push yourselves too hard either!",
    ),
    T("Emil", "Yeah! Thank you!!"),
    T(
        "Emil",
        "<name>, Titus, let's go!$RSharon, stay back and give us support from behind when you see an opening!",
    ),
    Ask("The battle begins!", &["Let's go!"], &[]),
];

/// Step #11 after the fight.
pub const FAREAST_CLEARED: &[Beat] = &[
    T("Transformed Emil Race", "Wooooooooaaaah!!"),
    T("Titus", "Tch, my magic really can't do any damage......!"),
    T("Titus", "Sharon, I have a favor to ask of you."),
    T("Sharon", "Y-yes!"),
    T(
        "Titus",
        "I will possess you.$RThen your magic will become powerful too,$Rand you should be able to damage that thing!",
    ),
    T("Titus", "Attack that monster with all the magic you have!"),
    T("Sharon", "W-what......!?"),
    T("Titus", "Is there some problem?"),
    T(
        "Sharon",
        "N-no, it's less a problem than...... I, with possession---",
    ),
    T("Emil", "Waaaaah!"),
    T("Titus", "E-Emil! <name>!"),
    T("Sharon", "Emil...... san......!"),
    T("Titus", "Sharon, hurry!"),
    T("Sharon", "What!! Um--!!"),
    T(
        " ",
        "Titus put his strength into possessing her, 　(Note: \"Possess you!\")$Rbut some power blocked the possession.",
    ),
    T("Titus", "I can't...... possess her......!?"),
    T("Transformed Emil Race", "Wooooooooaaaah!!"),
    T("Belial", "Emil, Titus!!"),
    T("Transformed Emil Race", "Wooooooooaaah........."),
    T("Lily", "That was close, <name>, Emil."),
    T(
        "Emil",
        "Belial...... everyone......!$RThank you, you saved us.",
    ),
    T("R'lyeh", "That was just in the nick of time."),
    T(
        "Tita",
        "Emil, Brother, I'm glad we made it in time, please♪",
    ),
    T("Titus", "Everyone, I'm sorry......$RYou saved us."),
    T(
        "Marsha",
        "Hey, Titus, you look gloomy,$Ris something wrong?",
    ),
    T(
        "Titus",
        "No...... it's just that my magic didn't work on that monster......$RI thought of possessing Sharon and defeating it$Rwith her strengthened magic, but......",
    ),
    T("Titus", "I couldn't possess her in that split second."),
    T("Belial", "You couldn't possess her......?"),
    T("Sharon", "............"),
    T(
        "Marsha",
        "Well, possession doesn't always work from anyone to anyone.$RYou can refuse it just by how you hold your heart.",
    ),
    T(
        "Marsha",
        "If you strongly think you don't want to be possessed, that alone$Rkeeps it from getting into your body.$RIt's the same when you release it.",
    ),
    T(
        "R'lyeh",
        "True, Sharon is a girl, after all,$Rso I can understand it failing$Rif he tried to possess her by force and she got scared.",
    ),
    T(
        "Sharon",
        "Y-yes, exactly!$RIt was just...... so sudden, and I got scared......",
    ),
    T(
        "Titus",
        "I see...... I'm sorry, Sharon.$RI seem to have lacked tact.",
    ),
    T("Sharon", "N-no! I'm the one who should apologize!"),
    T("Sharon", "I'm sorry I couldn't be any help at all!"),
    T(
        "R'lyeh",
        "Okay, okay, save the apology contest for later......",
    ),
    T(
        "R'lyeh",
        "Right now, let's purify the miasma of Far East!$RSomeone might Transform again, after all.",
    ),
    T("Emil", "......Yeah, R'lyeh's right."),
    T("Emil", "Everyone, let's get ready right away!"),
];

/// Step #12: the purification of Far East City.
pub const EMIL_FAREAST: &[Beat] = &[
    T(
        "Emil",
        "Everyone, are you ready?$RPurifying the miasma works the same as it did in Tonka.$RFirst, everyone, close your eyes.",
    ),
    T(
        "Emil",
        "And picture it.$RThe calm, peaceful Far East City as it used to be......",
    ),
    T(
        "Emil",
        "And wish for it strongly.$RWish that this Far East City, flooded with miasma,$Rwill return to the lively Far East City it was before......!",
    ),
    T(
        " ",
        "The image of Far East City that Emil and the others imagined flowed in......!",
    ),
    T(
        " ",
        "Sent over from Emil and the others,$Rwe can strongly feel the Power of Feelings,$Rthe wish to restore the peaceful, original Far East City.$R<name>$Rwished strongly, as if releasing that power.",
    ),
    T("Marsha", "......Phew, it's over."),
    T(
        "Lily",
        "Yes, the abnormal readings I was detecting seem to have disappeared too.",
    ),
    T(
        "Emil",
        "Yeah, that strange feeling of being inside a whale is gone too.",
    ),
    T("Emil", "The purification was a success♪"),
    T(
        "Tita",
        "We did it♪$RThat peaceful feeling has come back, please!",
    ),
    T("Titus", "<name>, is your body all right?"),
    Ask("Are you all right?", &["I'm tired, but I'm fine"], &[]),
    T("Titus", "I see...... don't push yourself too hard."),
    T(
        "Town Council Chairman",
        "Ohh! There you are, there you are!",
    ),
    T("Emil", "Everyone! You're safe!"),
    T(
        "Town Council Chairman",
        "Yes, thanks to your efforts,$Rall the people who became monsters have come back, every one.$RLuckily, nobody seems to be injured. You truly did well.$RI thank you on behalf of the town!",
    ),
    T(
        "Dionys",
        "I heard everything.$RI can't believe you really solved it all by yourselves!",
    ),
    T(
        "Dionys",
        "I chugged down Heal Potions to recover and came all this way,$Rand it was all for nothing.",
    ),
    T(
        "Dionys",
        "But...... thanks for protecting my precious hometown.",
    ),
    T(
        "Pierre",
        "To think that sulking boy from back then would be the one to help me!",
    ),
    T(
        "Pierre",
        "But thanks to you, my fields and the Cocco birds weren't harmed.$RThank you so much!",
    ),
    T(
        "Marsha",
        "It's fine, when someone's in trouble we help each other out.",
    ),
    T(
        "R'lyeh",
        "Yes!$RIf anything happens, you can always rely on the hero R'lyeh-sama♪",
    ),
    T("Dionys", "A hero...... huh......"),
    T("Dionys", "Heh, true enough."),
    T(
        "Town Council Chairman",
        "Hohoho, you are indeed$Rthe heroes who saved this town.",
    ),
    T(
        "Town Council Chairman",
        "We may not be able to satisfy heroes, but$Rif you ever have trouble, we will gladly help.$RFeel free to drop by anytime.",
    ),
    T("Tita", "Hehehe, thank you very much, Grandpa, please♪"),
    T("Titus", "Well then, we will take our leave."),
    T("Belial", "Yeah, everyone, let's go!"),
    T(
        "Belial",
        "Being called heroes makes my back itch, after all.",
    ),
    T("Emil", "Yeah......"),
    T("Emil", "Sharon, this time we really say take care, right?"),
    T(
        "Sharon",
        "Hehe, I guess so.$RPlease adventure with me again!",
    ),
    T("Marsha", "Okay, Morg is next!"),
    T("Emil", "Yeah!"),
    T("Emil", "Then let's set off for Morg!"),
];

/// Step #13: the airship to Morg City.
pub const BORDER_GUARD: &[Beat] = &[
    T(
        "Moag Border Guard",
        "Welcome to Battleship Island Airport.$RThe Flying Garden landing to Morg is this way.",
    ),
    Ask(
        "Welcome to Battleship Island Airport!",
        &["Go through boarding procedures"],
        &[],
    ),
    T("Marsha", "Phew, we've arrived in Morg City."),
    T(
        "Marsha",
        "According to Emil Dragon, the miasma concentration here$Ris lower than the other places, right?",
    ),
    T(
        "Emil",
        "That's right.$RIt's true, it doesn't feel like being inside a whale$Rthe way Tonka and Far East did.",
    ),
    T(
        "Belial",
        "Well, maybe the miasma is so thin we can't feel anything at all.",
    ),
    T(
        "Titus",
        "But there were the Tonka and Far East incidents.$RJust to be safe, it would be best to split up and look around the whole town.",
    ),
    T(
        "R'lyeh",
        "Agreed!$RThen once we've all had a look around, let's gather here again!",
    ),
];

/// Step #14, up to the fight at the Morg coal excavation site.
pub const MORG: &[Beat] = &[
    T("Sharon", "Oh, <name>!$RThank goodness, I found you......!"),
    Ask("Sharon?", &["Why are you here?"], &[]),
    T("Sharon", "Oh, um, well......!"),
    T(
        "Sharon",
        "Th-that's right, a quest! A quest!$RI just happened to stop by on a quest!",
    ),
    T(
        "Sharon",
        "Th-that trivial matter doesn't matter!$RIt's terrible! Um...... someone has turned into a monster again......!$RAnyway, please come quickly!",
    ),
    T("Transformed Emil Race", "Wooooooooaaaah!!"),
    T("Apprentice Miner", "Eeeek!! H-help meeeee!"),
    T("Sharon", "There, that's it!!"),
    T("Sharon", "Let's hurry and help!"),
    Again(
        "Here...",
        &[
            "Let's go get Emil and the others!",
            "Let's help right away!",
        ],
        &[
            (
                "Sharon",
                "W-w-what are you saying!?$RIf we do that, there'll be extra interf------!",
            ),
            (
                "Sharon",
                "Ah! Um...... right, extra casualties!$RWhile we go to get Emil and the others, we don't know if the person being attacked$Rwill be safe, and others might get hurt too!",
            ),
            (
                "Sharon",
                "Besides, there seems to be only one monster!$RLet's deal with it ourselves!",
            ),
        ],
    ),
    T("Sharon", "Yes! Let's go!"),
    T("Apprentice Miner", "D-damn! A dead end!"),
    T("Transformed Emil Race", "Wooooooooaaaah!!"),
    T("Apprentice Miner", "I-is this the end......!"),
    T("Sharon", "Are you all right!?"),
    T("Transformed Emil Race", "Wooooooooaaah......!"),
    T(
        "Apprentice Miner",
        "Y-you two! What are you doing!?$RRun away, quickly!",
    ),
    Ask("I am", &["an adventurer"], &[]),
    T(
        "Apprentice Miner",
        "An adventurer...... ?$RAre you saying you can do something about this monster?",
    ),
    T(
        "Sharon",
        "Yes, we'll handle it!$RPlease get to a safe place!",
    ),
    T(
        "Apprentice Miner",
        "T-that's a relief! Sorry, but I'm counting on you!$RI'll go call some guys who are confident in their strength!",
    ),
    T(
        "Sharon",
        "Um, I talked big just now, but......$RMy magic is no match for that monster......!",
    ),
    T("Sharon", "I'm sorry, but, <name>!$RPlease take care of it!"),
    Ask(
        "What will you do?",
        &["Fight the Transformed Emil Race"],
        &[],
    ),
];

/// Step #14 after the fight: Hastur takes the PC's body.
pub const MORG_CLEARED: &[Beat] = &[
    T(
        "Transformed Emil Race",
        "Wooooooooaaaah......ah......ah......!",
    ),
    T("Sharon", "You did it, <name>!"),
    T("Sharon", "A-ah, aaah! <name>!"),
    T("Sharon", "A-are you all right?"),
    Ask("Are you all right?", &["Just a little tired"], &[]),
    T("Sharon", "I see, just tired."),
    T(
        "Sharon",
        "But...... from the look of you, it seems you won't be able to move for a while?",
    ),
    T("Sharon", "In that case...... -----"),
    T(
        "Sharon",
        "Just to be safe, I'll make it so you can't move at all.",
    ),
    T(" ", "Your body stopped moving completely!"),
    Ask("Why......!", &["!?"], &[]),
    T(
        "Sharon",
        "There's no need to be on your guard.$RI've only taken away your body's freedom, I have no intention of taking your life.",
    ),
    Ask("What......", &["Why are you doing this?"], &[]),
    T(
        "Sharon",
        "I didn't mean to use a trick like this either......$RBut they wouldn't let me into the party, so I had no choice.",
    ),
    T(
        "Sharon",
        "If you want to hold a grudge, hold it against Emil,$Rwho didn't let me into the party.",
    ),
    Ask("No choice......?", &["What are you talking about?"], &[]),
    T(
        "Sharon",
        "Hehehe...... in Tonka City, I told you all, didn't I?$R\"Won't you let me join your party?\"",
    ),
    T("Sharon", "I really did want to join your party, you know?"),
    T(
        "Sharon",
        "I was traveling around the Emil World for a certain purpose,$Rand when that was finished...... I tried to go to El Ciel.",
    ),
    T(
        "Sharon",
        "But the door of the tower that reaches to the heavens was shut tight......",
    ),
    T(
        "Sharon",
        "To gather information, I went around Tonka, Far East, Morg......$Rall over the Emil World.",
    ),
    T(
        "Sharon",
        "And then I got hold of a certain piece of information.",
    ),
    T(
        "Sharon",
        "That you and Titus got the key to the door of the tower that reaches to the heavens,$Rand can now travel freely between the worlds...... that is.",
    ),
    T(
        "Sharon",
        "So I thought I'd get close to Emil and have him let me into the party......$RAfter all, it's a party with a Titania in it,$Rso surely there would be a chance to go to the Titania World together someday.",
    ),
    T(
        "Sharon",
        "But I was turned down......$RThat's right, because I...... no, because this body's latent ability was feeble......",
    ),
    T(
        "Sharon",
        "Turned down for being weak...... so I thought about how I could get into the party,$Rand realized the answer was simple.",
    ),
    T(
        "Sharon",
        "Either take the body of someone strong, or pose as one of the party members$Rin the first place and act together with them...... that is.",
    ),
    Ask("What are you saying?", &["......What do you mean?"], &[]),
    T(
        "Sharon",
        "Hehehe, you still don't understand?$RThis world has that handy thing called possession, doesn't it......",
    ),
    T(
        "Sharon",
        "......Do you know why Titus failed to possess me in Far East?",
    ),
    T(
        "Sharon",
        "Well, as Marsha and R'lyeh said,$Rit wasn't a matter of feelings or anything like that.",
    ),
    T("Sharon", "Because...... -----"),
    T(
        "Hastur",
        "This body was already a vessel that I had possessed!",
    ),
    Ask("Don't tell me......", &["Hastur!?"], &[]),
    T(
        "Hastur",
        "It's been a while since we fought inside the whale's belly, hasn't it?$RI know that you are the linchpin$Rof Emil's party.",
    ),
    T("Hastur", "That body of yours, I'll take it!!!"),
    T(" ", "Evil energy flowed into your body!"),
    Ask("Ugh!!", &["Resist with all your might"], &[]),
    T(
        "Hastur",
        "Kukuku, you seem to be resisting desperately with your force of will......$RDon't think you can resist me, now that I've grown strong by taking in the \"Power of Feelings\"!",
    ),
    T(
        " ",
        "<name>'s consciousness...... -----$RGradually...... -----$Rsank deeper into the darkness...... -----",
    ),
    T(
        "Hastur",
        "Kukuku, with this, the greatest obstacle to my plan is gone.$RI'll put this body to good use......!!",
    ),
    T("Emil", "Ah, <name>!"),
    T(
        "Belial",
        "It sounded kind of noisy down below......$RDid something happen?",
    ),
    T(" ", "You told them that nothing had happened down there."),
    T(
        "Belial",
        "I see...... I thought I heard a scream, though......",
    ),
    T(
        "Titus",
        "There are lots of lifts and the sounds of machinery running here.$RIt must have been your imagination.",
    ),
    T(
        "Lily",
        "I just checked the readings across this area,$Rand I don't sense any hostile signs.",
    ),
    T(
        "Belial",
        "I see...... well, if Lily says so, then it must be so.$RMaybe I'm just tired.",
    ),
    T(
        "R'lyeh",
        "True, we've been fighting nonstop since Tonka City......$RI'm a little tired myself.",
    ),
    T(
        "Tita",
        "But now we've finished investigating the places$REmil Dragon asked us to, please!",
    ),
    T(
        "Titus",
        "But Emil Dragon also told us to come report.$RWe're almost there, so let's rest after we've made the report.",
    ),
    T(
        "Belial",
        "Yeah, that's right.$RSo, shall we go to El Ciel now?",
    ),
    T(
        "Emil",
        "Yeah, let's.$RLet's go to Titania Dragon$Rand have him send us to Emil Dragon.",
    ),
    T(
        "Marsha",
        "Then let's ride in my Flying Garden!$RIt's a quick hop to the island of the tower that reaches to the heavens♪",
    ),
    T("R'lyeh", "Then let's zip off to El Ciel!"),
    T("R'lyeh", "Come on, everyone, let's go!"),
    T("Emil", "............"),
    T("Emil", "......U-um, <name>!"),
    T("Emil", "......Um............"),
    T("Emil", "......No, it's nothing............"),
    T("Emil", "Sorry! Come on, let's go to Marsha together!"),
    T("Hastur", "......"),
    T(
        "Hastur",
        "(Emil...... first when I was using that Titania woman's body, and now this,$Rcan he sense my presence? Sharp one, isn't he......)",
    ),
    T(
        "Hastur",
        "(I must be careful not to be noticed by him......)",
    ),
    T(
        "Hastur",
        "(Kukuku...... but to think I can go to El Ciel right away......$RHow convenient......)",
    ),
    T("Belial", "Heeey, <name>! Hurry up and come on!"),
];

/// Step #15: Hastur's inner world and his memories.
pub const HASTUR_MIND: &[Beat] = &[
    T(
        "Man's Voice",
        "......Eh......---$R......Hey......wa......--$R......Hey, you! Are you all right......?",
    ),
    T("Mysterious Man", "Good, it looks like you woke up."),
    Ask("!?", &["Where am I......?"], &[]),
    T(
        "Mysterious Man",
        "This is...... how should I put it......$RThis is the inner world of that monster...... of Hastur.",
    ),
    T(
        "Mysterious Man",
        "You've got a look on your face like, \"Why did I end up in a place like this......?\"",
    ),
    T(
        "Mysterious Man",
        "I don't know if you remember,$Rbut you were possessed by that monster, Hastur,$Rand your body was taken over, mind and all.$RThat guy holds complete control of your body now.",
    ),
    T(
        "Mysterious Man",
        "When Hastur forced his way into your body,$Ryour mind must have been swallowed up by him.$RThen it got isolated in Hastur's inner world,$Rand you woke up here...... or so I'd guess.",
    ),
    Ask("And then......", &["Who are you......?"], &[]),
    T(
        "Mysterious Man",
        "Me?$RWell, when there's somebody other than yourself in the inner world of a monster like that,$Ryou'd be curious, sure.",
    ),
    T("Mysterious Man", "Then let me introduce myself, <name>."),
    T("Mysterious Man", "My name is............--------"),
    T("Mysterious Man", "............Hastur."),
    Ask("What!?", &["!?"], &[]),
    T(
        "Man Calling Himself Hastur",
        "Hahaha, no wonder you're surprised.",
    ),
    T(
        "Man Calling Himself Hastur",
        "But believe me, I'm not the Hastur with that monster's form...... though...... well, we're the same existence.",
    ),
    Ask("??", &["What do you mean?"], &[]),
    T(
        "Man Calling Himself Hastur",
        "Sorry, but I only woke up recently myself,$Rand I don't have enough information to explain much to you.",
    ),
    T(
        "Man Calling Himself Hastur",
        "But there's one thing I can say for certain.$RThe monster that has taken over your body right now......$Rthe monster you all call Hastur,$Ris surely the other me, born from the darkness in my heart......",
    ),
    T(
        "Man Calling Himself Hastur",
        "I think what created that monster$Rwas the incident that happened to me......-----",
    ),
    T(" ", "Hastur's thoughts$Rflowed into <name>......!"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RIn the past, I was a scholar who studied outer space on a planet called Earth.$RI published all sorts of research...... and was called \"Chief.\"",
    ),
    T(
        " ",
        "Because of my work, I had to go to a space station,$Rand I was traveling there by spacecraft$Rwith my daughter, who wanted to see my work, and fellow scientists.",
    ),
    T("Laura", "Hey, Papa, we're going to the Moon now, right?"),
    T(
        "Man Calling Himself Hastur",
        "Yes, that's right. Papa's workplace is on the Moon.",
    ),
    T("Laura", "Are there rabbits on the Moon?"),
    T("Man Calling Himself Hastur", "Hmm, I wonder."),
    T(
        "Man Calling Himself Hastur",
        "The space voyage was going smoothly.",
    ),
    T(
        "Man Calling Himself Hastur",
        "But then, it appeared suddenly.",
    ),
    T("Scientist A", "Chief! This is terrible!"),
    T("Man Calling Himself Hastur", "What is it?"),
    T("Scientist A", "S-something huge is coming this way......!"),
    T(
        "Scientist A",
        "This is...... a living creature......? Could it be...... a whale......?$RA giant whale is coming this way----!!",
    ),
    T("Scientist B", "Waaaaaaaaah!!"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RThe sudden violent shaking tossed our bodies up, down, left and right.$RThe impact was so great that we all lost consciousness.",
    ),
    T(
        " ",
        "But I had been watching the footage of the moment of impact on the monitor,$Rso I understood right away......$R......that we had been eaten by the whale.",
    ),
    T("Scientist A", "Ugh......"),
    T("Scientist B", "Everyone...... are you all right......?"),
    T(
        "Man Calling Himself Hastur",
        "Y-yes...... it seems we were out for a while......",
    ),
    T("Laura", "Huh...... where are we......?"),
    T("Scientist C", "What on earth happened to us......?"),
    T(
        "Man Calling Himself Hastur",
        "......Most likely, we were swallowed by the whale.",
    ),
    T(
        "Scientist B",
        "Swallowed by a whale?$RCome on, what are you talking about?",
    ),
    T(
        "Scientist A",
        "You may not believe it, but what the Chief says$Ris probably right.",
    ),
    T(
        "Scientist A",
        "I was monitoring the outside of the shuttle the whole time......$RAn enormous creature really did appear right in front of the shuttle.",
    ),
    T(
        "Scientist A",
        "And we dove straight into the mouth the giant creature opened.",
    ),
    T(
        "Scientist B",
        "Wait, wait, a giant creature suddenly appeared?",
    ),
    T("Scientist B", "There's no way that could happen!"),
    T(
        "Scientist B",
        "Are you trying to say it tore through a dimension to get here, or came out by magic,$Rsomething like that!?",
    ),
    T(
        "Scientist A",
        "Yes, exactly. I don't want to believe it either.",
    ),
    T(
        "Scientist A",
        "But it's the only way to explain our situation.",
    ),
    T(
        "Scientist A",
        "We were eaten by a giant creature, remember?$RIf we had seen it beforehand, our shuttle$Rwould have changed course to avoid the whale!",
    ),
    T("Scientist B", "T-true...... but, still----!!"),
    T(
        "Man Calling Himself Hastur",
        "Hey, hey, please stop arguing in a situation like this.",
    ),
    T("Scientist A", "......You're right, Chief is right."),
    T(
        "Scientist C",
        "Um...... why don't we try monitoring the outside of the shuttle for now?",
    ),
    T(
        "Scientist C",
        "That way we might be able to learn the situation in detail!",
    ),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RMaking good use of her quick thinking, we$Rchecked the surroundings of the shuttle$Rwith the cameras mounted outside it.",
    ),
    T(
        " ",
        "That footage was more than enough to knock our socks off.",
    ),
    T("Scientist C", "Th-this is......!!!"),
    T(
        "Scientist A",
        "What is this...... a desert...... it seems......",
    ),
    T(
        "Scientist B",
        "Our shuttle...... it was supposed to be on automatic flight$Rto the Moon station, right?",
    ),
    T(
        "Scientist C",
        "And weren't we eaten by the whale in the first place......?",
    ),
    T(
        "Scientist B",
        "Then you're saying this is the inside of the whale's belly!?$RA desert inside a belly is unheard of!!",
    ),
    T("Man Calling Himself Hastur", "............"),
    T(
        "Man Calling Himself Hastur",
        "............Gather the shuttle crew.",
    ),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RAfterward, I gathered all ten people aboard the mini shuttle$Rand explained the situation.$RThen we formed a three-person survey team and surveyed the area around the shuttle.",
    ),
    T(
        " ",
        "......But after a few transmissions...... the survey team stopped responding,$Rand never returned to the shuttle......",
    ),
    T("Emil", "Hm? <name>, what's wrong?"),
    T(
        " ",
        "You told them you had a little errand and that everyone should go ahead.",
    ),
    T(
        "Titus",
        "Understood. Then we'll be waiting$Rin front of the El Ciel tower.",
    ),
    T("R'lyeh", "Geez! Hurry up and get it done, okay!"),
    T("Tita", "We'll be waiting for you, ma'am♪"),
    T(
        "Hastur",
        "Kukuku, I was finally able to enter El Ciel......",
    ),
    T(
        "Hastur",
        "This feeling of my power being sealed inside...... so this is$Rthe barrier's power from that adventurer's memory......",
    ),
    T(
        "Hastur",
        "To think the power of eternal peace is a barrier that suppresses power......",
    ),
    T(
        "Hastur",
        "I'll make use of this barrier's power, Titania Dragon......!",
    ),
    T("Hastur", "Kukuku, hahahahaha......!!"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RSeveral days passed with the survey team still not back.",
    ),
    T(
        " ",
        "The shuttle's food ran low, a search party was formed to look for the survey team,$Rand more of the scientists left the shuttle.",
    ),
    T(
        " ",
        "Before I knew it, all that remained in the shuttle$Rwere me, Laura, and one scientist......",
    ),
    T("Laura", "Hey, Papa...... my head...... hurts......"),
    T(
        "Man Calling Himself Hastur",
        "Y-yes...... I'll get you some headache medicine now......",
    ),
    T(
        "Scientist A",
        "Chief...... I'm sorry, could I have some medicine too?$RMy head has been hurting since this morning......",
    ),
    T(
        "Man Calling Himself Hastur",
        "You too......$RI've been a little dizzy myself......",
    ),
    T(
        "Scientist A",
        "Maybe the air pressure here is lower than on Earth.$RI think that might be what's causing the headaches......",
    ),
    T(
        "Man Calling Himself Hastur",
        "Hmm...... so it should subside once we get used to it......",
    ),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RAnd so a few more days went by.",
    ),
    T(
        " ",
        "We who remained in the shuttle waited for word from the survey team and the search party,$Rbut in the end no contact ever came from them.",
    ),
    T(
        " ",
        "Our ailments, which we had expected to pass soon, showed no sign of improving,$Rand the two with headaches began complaining of tightness in their chests,$Rtheir symptoms visibly worsening......",
    ),
    T(" ", "And then...... tragedy struck."),
    T("Laura", "Papa...... I...... it hurts......"),
    T(
        "Man Calling Himself Hastur",
        "It's all right...... Papa is here.$RIf you take your medicine, you'll get better soon.",
    ),
    T("Scientist A", "Guh...... uuuuugh......!"),
    T("Man Calling Himself Hastur", "......Hm?"),
    T("Man Calling Himself Hastur", "Are you all right too......?"),
    T("Scientist A", "U...... uuuuuuugh......!!!!"),
    T("Man Calling Himself Hastur", "H-hey, you----"),
    T("Scientist A", "Chief...... run......----"),
    T("Scientist A", "Uaaaaaaaaaaaaaah!!!"),
    T("Man Calling Himself Hastur", "Wha-!!!"),
    T(
        "Man Calling Himself Hastur",
        "W-what is that form!? What happened!?",
    ),
    T("Transformed Scientist", "Wooooooooaaaah!!"),
    T("Man Calling Himself Hastur", "Ugh!"),
    T("Laura", "Papa......!"),
    T("Man Calling Himself Hastur", "Laura...... we're running!"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RI took Laura by the hand and escaped from the shuttle.$RI kept running through the desert outside like a madman.",
    ),
    T(
        "Man Calling Himself Hastur",
        "Haah...... haah......!$RAre we safe if we get this far......?",
    ),
    T("Laura", "Papa...... my chest hurts...... it hurts......!"),
    T(
        "Man Calling Himself Hastur",
        "S-sorry! I made you run too hard.",
    ),
    T(
        "Man Calling Himself Hastur",
        "I'll carry you on my back, so hang in there a little longer!",
    ),
    T(
        "Man Calling Himself Hastur",
        "(Could Laura too...... turn into that form......?)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(No, let's stop thinking about that right now.$RJust think about getting to a safe place......---)",
    ),
    T("Transformed Human", "Wooooaaah......!"),
    T("Man Calling Himself Hastur", "Wh......at......?"),
    T("Transformed Human", "Wooooooooaaaah!!"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$R......When I thought it was all over,$RI closed my eyes and held Laura tight.",
    ),
    T("Laura", "Pa......pa............---"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RBut Laura's form slipped away from between my arms and vanished......",
    ),
    T("Transformed Human", "Wooooooooaaaah......"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RIn place of Laura's voice,$RI heard the monster's shrieks......",
    ),
    T("Man Calling Himself Hastur", "What happened......?"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RWhen I opened my eyes, there was a monster$Rstanding between me and the monster as if to protect me......",
    ),
    T("Transformed Human", "Wooooooooaaaah......aa......aa......!"),
    T("Man Calling Himself Hastur", "A-a per...son......?"),
    T("Transformed Laura", "............"),
    T("Man Calling Himself Hastur", "Wait!!"),
    T(
        "Man Calling Himself Hastur",
        "Wait...... Laura...... you're Laura, aren't you......?",
    ),
    T("Transformed Laura", "............Uu!"),
    T("Transformed Laura", "Wooooooooaaaah!!"),
    T("Man Calling Himself Hastur", "Laura...... ! Lauraaaaaaa!!!"),
    T(
        " ",
        "[Man Calling Himself Hastur] (narration)$RAfter this, Laura left that place.$RLooking back now, I think she still had feelings for me,$Rand left without attacking me......",
    ),
    T(
        " ",
        "But at that time, from what had happened before my eyes and my fear of the monsters,$Rmy legs were frozen and I couldn't even move.",
    ),
    T(
        " ",
        "The unfortunate part was that my scientist's mind stayed partly calm.$RA person had come out of the monster Laura had defeated...... and seeing that,$Rall sorts of thoughts raced through my head like a flash of my life before my eyes.",
    ),
    T(
        " ",
        "\"Maybe if I defeat Laura, now turned into that monster,$RI could set Laura free.\" That's what I thought.",
    ),
    T(
        " ",
        "But I had only just learned a deep fear of that monster that was Laura......$RAnd I was made to feel my own powerlessness......",
    ),
    T(
        " ",
        "The responsibility of a father who wants to save his daughter Laura, who must save her,$Rand my love for her......",
    ),
    T(
        " ",
        "But I want to save her and cannot......$RI don't want to die, so I don't fight back, and I don't save her.",
    ),
    T(
        " ",
        "All sorts of human emotions overflowed, clashed, and struggled against each other......$RBefore long my head was about to burst...... and a sudden headache struck me.",
    ),
    T(
        " ",
        "\"If only I had power, I could have saved Laura......\" A senseless$Rcraving for power crossed my mind...... and my consciousness cut off.",
    ),
    T("Emil", "Oh, heeey! <name>!"),
    T("R'lyeh", "Finally here!"),
    T("Titus", "R'lyeh, you should learn to wait a little longer."),
    T(
        "Marsha",
        "Come on! Let's head straight to Titania Dragon's place♪",
    ),
    T("Hastur", "(............Guh!!)"),
    T("Tita", "W-what's wrong, <name>!"),
    T(
        "Hastur",
        "(<name> damn you...... you're resisting at the very last moment,$Rare you......?)",
    ),
    T(
        "Hastur",
        "(But I'll have you stay quiet a while longer......$RUntil the time I dispose of Titania Dragon......)",
    ),
    T(
        "Emil",
        "<name>...... I knew it, you$Rseem off somehow......?",
    ),
    T(
        " ",
        "You said it was nothing and that you should hurry to Titania Dragon.",
    ),
    T(
        "Belial",
        "Well, it's <name> we're talking about,$Rprobably all the recklessness so far has caught up and the body is straining.$RWe might be better off reporting to Emil Dragon quickly and letting them rest.",
    ),
    T("Emil", "......I...... guess so......"),
    T("Emil", "............"),
    T("Hastur", "(Emil...... sharp one, aren't you......)"),
    T(
        "Hastur",
        "(But I can't be found out here. It's only a little longer......)",
    ),
    T(
        "Man Calling Himself Hastur",
        "What you saw of my memory, that is$Rthe last memory of when I lived as a human.",
    ),
    T(
        "Man Calling Himself Hastur",
        "Most likely, I turned into a monster after that too.",
    ),
    T(
        "Man Calling Himself Hastur",
        "I couldn't save my daughter......",
    ),
    T(
        "Man Calling Himself Hastur",
        "Because I was weak...... that self-blame unsettled my heart,$Rand with so many bad thoughts and fears, my heart had reached its limit.",
    ),
    T(
        "Man Calling Himself Hastur",
        "And what was born to protect that weak self of mine$Ris the evil me that's outside right now......",
    ),
    T(
        "Man Calling Himself Hastur",
        "It must be my other form, created by the weakness of my heart.",
    ),
    T(
        "Man Calling Himself Hastur",
        "Right now he is trying to revive the giant whale that swallowed me, the one he calls \"Cthulhu,\"$Rand destroy the world completely.$RIf this goes on, the world will be in terrible trouble......",
    ),
    T(
        "Man Calling Himself Hastur",
        "That's why...... I have a favor to ask of you.",
    ),
    T(
        "Man Calling Himself Hastur",
        "I'll use my entire existence to resist Hastur, who controls this mind.$RAt that moment, his hold will surely loosen.",
    ),
    T(
        "Man Calling Himself Hastur",
        "Use that opening to get out of here and take back your own body.",
    ),
    T(
        "Man Calling Himself Hastur",
        "And then defeat me...... the other me who became a monster$Rand keeps committing evil deeds.",
    ),
    T(
        "Man Calling Himself Hastur",
        "You have a very strong power, even I can tell that.$RSo...... will you do this for me?",
    ),
    Ask("What will you do?", &["Refuse"], &[]),
    T(
        " ",
        "<name> said that not only themself$Rbut Hastur should leave this place together with them.",
    ),
    T("Man Calling Himself Hastur", "Me too, together......?"),
    T(
        "Man Calling Himself Hastur",
        "Don't be ridiculous. Even if I got out, what could I do?$RI couldn't even save Laura...... a powerless man like me......",
    ),
    Ask(
        "That's......",
        &["You can become strong by becoming an adventurer"],
        &[],
    ),
    T(
        " ",
        "<name> said that they could become adventurers together and$Rgrow strong, then stop Hastur's ambitions together,$Rand travel to restore Laura.",
    ),
    T(
        "Man Calling Himself Hastur",
        "Me getting strong and stopping that guy...... and saving Laura too...... huh......",
    ),
    T(
        "Man Calling Himself Hastur",
        "............$RHeh............",
    ),
    T(
        "Man Calling Himself Hastur",
        "Hahaha, I see, I never thought of that.",
    ),
    T(
        "Man Calling Himself Hastur",
        "But could I really do it......?$RGet a power as strong as yours...... a strong power that can fight$Reven against monsters......",
    ),
    Ask("That's---", &["We'll help"], &[]),
    T(
        " ",
        "<name> said that, to become strong,$Rthey and their companions would all help.",
    ),
    T(
        "Man Calling Himself Hastur",
        "If you'll help me, that would be reassuring......",
    ),
    T(
        "Man Calling Himself Hastur",
        "Haha, hearing that, I'm starting to feel$Rthat going on an adventure with you all wouldn't be so bad.",
    ),
    T(
        "Man Calling Himself Hastur",
        "But my body is already being used by the monster.$RIn effect, I can't go out into the outside world......$RDo you have some idea?",
    ),
    Ask("That's......", &["Talk about the Power of Feelings"], &[]),
    T(
        " ",
        "<name> said, including the story of how Tita and Emil were revived,$Rthat the Power of Feelings might make it work out somehow.",
    ),
    T(
        "Man Calling Himself Hastur",
        "You mean create my body with the Power of Feelings......",
    ),
    T(
        "Man Calling Himself Hastur",
        "I see, I too was revived after touching the Power of Feelings......$RIt's worth a gamble.",
    ),
    T(
        "Man Calling Himself Hastur",
        "Got it. Then you and I, the two of us, will escape from here.",
    ),
    T(
        "Man Calling Himself Hastur",
        "However, this means relying on your power.$RSorry, but will you help me?",
    ),
    Ask("What will you do?", &["Of course"], &[]),
    T(
        " ",
        "<name> said they'd of course help,$Rbut asked how they would get out of here.",
    ),
    T(
        "Man Calling Himself Hastur",
        "This is inside the mind of the evil Hastur that dwells within you.$RBut in reality your body is being controlled through the ability called possession,$Rand your heart is still in your own body.",
    ),
    T(
        "Man Calling Himself Hastur",
        "In other words, if you can cancel the possession on your body,$Ryou should be able to take back control of your body.",
    ),
    T(
        "Man Calling Himself Hastur",
        "And your companions should have told you the way to cancel possession.",
    ),
    T(
        "Man Calling Himself Hastur",
        "If you strongly wish not to be possessed, that alone keeps it from entering your body,$Rand even one already possessing can be driven out......",
    ),
    T(
        "Man Calling Himself Hastur",
        "However, the reason you can't take back control of your body right now$Ris probably that your power isn't enough.",
    ),
    T(
        "Man Calling Himself Hastur",
        "But if I hand this power of mine to you......!",
    ),
    T("Man Calling Himself Hastur", "Surprised?"),
    T(
        "Man Calling Himself Hastur",
        "That's right, it's the \"Power of Feelings\" you've all been using until now.",
    ),
    T(
        "Man Calling Himself Hastur",
        "The me in monster form$Rgot the \"Power of Feelings\" from a certain device and grew strong.",
    ),
    T(
        "Man Calling Himself Hastur",
        "But, because he took in too much Power of Feelings, it overflowed,$Rand I suppose the overflowing power formed my consciousness and my form in the inner world.",
    ),
    T(
        "Man Calling Himself Hastur",
        "The \"Power of Feelings\" I can wield is only a little......$RBut with this power, you should be able to resist Hastur's control.",
    ),
    T(
        "Man Calling Himself Hastur",
        "However, handing over my Power of Feelings$Rmeans that my heart will enter you too.",
    ),
    T(
        "Man Calling Himself Hastur",
        "With my heart entering you, I don't know$Rwhat effect it will have on your personality......$RAre you really...... sure about this?",
    ),
    Ask("Are you sure?", &["Of course!"], &[]),
    T("Man Calling Himself Hastur", "I see...... thank you."),
    T("Man Calling Himself Hastur", "Now, take it!"),
    T(
        " ",
        "Hastur's heart, and the Power of Feelings that shapes his heart, flow into you......!",
    ),
    T(
        "Man Calling Himself Hastur",
        "My heart and power are with you.",
    ),
    T(
        "Man Calling Himself Hastur",
        "Now, let's get out of this place right away!",
    ),
    T(
        " ",
        "<name> and Hastur together$Rchanneled the Power of Feelings to drive out the evil presence dwelling in the body.",
    ),
    T("Emil", "Titania Dragon!"),
    T(
        "Titania Dragon",
        "Hello, Emil, and everyone else too.$RWelcome♪",
    ),
    T(
        "R'lyeh",
        "Titania Dragon, actually we have a favor to ask......---",
    ),
    T(
        "Titania Dragon",
        "W-when you say you have a favor to ask, I don't get a very$Rgood feeling about it...... what is it?",
    ),
    T(
        "Hastur",
        "(......Damn...... it seems to be resisting with some troublesome power...... Guuh!)",
    ),
    T(
        "Emil",
        "Emil Dragon asked us to investigate the Emil World,$Rand told us to come report when we're done.",
    ),
    T("Emil", "So we'd like you to send us to Emil Dragon......"),
    T("R'lyeh", "Heeey, come on, please? Titania Dragon!"),
    T(
        "Titania Dragon",
        "Whaaat...... what do you all take me for......",
    ),
    T("Titania Dragon", "I'm a Guardian, you know?"),
    T("Tita", "P-please, Titania Dragon......"),
    T(
        "Titania Dragon",
        "U-um...... I'm weak when big sister Tita asks......",
    ),
    T("Titania Dragon", "Fine, I'll send you."),
    T(
        "R'lyeh",
        "Hey! Aren't you acting way too different from when I asked!?",
    ),
    T(
        "Belial",
        "Now, now, calm down, R'lyeh.$RHe's sending us in the end, so it's fine, isn't it?",
    ),
    T(
        "R'lyeh",
        "Something about this doesn't sit right...... oh well!$RThen Titania Dragon, we're counting on you!",
    ),
    T(
        "Titania Dragon",
        "Okay, but wait a moment.$RI'm going to prepare the spell now......",
    ),
    T(
        "Hastur",
        "(............Now......! Right now his attention is on preparing the spell!)",
    ),
    T("Hastur", "(Prepare yourself...... Titania Dragon!!)"),
    T("Titus", "H-hey! What are you doing, <name>!!"),
    T("Emil", "<name>......! I knew it, you......!"),
    T(
        "Hastur",
        "(Guh...... damn you <name>......!$RTo resist this far...... guh!!)",
    ),
    T(
        "Titania Dragon",
        "Aww, as expected of <name>.$RI went to the trouble of showing an opening to make you attack me......",
    ),
    T(
        "Titania Dragon",
        "Now my plan of coolly defeating that villain$Rand showing my dignity as a Guardian is ruined♪",
    ),
    T("Hastur", "(W-what......!?)"),
    T(" ", "Titania Dragon's magic$Rrestrained <name>!!"),
    T(
        "Titania Dragon",
        "You, you're passing yourself off as <name> quite well,$Rbut who are you?",
    ),
    T(
        "Titania Dragon",
        "Judging from your presence, are you controlling the body through possession?",
    ),
    T("Hastur", "(Kukukukuku)"),
    T("Belial", "Hastur!?"),
    T("R'lyeh", "W-why from <name>'s body!?"),
    T(
        "Emil",
        "I did sense an evil presence$Rcoming from <name>'s body.",
    ),
    T("Emil", "But I never thought it would be you...... Hastur."),
    T(
        "Hastur",
        "As expected of Titania Dragon...... to think you even sensed that I would$Ruse this body to attack you.$RYou don't call yourself a Guardian for nothing, I see.",
    ),
    T(
        "Titania Dragon",
        "Well, yes. You may have been able to completely hide your own presence$Rusing <name>'s body, but it seems you couldn't$Rhide your murderous intent toward me.",
    ),
    T("Hastur", "Kukuku...... I see, that was a blind spot."),
    T(
        "Hastur",
        "Under <name>'s strong resistance,$RI may have rushed things more than I should have.",
    ),
    T("Hastur", "But...... none of that matters anymore."),
    T(
        "Hastur",
        "What I came to El Ciel for has already been accomplished.$RThere's no need to force a fight with Titania Dragon here.",
    ),
    T("Emil", "What is your goal!$RWhy did you use <name>?"),
    T(
        "Hastur",
        "What, have you forgotten?$RWhat I kindly told you once...... kukuku.",
    ),
    T("Tita", "The whale's...... revival......"),
    T(
        "Hastur",
        "That's right, the revival of the whale you all fear...... Cthulhu!",
    ),
    T("Marsha", "B-but, Emil Dragon has the whale sealed!"),
    T("Emil", "She's right, Hastur!"),
    T("Emil", "You know it too, the power of Emil Dragon......"),
    T("Emil", "You can't defeat Emil Dragon and break the seal!"),
    T("Hastur", "Kukuku, I know that perfectly well."),
    T(
        "Hastur",
        "But what if I told you there was a way to break the seal without defeating Emil Dragon......--",
    ),
    T("Emil", "W-what did you say......?"),
    T(
        "Titania Dragon",
        "I don't know what kind of plan you've made, but$Ras long as you're possessing <name>'s body,$Ryou can't escape my restraint!",
    ),
    T("Hastur", "Kukuku, I see, that is a problem."),
    T("Hastur", "But how foolish, Titania Dragon."),
    T(
        "Hastur",
        "Do you think I'd come strolling up to you$Rwithout any scheme at all?",
    ),
    T("Hastur", "I told you."),
    T(
        "Hastur",
        "My goal is \"the revival of Cthulhu\"......$RI came here to carry out that plan----",
    ),
    T("Hastur", "And my goal here has already been achieved!"),
    T(
        "Hastur",
        "Appearing before you was merely insurance$Rto make that plan rock solid and unshakable!!",
    ),
    T("Titania Dragon", "What on earth do you mean----"),
    T("Marsha", "W-what!?"),
    T(
        "Belial",
        "W-what...... the flow of power that was clinging to my body just now......$Rdisappeared......?",
    ),
    T("Lily", "This sensation, I remember it......"),
    T(
        "Titania Dragon",
        "Hastur...... you, don't tell me you did something to El Ciel's barrier......!!",
    ),
    T(
        "Hastur",
        "Kukuku, as you guessed, I tampered with the barrier just a little.",
    ),
    T(
        "Hastur",
        "Since I couldn't incapacitate you with a surprise attack,$RI have no more use for this body.$RIf you want it back, I'll give it back.",
    ),
    T(
        "Hastur",
        "You can all tremble and wait for the end of the world!$RKukuku...... hahahahaha!",
    ),
    T("Belial", "Damn it! Get back here!!"),
    T("Titus", "<name>! Are you all right!?"),
    T("Emil", "<name>!!"),
    T("Emil", "Are you all right!? Hold on!"),
    Ask("Are you all right?", &["I'm fine"], &[]),
    T("Tita", "I'm relieved$Rthat <name> is safe♪"),
    T("Marsha", "Seriously, you really startled us!"),
    T("Lily", "<name>, welcome back."),
    T(
        "Belial",
        "That bastard Hastur...... I'll never forgive him!",
    ),
    T(
        "R'lyeh",
        "Geez! Next time something weird possesses you,$RI'll slap it out of you myself!",
    ),
    T(
        "R'lyeh",
        "And you, don't let your guard down either! Got it?",
    ),
    T(
        "Titania Dragon",
        "Celebrating <name>'s return is nice, but$Rhonestly, things have gotten bad.",
    ),
    T("R'lyeh", "You mean Hastur, and the barrier?"),
    T("Titania Dragon", "Yes."),
    T(
        "Titania Dragon",
        "El Ciel's barrier is originally a \"sealing barrier\"$Rthat controls excessive power.",
    ),
    T(
        "Titania Dragon",
        "But now that barrier has been altered by Hastur.",
    ),
    T(
        "Titania Dragon",
        "From a barrier that controls power to a barrier that amplifies power...... that is.",
    ),
    T(
        "R'lyeh",
        "You mean it becomes like the barrier the DEM used?",
    ),
    T("Titania Dragon", "Yes, that's basically it."),
    T(
        "Titania Dragon",
        "But the situation is heading in an even worse direction.",
    ),
    T("Marsha", "What do you mean?"),
    T(
        "Titania Dragon",
        "The sealing barrier doesn't only act on people and DEMs.$RThe same goes for monsters. Which means......----",
    ),
    T(
        "Titania Dragon",
        "The whale in that great pit is no exception, either.",
    ),
    T(
        "Emil",
        "Then breaking the seal without fighting Emil Dragon means......!",
    ),
    T(
        "Titus",
        "Manipulating the barrier that suppressed the whale's power to amplify the whale's power......",
    ),
    T(
        "Titus",
        "By doing so, he intends to revive the whale from the outside,$Rseal of Emil Dragon and all......!",
    ),
    T("Titania Dragon", "Yes, I think that's exactly right."),
    T(
        "Titania Dragon",
        "That's why we need to repair El Ciel's barrier urgently.",
    ),
    T(
        "Titania Dragon",
        "I'd like to chase after Hastur right now and teach him a lesson, but......",
    ),
    T(
        "Titania Dragon",
        "Only I can repair the barrier, so I can't leave El Ciel$Rfor a while......",
    ),
    T(
        "Titania Dragon",
        "There's no telling what Hastur will do next.$RI'd like you all to chase after Hastur, but......",
    ),
    T("Titania Dragon", "Would you take this on?"),
    Ask("What will you do?", &["Let's chase after Hastur!"], &[]),
    T("Belial", "Yeah, I owe him one for what he did to <name>!"),
    T("Belial", "This time I'll beat him black and blue!"),
    T("Emil", "Yes, let's settle things with Hastur here!"),
    T("Lily", "Hastur subjugation mission, commencing."),
    T("Titania Dragon", "Thank you, everyone."),
    T(
        "Titania Dragon",
        "It seems Hastur is still in El Ciel.$RPlease hurry and chase after him.",
    ),
    T("Emil", "Got it! Everyone, let's go!!"),
];

/// Step #16, the tower lobby before the story field.
pub const EMIL_TOWER: &[Beat] = &[
    T("Emil", "<name>!"),
    T("Emil", "We're going after Hastur now. Are you ready?"),
    Ask(
        "Ready?",
        &["Let's go!", "Wait a moment!"],
        &[(
            "Emil",
            "Got it, call out to me when you're ready.$RI'll be waiting!",
        )],
    ),
    T("Emil", "Yes, let's settle things with Hastur here!"),
];

/// Step #17: the report to the Titania Dragon after Hastur's escape.
pub const DRAGON_AFTER_FIELD: &[Beat] = &[
    T(
        "Titania Dragon",
        "Hey, you came. I've been waiting for you.",
    ),
    T(
        "R'lyeh",
        "Titania Dragon!$RTell us about Belial and Lily, right now!",
    ),
    T(
        "Titania Dragon",
        "I-I'd like you to look at the crisis facing the world too, you know......$ROh well.",
    ),
    T(
        "Titania Dragon",
        "Belial and Lily were hit by Hastur's attack,$Rfell into the great hole and vanished...... That's right, isn't it?",
    ),
    T("Tita", "That's right, they fell into the hole......"),
    T(
        "Titania Dragon",
        "If they'd been blown away without a scrap left, that would be one thing,$Rbut if they fell into the hole, then they're probably fine after all.",
    ),
    T("Marsha", "What do you mean?"),
    T(
        "Titania Dragon",
        "Because it was eaten by Cthulhu, that hole is spatially a void,$Rbut inside the hole, various dimensions are mixed together.",
    ),
    T(
        "Titania Dragon",
        "So there's a chance that another dimension connects beyond that hole,$Rand Belial and Lily may have moved to another dimension and be alive.",
    ),
    T(
        "Titania Dragon",
        "I've never been inside that hole myself, so it's inevitably$Rjust a guess, but the fact that the thought-thread I attached hasn't been cut$Rmeans I don't think their bodies themselves are gone.",
    ),
    T("R'lyeh", "Then Belial and Lily are alive, right!"),
    T(
        "Titania Dragon",
        "It's not certain that they survived, but they definitely still exist.$RSo I'll follow the thought-thread and try to$Rfind the dimension where Belial and Lily are.",
    ),
    T("Tita", "Please do, Titania Dragon!"),
    T(
        "Titus",
        "So the chance that Belial and the others are safe has gone up.$RThat's good, R'lyeh.",
    ),
    T(
        "R'lyeh",
        "Hmph, well, I never thought Belial and Lily would die$Rthat easily anyway♪",
    ),
    T(
        "Titus",
        "Honestly, how can you say that with a straight face.",
    ),
    T(
        "Emil",
        "Then we'll leave the search for Belial and Lily to Titania Dragon......$Rand next is the matter of Hastur and Cthulhu, right?",
    ),
    T(
        "Titania Dragon",
        "Yes. First, could you tell me$Rwhat information you have about Hastur?$RI only know him from this battle.",
    ),
    Ask(
        "What will you do?",
        &["Tell about Hastur's actions and goals so far"],
        &[],
    ),
    T(
        " ",
        "<name> told them about$RHastur's actions inside Cthulhu, his actions in this incident, and$Rthe human Hastur they met$Rwhile possessed by Hastur.",
    ),
    T(
        "Titania Dragon",
        "I see...... Hastur, who was originally inside Cthulhu,$Rplotted to revive Cthulhu from the inside,$Rbut gave up after being defeated by Emil Dragon and you.",
    ),
    T(
        "Titania Dragon",
        "Then, as another means, he thought of$Rawakening Cthulhu from the outside.",
    ),
    T(
        "Titania Dragon",
        "So he used El Ciel's barrier to raise his own power,$Rand sent that power to Cthulhu to stimulate it and urge it to awaken, I'd guess.",
    ),
    T(
        "Titus",
        "Judging from his words and actions, that must be it.",
    ),
    T(
        "Tita",
        "But El Ciel's barrier has been restored now.$RSo I think Cthulhu will calm down, too, under the barrier's power!",
    ),
    T("R'lyeh", "B-but Hastur also said this."),
    T(
        "R'lyeh",
        "\"I have already sent enough power to rouse Cthulhu.$RThe seal of the barrier is nothing to me now. As long as I live,$Rthat power will remain, and time will do the rest.\" -- he said......",
    ),
    T("Marsha", "Then if we defeat Hastur, it's solved!"),
    T(
        "Emil",
        "Marsha, that's true, but...... it's not that simple.",
    ),
    T(
        "Emil",
        "Hastur is outrageously strong right now...... He's not an opponent$Rwe can beat if we fight him as we are now.",
    ),
    T(
        "Marsha",
        "But that was because he was using the power of El Ciel's barrier, right?$RThe barrier is back to normal now, so we'll be fine! Surely!",
    ),
    T("Emil", "I-is that so......? Hmm......"),
    Ask(
        "Hmm......",
        &["Tell them Hastur absorbed the 'Power of Feelings'"],
        &[],
    ),
    T(
        " ",
        "<name> told them that when Hastur possessed them,$RHastur was taking in the$R'Power of Feelings' to gain strength.",
    ),
    T(
        "Emil",
        "Whaaat!? Hastur was absorbing not only the barrier's power$Rbut the Power of Feelings too......!?",
    ),
    T(
        "Titus",
        "I see...... That explains why he was$Rincomparably stronger than before.",
    ),
    T("Marsha", "T-then...... there's nothing we can do......!?"),
    T(
        "Tita",
        "But we have Titania Dragon!$RTitania Dragon can surely defeat Hastur!",
    ),
    T(
        "R'lyeh",
        "Great idea, Tita! Even weakened, Titania Dragon is still a Guardian!",
    ),
    T(
        "R'lyeh",
        "Hastur without the barrier's power would be a piece of cake!",
    ),
    T(
        "Titania Dragon",
        "......Sorry, even if it's Big Sis Tita asking, this one is$Rtough...... maybe......",
    ),
    T(
        "Titania Dragon",
        "I'm the Guardian of the Titania world.$RIf Hastur shows up in the Titania world, I'll defeat him myself.",
    ),
    T(
        "Titania Dragon",
        "But conversely, since I have the duty of protecting the Titania world,$RI can't leave this place.",
    ),
    T(
        "Titus",
        "I see, so if Hastur flees to a world other than Titania,$RTitania Dragon can't deal with him.",
    ),
    T(
        "Titania Dragon",
        "That's right. Of course, I think he foresaw that too$Rand has already fled to another world.",
    ),
    T("Marsha", "T-then there's really nothing we can do......!"),
    T("Tita", "W-what shall we do......"),
    T("R'lyeh", "............"),
    T(
        "R'lyeh",
        "In that case, we have no choice but to take the last resort......",
    ),
    T("Titus", "R'lyeh...... do you have a plan?"),
    T(
        "R'lyeh",
        "I don't even want to use such a hot-blooded method myself......$RBut it can't be helped......",
    ),
    T("R'lyeh", "......It is --------"),
    T("Emil", "It is......?"),
    T("Titus", "............"),
    T("R'lyeh", "......In a word --------!"),
    T("R'lyeh", "......'Training'!"),
    T("Marsha", "Training......?"),
    T(
        "R'lyeh",
        "Since we can't borrow a Guardian's hand, we have to get stronger ourselves!!",
    ),
    T("Emil", "......I see, R'lyeh is right."),
    T(
        "Titus",
        "But what kind of training do you plan to do to get stronger than Hastur?$RWe don't have much time.",
    ),
    T(
        "R'lyeh",
        "Heh heh heh, the genius R'lyeh has a secret plan!",
    ),
    T("R'lyeh", "We have a reliable friend, don't we?"),
    T(
        "R'lyeh",
        "Emil's creator, and the strongest of all the Guardians, Emil Dragon!",
    ),
    T(
        "Emil",
        "I see, we just need Emil Dragon to train us!$RGreat idea, R'lyeh!",
    ),
    T("R'lyeh", "Yes, I think it'll be a brutal training regimen."),
    T(
        "R'lyeh",
        "But at a time like this, we can't be making excuses!",
    ),
    T(
        "Marsha",
        "And we can't afford any more detours...... I have no objection.",
    ),
    T("Tita", "I'm fine with it too!"),
    T("Titus", "I have no objection either."),
    T(
        "Titus",
        "There's also the report about the incident in the Titania world and the miasma in the Emil world,$Rso we should go see Emil Dragon once anyway.",
    ),
    Ask("What will you do?", &["I'm fine with it too"], &[]),
    T(
        "R'lyeh",
        "Then it's settled! Titania Dragon, we're counting on you!",
    ),
    T(
        "Titania Dragon",
        "Well, it can't be helped...... Alright everyone, let's go.",
    ),
];

/// Step #18: the report to the Emil Dragon.
pub const EMIL_DRAGON_REPORT: &[Beat] = &[
    T("Emil", "Emil Dragon!"),
    T("Emil Dragon", "Oh, it's you. Good to see you back."),
    Ask(
        "What will you do?",
        &["Tell about the Titania world and the Emil world"],
        &[],
    ),
    T(
        " ",
        "<name> told him about purifying the$Rmiasma in the Emil world and the incident in the Titania world$Rinvolving Cthulhu's revival.",
    ),
    T(
        "Emil Dragon",
        "I see...... So that's what happened......$RTo think that bastard Hastur had gotten out......$RThat explains why Cthulhu suddenly became active.$RBut first, good work purifying the miasma in the Emil world.",
    ),
    T(
        "Emil Dragon",
        "But now the source of the miasma is clear.$RThe miasma clinging to Hastur's body must have been$Rscattered across the Emil world.",
    ),
    T("Emil", "What did you say......!?"),
    T(
        "Titus",
        "Then does that mean the miasma will spread every time Hastur moves?",
    ),
    T(
        "Emil Dragon",
        "I don't know if he can control the miasma by will, but probably.",
    ),
    T(
        "Emil Dragon",
        "If Titania Dragon's prediction is right, the place Hastur flees to$Rwill be the 'Emil world'.",
    ),
    T(
        "Emil Dragon",
        "Unless we defeat Hastur, purifying the miasma will$Rgo on like a game of tag.",
    ),
    T(
        "Emil",
        "Wait a moment!$RHow do you know Hastur will come to the Emil world?",
    ),
    T("Emil Dragon", "Simple."),
    T(
        "Emil Dragon",
        "What Hastur fears now is getting taken down$Rbefore Cthulhu revives.",
    ),
    T(
        "Emil Dragon",
        "But the only ones who can stop him are those with power close to a Guardian's.$RIf he flees to a world with no Guardian, Hastur is safe.",
    ),
    T(
        "Emil Dragon",
        "In other words, the world Hastur is heading to is -------",
    ),
    T(
        "Tita",
        "The world without Emil Dragon...... the Emil world......!",
    ),
    T("Emil Dragon", "Exactly."),
    T(
        "R'lyeh",
        "But the only ones who can stop Hastur are people like us.$RSince Emil Dragon isn't there, we're the ones who have to deal with it......$RRight?",
    ),
    T(
        "Emil Dragon",
        "Well, yes...... but are you all up to it as you are now?",
    ),
    T(
        "R'lyeh",
        "No, we're not up to it!$RI fought him directly, so you can trust me on that!",
    ),
    T(
        "Titus",
        "Is that something to say with your chest puffed out......?",
    ),
    T("R'lyeh", "So, Emil Dragon, I have a request for you!"),
    T(
        "R'lyeh",
        "We need power to defeat Hastur!$REmil Dragon, please train us!",
    ),
    T("Emil Dragon", "I see, I understand well."),
    T(
        "Emil Dragon",
        "But to put it bluntly ----- it's impossible.",
    ),
    T("R'lyeh", "Impossible!? Why!? The world is in crisis!!"),
    T(
        "Emil Dragon",
        "I'm using a lot of power right now to suppress the activated Cthulhu.$RI don't have the leeway to train you.",
    ),
    T("R'lyeh", "T-that's......!"),
    T(
        "Emil Dragon",
        "Well, even if I can't, you have a strong ally$Rwho'll look after you, don't you?",
    ),
    T("Emil Dragon", "Why not have him train you?"),
    T("Titus", "......I see, Titania Dragon!!"),
    T("Emil Dragon", "Exactly♪"),
    T(
        "Emil Dragon",
        "Besides, he can't leave the Titania world,$Rso he must be getting restless.$RI'm sure he'll gladly take on your training.",
    ),
    T(
        "Emil Dragon",
        "And he's strong, you know?$RIf you're fooled by that young look, you'll get hurt.",
    ),
    T("R'lyeh", "Got it, then let's ask Titania Dragon!"),
    T(
        "Emil",
        "Somehow, between searching for Belial and Lily$Rand this, I feel bad relying on Titania Dragon so much......",
    ),
    T("Marsha", "But now is not the time to hold back."),
    T("Marsha", "Let's go to Titania Dragon right away!"),
];

/// Step #19: the Titania Dragon agrees to train the party.
pub const DRAGON_TRAINING: &[Beat] = &[
    T(
        "Titania Dragon",
        "Oh, welcome back, everyone♪$RWere Emil Dragon and Cthulhu okay?",
    ),
    T(
        "Emil",
        "Yes, it seems it was activated like Hastur said,$Rbut it seems okay for now.",
    ),
    T(
        "R'lyeh",
        "More importantly, Titania Dragon!$RWe have a request for you!",
    ),
    T("Titania Dragon", "A-again!?"),
    Ask(
        "To get stronger ---",
        &["I want Titania Dragon to train us"],
        &[],
    ),
    T(
        " ",
        "<name> explained that Emil Dragon is using his power$Ron the seal and can't train them, and that$Rthey were told to ask Titania Dragon to train them.",
    ),
    T(
        "Titania Dragon",
        "I see, if Emil Dragon can't move, it can't be helped.",
    ),
    T(
        "Titania Dragon",
        "Heh heh, but are you sure?$RIf you want to get as strong as Hastur, it'll be seriously harsh training.",
    ),
    T(
        "Titania Dragon",
        "You'll go through some really painful experiences...... Are you prepared?",
    ),
    Ask("Are you prepared?", &["I'm prepared"], &[]),
    T(
        "Emil",
        "Yes, if it's to get stronger, we can't avoid it!$RPlease do it, Titania Dragon!",
    ),
    T("Marsha", "Yes, let's do it!"),
    T(
        "R'lyeh",
        "It's really scary how you say that while smiling......$RBut I'll do it!",
    ),
    T(
        "Titus",
        "I never thought the day would come when I could spar with a Guardian of a world.$RI'll gladly take you up on it.",
    ),
    T("Tita", "Hee hee, I'm getting fired up!"),
    T("Titania Dragon", "Everyone seems motivated♪"),
    T(
        "Titania Dragon",
        "Ahaha, I haven't been getting enough exercise lately either.$RI'm really looking forward to it!",
    ),
    T(
        "Emil",
        "Where will the training be held? If it's going to be that harsh,$Rwe have to make sure we don't trouble the people of El Ciel......",
    ),
    T(
        "Titania Dragon",
        "Then shall we do it at the facility where I used to be?$RIt's surrounded by sea, so it won't trouble anyone around.",
    ),
    T("Marsha", "Then we just take my ship to the facility!"),
    T(
        "Titania Dragon",
        "Yes, I'll go ahead, so come when you're ready.",
    ),
    T(
        "Emil",
        "Alright everyone, once we're ready, let's take Marsha's ship$Rto the facility where Titania Dragon is!",
    ),
];

/// Step #20 after the training fight.
pub const TRAINING_CLEARED: &[Beat] = &[
    T(
        "R'lyeh",
        "Haa...... haa......$RI can't...... I-I can't stand up......",
    ),
    T("Marsha", "Hey Emil......... am I...... still alive......?"),
    T("Emil", "You're alive...... Marsha......"),
    T("Tita", "I'm completely worn out......"),
    T("Titus", "A-are you okay, Tita...... ugh......"),
    T(
        "Titania Dragon",
        "Heh heh heh, everyone, you endured my training well.$RBut after training beyond your limits, you've definitely gotten stronger.",
    ),
    T(
        "R'lyeh",
        "Yes...... right now I could beat anyone...... I think......",
    ),
    T(
        "Titus",
        "No...... in this state we'd even lose to Pururu......",
    ),
    T(
        "Titania Dragon",
        "A-ahaha...... I might have overdone it a little.",
    ),
    T(
        "Titania Dragon",
        "Then I'll go back to El Ciel ahead of you.$RCome after you've rested.",
    ),
    T("Titania Dragon", "I'll be waiting with a reward for you♪"),
    T("Emil", "Y-yes........."),
];

/// Step #21: the World Orb and the partner Hastur.
pub const DRAGON_REWARD: &[Beat] = &[
    T(
        "Titania Dragon",
        "Welcome back, everyone♪$RAre your bodies okay now?",
    ),
    T("Emil", "Yes, I rested a bit, so I feel better."),
    T("R'lyeh", "But my joints still hurt......"),
    T(
        "Marsha",
        "But have we become strong enough to defeat Hastur now?",
    ),
    T(
        "Titania Dragon",
        "Not with each person's power alone, I'd say.$RCombining everyone's power...... you might just barely be on equal terms.$RBut I think you can put up a good fight now.",
    ),
    T("Titus", "............"),
    T(
        "Titus",
        "By the way, there's something that's been bothering me......",
    ),
    T("Tita", "What is it, Brother?"),
    T(
        "Titus",
        "We've definitely become stronger.$RWe might be able to defeat Hastur now.",
    ),
    T("Titus", "But...... how do we fight Hastur?"),
    T("Marsha", "Ah.........!"),
    T(
        "R'lyeh",
        "T-Titania Dragon would know, wouldn't you?$RLook, you fought him in the last battle......",
    ),
    T(
        "Titania Dragon",
        "Hmm, I think I could sense power as great as Hastur's.$RBut if he suppresses that power and possesses someone,$RI probably can't detect his presence...... I think......",
    ),
    T(
        "Titus",
        "Knowing how cunning Hastur is, he'll probably hide$Runtil Cthulhu revives......",
    ),
    T("Emil", "W-what do we do......!"),
    T("Tita", "Th-this is troubling......"),
    T("Man Calling Himself Hastur", "(......<name>.........)"),
    T(
        "Man Calling Himself Hastur",
        "(......Can you hear me......<name>......!)",
    ),
    Ask("!?", &["......!!"], &[]),
    T(
        "Man Calling Himself Hastur",
        "(......From your reaction, you can hear me......)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(You seem to wonder why you can suddenly hear me.)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(I've been watching you the whole time. After training under$RTitania Dragon, your ability to use the Power of Feelings has grown stronger ------$RThat's probably why you can now hear my voice.)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(Of course, I heard the conversation until just now as well.)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(I...... can sense that Hastur's presence.)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(I am, in a sense, him as well. Just by him being nearby,$RI should be able to feel his presence.)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(He is wrapped in more of Cthulhu's miasma than can be wiped away.$RHave Titania Dragon detect the miasma and narrow down$Rthe area where Hastur is. Then I go there.$RThat will definitely let us find him.)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(So...... please relay my words to Emil and the others...... I beg you.)",
    ),
    Ask(
        "What will you do?",
        &["Relay Hastur's words to Emil and the others"],
        &[],
    ),
    T(
        " ",
        "<name> relayed the words of the Hastur$Rdwelling in their heart to Emil and the others.",
    ),
    T(
        "Emil",
        "The soul of Hastur dwelling in your heart...... right, you mentioned that before.$RIf that's true, it does seem we could track Hastur......",
    ),
    T("Emil", "Titania Dragon, can you detect miasma?"),
    T(
        "Titania Dragon",
        "Hmm, if I have to search the whole Emil world, it'll take some time.",
    ),
    T("Titania Dragon", "But I think I can do it."),
    T(
        "R'lyeh",
        "But...... that soul is still just a splinter of that Hastur, isn't it?$RCan we trust it......?",
    ),
    T(
        "Titus",
        "I agree. I can't trust it unreservedly either......",
    ),
    T(
        "Marsha",
        "Right, we could get attacked from behind all of a sudden......$RThat's possible, after all......",
    ),
    T(
        "Man Calling Himself Hastur",
        "(......I knew it wouldn't work...... well, that's only natural......)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(<name>...... I'm sorry.$RI made you go through unpleasant things too......  --------)",
    ),
    T("Tita", "............"),
    T("Tita", "I...... I believe in him!"),
    T("Emil", "Tita!?"),
    T("Man Calling Himself Hastur", "(......!!)"),
    T(
        "Tita",
        "That good-hearted Hastur put his own body on the line$Rto save <name>!",
    ),
    T(
        "Tita",
        "If he were planning to betray us, I think <name> would$Rstill be taken over right now!",
    ),
    T("Tita", "So I...... believe in Hastur's good will."),
    T("Emil", "Tita........."),
    T("Emil", "Yes, if Tita believes, then I believe too."),
    T(
        "Titus",
        "That's my sister for you......! Her saintly generosity is the best in the world.",
    ),
    T("Titus", "If Tita believes, then I'll believe too."),
    T("Marsha", "As Tita says, he definitely helped <name>......"),
    T("Marsha", "I'll believe too, in Hastur...... -san."),
    T(
        "R'lyeh",
        "Heh, well, it does make sense.$RIf everyone believes, then I'll believe too♪",
    ),
    T("Titania Dragon", "Looks like we've reached an agreement."),
    T(
        "Titania Dragon",
        "Then, <name>.$RI'd like you to take a training completion test.",
    ),
    T("Emil", "A completion test?"),
    T(
        "Titania Dragon",
        "Having gone through my training, you've surely not only grown stronger,$Rbut also improved your skill at wielding the Power of Feelings.",
    ),
    T(
        "Titania Dragon",
        "Now, use the Power of Feelings yourself$Rand form the soul of Hastur dwelling in your heart, right here.",
    ),
    T(
        "Man Calling Himself Hastur",
        "(Is such a thing...... possible?)",
    ),
    T("Man Calling Himself Hastur", "(...............)"),
    T(
        "Man Calling Himself Hastur",
        "(But if it's possible...... I'd gladly ask for it.)",
    ),
    T(
        "Man Calling Himself Hastur",
        "(I...... have to stop that guy's evil deeds.$RI have a responsibility to settle the sins he committed.)",
    ),
    T("Man Calling Himself Hastur", "(So...... please.)"),
    Ask("What will you do?", &["Pour in the Power of Feelings"], &[]),
    T(
        " ",
        "<name> poured in the Power of Feelings$Rto call the soul of Hastur dwelling in their heart$Rto this place.",
    ),
    T("Marsha", "L-look! So much Power of Feelings......!!"),
    T(
        "Emil",
        "Amazing...... to produce this much power$Rfrom <name> alone......!",
    ),
    T(" ", "<name>'s Power of Feelings$Ris converging......!"),
    T("R'lyeh", "A-a person......!?"),
    T(
        "Man Calling Himself Hastur",
        "Ugh...... Where am I.........",
    ),
    T("Titania Dragon", "Success, <name>."),
    T(
        "Marsha",
        "Huh......?$RThat means, this person is...... Hastur?",
    ),
    T("Tita", "Hello, Mr. Hastur♪"),
    T(
        "Hastur",
        "......A-ah......$RI was watching from inside <name>.$RThank you...... for believing in me.",
    ),
    T("R'lyeh", "You're so honest for a splinter of Hastur......"),
    T(
        "Emil",
        "He seems fundamentally different from that vicious Hastur.",
    ),
    T("Tita", "Yes♪ He's mature and wonderful♪"),
    T("Titus", ".............!?"),
    T(
        "Titus",
        "Sorry, but Tita is my sister.$RIf you want to get close to my sister, you'll need my permission.",
    ),
    T("Marsha", "T-Titus...... calm down a little."),
    T("Hastur", "Hahaha...... What a lively party."),
    Ask(
        "You're with us too",
        &["From now on you're a member of the party"],
        &[],
    ),
    T("Hastur", "Me......? Is that alright?"),
    T("Emil", "Of course, Hastur...... -san!"),
    T(
        "Emil",
        "......Ahaha, after everything that's happened, it feels strange.",
    ),
    T("Marsha", "Right, let's get used to it slowly."),
    T(
        "R'lyeh",
        "Until we stop Cthulhu's revival, we're going to work you hard,$Rso be prepared!",
    ),
    T("Tita", "Nice to meet you, Mr. Hastur♪"),
    T("Titus", "Nice to meet you......"),
    T(
        "Titus",
        "But if you get near Tita without good reason --------",
    ),
    T("Marsha", "Yes yes, we get it, we get it......"),
    T(
        "Hastur",
        "Haha...... I'm counting on you.$REmil, Marsha, R'lyeh, Tita, Titus.",
    ),
    T(
        "R'lyeh",
        "Well then, now that Mr. Hastur's revival is done......",
    ),
    T(
        "R'lyeh",
        "It's the long-awaited reward time from Titania Dragon!!",
    ),
    T("Titania Dragon", "Ah, that's right, I almost forgot."),
    T(
        "Titania Dragon",
        "I don't know if it counts as a reward......$RWhat I want to give you is actually this.",
    ),
    T(" ", "Received the 'World Orb'."),
    T("Emil", "What's this crystal ball?"),
    T(
        "Titania Dragon",
        "This is called a 'World Orb', a crystal that has existed since ancient times.$RIt's said that it can be filled with the Power of Feelings.",
    ),
    T(
        "Titania Dragon",
        "There's a legend that by using a World Orb filled with the Power of Feelings,$Ryou can create a powerful weapon called a 'Divine Weapon'.",
    ),
    T(
        "Marsha",
        "Divine Weapon......?$RW-what kind of weapon is that......?",
    ),
    T(
        "Titania Dragon",
        "......Actually, this is truly a legend from ancient times,$Rand I don't know the details either......",
    ),
    T(
        "Titania Dragon",
        "But it's said that the Divine Weapon can amplify the wielder's Power of Feelings$Rand let them wield even greater power.",
    ),
    T(
        "R'lyeh",
        "Th-that's amazing, this Divine Weapon thing!!$RIf such a thing really exists, we might be able to beat Hastur......!",
    ),
    T("Titania Dragon", "Yes, it might be possible."),
    T("Titania Dragon", "So, I'll entrust this orb to you."),
    T(
        "Titania Dragon",
        "As for the legend of the Divine Weapon, if you go to a 'place where the world's knowledge is gathered',$Rthere might be a record.",
    ),
    T("Emil", "Yes, understood, Titania Dragon."),
    T(
        "Marsha",
        "Heh heh, you might want to look into it when you have time♪",
    ),
    T(
        "Titania Dragon",
        "If you ever lose the World Orb, come to me anytime.$RIf you keep me company while I'm bored, I might just give you another♪",
    ),
    T(
        "Titania Dragon",
        "Now then, I'll start tracking the traces of the miasma Hastur gives off.",
    ),
    T(
        "Titania Dragon",
        "I'll contact you when I find something, so wait a little while.",
    ),
    T("Tita", "Please take care of it, Titania Dragon♪"),
];
