//! `BitMask<T>` flag enums of the quest, world, job-change and event records (one `MaskFlags` impl each). The stored
//! mask key is the enum name, or the `key` given when the stored name is not a Rust identifier.

use lumeris_db::actor::MaskFlags;

macro_rules! flags {
    ($(#[$m:meta])* $name:ident $(key $key:literal)? { $($v:ident = $bits:expr),* $(,)? }) => {
        $(#[$m])*
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($v = $bits),* }
        impl MaskFlags for $name {
            const KEY: &'static str = flags!(@key $name $($key)?);
            fn bits(self) -> i32 {
                self as i32
            }
        }
    };
    (@key $name:ident) => { stringify!($name) };
    (@key $name:ident $key:literal) => { $key };
}

flags! {
    /// Downtown job board quest for the Eco-bo Alma partner.
    EcoboJob { QuestStarted = 0x1, QuestComplete = 0x2 }
}

flags! {
    /// Maos in the Minority Representative's Room, first conversation.
    OMASI { FirstTalkDone = 0x1 }
}

flags! {
    /// Onigiri Kado reward quest at Demon's Rock Bed.
    OnigiriKadoQuest key "鬼斩破加多任务标记" { GotFirstReward = 0x1, GotSkillPointReward = 0x2 }
}

flags! {
    /// DEM beginner quest progress.
    DEMNewbie {
        GotEp = 0x1, HeardFormChangeIntro = 0x2, GotModParts = 0x4, DemicModDone = 0x8, AskedToHitTarget = 0x10,
        TalkedToMysteriousWoman = 0x20, MetLabGuide = 0x40,
    }
}

flags! {
    /// Dual job quest progress.
    DJQuest {
        Started = 0x1, OrbsCollected = 0x2, PuzzleSolved = 0x4, BossUnlocked = 0x8, Learned = 0x10,
        FraiseItemsGiven = 0x20, UptownUnlocked = 0x40, SwitchStarted = 0x80, SwitchBossDone = 0x100,
    }
}

flags! {
    /// Breeder (Tame) job quest progress.
    Jjxs key "jjxs" {
        Started = 0x1, InterviewPending = 0x2, InterviewFailed = 0x4, AnsweredCorrectly = 0x8, InterviewPassed = 0x10,
        FirstTestPassed = 0x20, GotBreederBrooch = 0x40, FirstTestStarted = 0x80, SecondTestStarted = 0x100,
    }
}

flags! {
    /// Christmas event trivia kings.
    Sdj key "sdj" { ChristmasTriviaDone = 0x1, OrdinaryTriviaDone = 0x2, WinterTriviaDone = 0x4 }
}

flags! {
    /// Courage Contest haunted house event.
    Obake key "obake" {
        SwitchActive = 0x1, PuppetChecked = 0x2, GotKey = 0x4, GotKey2 = 0x8, SecondRun = 0x10, BlackOrbUsed = 0x20,
        DoorOpened = 0x40, PuppetChecked2 = 0x80, DoorOpened2 = 0x100, MetGirl = 0x200, Completed = 0x400,
        Completed2 = 0x800, FirstRun = 0x1000,
    }
}

flags! {
    /// Easter egg hunt event.
    Easter key "easter" {
        Started = 0x1, TalkedToDumpty = 0x2, FoundEgg1 = 0x4, FoundEgg2 = 0x8, FoundEgg3 = 0x10, FoundEgg4 = 0x20,
        FoundEgg5 = 0x40, AllEggsFound = 0x80, EggMakingStarted = 0x100, GotReward = 0x200,
    }
}

flags! {
    /// Fireworks Festival event.
    Hanabi1 key "hanabi1" {
        FirstTalkDone = 0x1, WishLanternLit = 0x2, SecondTalkDone = 0x4, GotFoxHaori = 0x8, GotFoxKimono = 0x10,
        FoodGiven = 0x20, FoodEaten = 0x40, GotHanten = 0x80,
    }
}

flags! {
    /// Halloween event quest.
    Wsj key "wsj" {
        Started = 0x1, SentToApprentice = 0x2, BoundaryStone = 0x4, TalkedToShopClerk = 0x8, TalkedToBaby = 0x10,
        BroomQuest = 0x20, GotBroom = 0x40, GotBroomDx = 0x80, GotNecklace = 0x100, LoverVanished = 0x200,
        GotCandy = 0x400, ContractMade = 0x800, ItemGiven1 = 0x1000, ItemGiven2 = 0x2000, ItemGiven3 = 0x4000,
    }
}

flags! {
    /// Nanatsumori Academy ghost event.
    Nanatumori key "nanatumori" {
        GhostTalk1 = 0x1, Statue1 = 0x2, Corridor1 = 0x4, Aquarium1 = 0x8, BasementVisited = 0x10,
        TalkedToMessia1 = 0x20, TalkedToCrim1 = 0x40, GhostTalk2 = 0x80, Statue2 = 0x100, Corridor2 = 0x200,
        TalkedToMessia2 = 0x400, Corridor3 = 0x800, GhostAppeared = 0x1000, TalkedToCrim2 = 0x2000,
        TalkedToMessia3 = 0x4000, GhostTalk3 = 0x8000, GhostTalk4 = 0x10000, TaskAccepted = 0x20000,
        TaskCompleted = 0x40000, Finished = 0x80000, GotItem = 0x100000, GotItem2 = 0x200000, Aquarium2 = 0x400000,
    }
}

flags! {
    /// New Year seasonal event progress.
    Newyear key "newyear" {
        Started = 0x1, VisitedShrine = 0x2, DrewFortune = 0x4, GotGreatLuck = 0x8, NianBeastAppeared = 0x10,
        NianBeastDefeated = 0x20, RiceCakeQuestStarted = 0x40, RiceCakeQuestDone = 0x80, GotRedEnvelope = 0x100,
        Completed = 0x200,
    }
}

flags! {
    /// Summer Festival seasonal event progress.
    Natsumatsuri key "natsumatsuri" {
        Started = 0x1, TalkedToAsagi = 0x2, GoldfishStarted = 0x4, ScoopedGoldfish = 0x8, GotShavedIce = 0x10,
        GotMask = 0x20, GotYukata = 0x40, FireworksPrepared = 0x80, WatchedFireworks = 0x100, Completed = 0x200,
    }
}

flags! {
    /// Valentine seasonal event progress.
    Valentine key "valentine" {
        Started = 0x1, TalkedToCupid = 0x2, GatheredMaterials = 0x4, MadeChocolate = 0x8, GaveChocolate = 0x10,
        ConfessionSucceeded = 0x20, ConfessionFailed = 0x40, GotReward = 0x80, FanQuestStarted = 0x100,
        FanQuestDone = 0x200,
    }
}

flags! {
    /// White Day seasonal event progress.
    Whiteday key "whiteday" {
        Started = 0x1, TalkedToMint = 0x2, GatheredMaterials = 0x4, MadeMarshmallow = 0x8, GaveGift = 0x10,
        ReturnGiftSucceeded = 0x20, GotReward = 0x40, SpecialQuestStarted = 0x80, SpecialQuestDone = 0x100,
    }
}

flags! {
    /// Halloween ghost candy handouts received.
    Halloween_02 { GotSecretCandyFromEnvoy = 0x1, GotGiftFromTownChild = 0x2 }
}

flags! {
    /// Halloween event period marker.
    Halloween_00 { EventActive = 0x1 }
}

flags! {
    /// Halloween trick candy from the cafe owner.
    Halloween_03 { GotTrickCandyFromCafeOwner = 0x1 }
}

flags! {
    /// Mushroom Hunting event period marker.
    Hunting_Mushroom_00 { EventActive = 0x1 }
}

flags! {
    /// Cafe Valentine gift exchanges.
    Valentine_Day_01 { ExchangedHeartWallpaper = 0x1 }
}

#[allow(non_upper_case_globals)]
impl Valentine_Day_01 {
    pub const ExchangedHeartFloor: Self = Self::ExchangedHeartWallpaper;
}

flags! {
    /// Valentine event period marker.
    Valentine_Day_00 { EventActive = 0x1 }
}

flags! {
    /// Cafe White Day gift exchanges.
    White_Valentine_Day_01 { ExchangedSmallRug = 0x1 }
}

#[allow(non_upper_case_globals)]
impl White_Valentine_Day_01 {
    pub const ExchangedLargeRug: Self = Self::ExchangedSmallRug;
}

flags! {
    /// White Day event period marker.
    White_Valentine_Day_00 { EventActive = 0x1 }
}

flags! {
    /// Flying garden crafting and modification progress.
    FGarden {
        GotGardenKey = 0x1, FirstTalkWithCraftsman = 0x2, LearnedGardenMaterials = 0x4, RotorSailReturnOverweight = 0x8,
        GardenRegistered = 0x10, OrderedDeck = 0x20, OrderedTurboEngine = 0x40, OrderedWhistle = 0x80,
        OrderedFlightSail = 0x100, FlightSailOrderDone = 0x200, OrderedLargeFlightSail = 0x400,
        LargeFlightSailOrderDone = 0x800, AcceptedRemodelOrder = 0x1000, IronPlatesCollected = 0x2000,
        HeardFlightRules = 0x4000, CollectingRemodelParts = 0x8000, RemodelDone = 0x10000, GaveFlyingWings = 0x20000,
        KatyThruster = 0x40000, KatyThrusterLight = 0x80000, KatyThrusterDark = 0x100000, OverweightStorage = 0x200000,
        GotSmallHouse = 0x400000,
    }
}

flags! {
    /// Flying garden parts picked up.
    FKTBJ { GotGardenGear = 0x1, GotHelm = 0x2, GotCatalyst = 0x4, GotGardenEngine = 0x8, GotGardenBase = 0x10 }
}

flags! {
    /// Furniture craftsman progress.
    JJJRFlags { GotSmallHouse = 0x1 }
}

flags! {
    /// Technical 2-2 job change progress.
    Technique { OutfitGiven = 0x1, HeardExplanation = 0x2 }
}

flags! {
    /// Alchemist advanced job change progress.
    Job2X_10 {
        JobChangeStarted = 0x1, QuizStarted = 0x2, QuizSet1 = 0x4, QuizSet2 = 0x8, QuizSet3 = 0x10, Question1 = 0x20,
        Question2 = 0x40, Question3 = 0x80, Question4 = 0x100, Question5 = 0x200, Question6 = 0x400, Question7 = 0x800,
        Question8 = 0x1000, Question9 = 0x2000, Question10 = 0x4000, AllAnswersCorrect = 0x8000,
        FirstConversation = 0x1000000,
    }
}

flags! {
    /// Assassin advanced job change progress.
    Job2X_03 {
        JobChangeStarted = 0x1, Question1Correct = 0x2, Question1Wrong = 0x4, MissedMedicine1 = 0x8,
        Question2Correct = 0x10, Question2Wrong = 0x20, MissedMedicine2 = 0x40, Question3Correct = 0x80,
        Question3Wrong = 0x100, MissedMedicine3 = 0x200, Question4Correct = 0x400, Question4Wrong = 0x800,
        MissedMedicine4 = 0x1000, ReturnedMedicine = 0x2000, DefenseTooHigh = 0x4000, JobChangeDone = 0x8000,
    }
}

flags! {
    /// Blacksmith advanced job change progress.
    Job2X_09 { JobChangeStarted = 0x1, GotSalamanderHeart = 0x2, UsedSalamanderHeart = 0x4 }
}

flags! {
    /// Dark Mage advanced job change progress.
    Job2X_08 { JobChangeStarted = 0x1, JobChangeDone = 0x2 }
}

flags! {
    /// Elementalist advanced job change progress.
    Job2X_06 {
        JobChangeStarted = 0x1, PrayedFireSpirit = 0x2, PrayedWaterSpirit = 0x4, PrayedWindSpirit = 0x8,
        PrayedEarthSpirit = 0x10, AllAnswersCorrect = 0x20, DefenseTooHigh = 0x40, JobChangeDone = 0x80,
    }
}

flags! {
    /// Explorer advanced job change progress.
    Job2X_11 { JobChangeStarted = 0x1, GaveIceFlower = 0x2, BoughtFlower = 0x4 }
}

flags! {
    /// Fencer advanced job change progress.
    Job2X_01 { JobChangeStarted = 0x1, CollectingBlackVinegar = 0x2, GaveBlackVinegar = 0x4, JobChangeDone = 0x8 }
}

flags! {
    /// Hunter advanced job change progress.
    Job2X_04 {
        JobChangeStarted = 0x1, CollectingFireArrows = 0x2, GotHunterTrial = 0x8, TrialStarted = 0x10,
        JobChangeDone = 0x20,
    }
}

flags! {
    /// Paladin advanced job change quest progress.
    Job2X_02 { JobChangeStarted = 0x1, CollectingIceCans = 0x2, GaveIceCans = 0x4, JobChangeDone = 0x8 }
}

flags! {
    /// Priest advanced job change quest progress.
    Job2X_07 { HeardExplanation = 0x1, JobChangeStarted = 0x2, GotPriestBrand = 0x4, JobChangeDone = 0x8 }
}

flags! {
    /// Sorcerer advanced job change quest progress.
    Job2X_05 {
        JobChangeStarted = 0x1, AskedForFiveItems = 0x2, DefenseTooHigh = 0x4, RefusedJobChange = 0x8,
        JobChangeDone = 0x10,
    }
}

flags! {
    /// Trader advanced job change quest progress.
    Job2X_12 {
        HeardTraderExplanation = 0x1, JobChangeStarted = 0x2, CollectingCrestPaper = 0x4, GaveCrestPaper = 0x8,
        CollectingAntidoteFruit = 0x10, GaveAntidoteFruit = 0x20, CollectingYellowFlour = 0x40, GaveYellowFlour = 0x80,
        CollectingOil = 0x100, GaveOil = 0x200, CollectingBouquet = 0x400, GaveBouquet = 0x800, CollectingDone = 0x1000,
        AskedForMammonCrest = 0x2000, JobChangeSucceeded = 0x4000, DefenseTooHigh = 0x8000, FirstTalk = 0x100000,
    }
}

flags! {
    /// Adventurer basic job change quest progress.
    JobBasic_11 { ChoseAdventurer = 0x1, QuestDone = 0x2, JobChangeSucceeded = 0x4, IsAdventurer = 0x8 }
}

flags! {
    /// Archer basic job change quest progress.
    JobBasic_04 { ChoseArcher = 0x1, QuestDone = 0x2, JobChangeSucceeded = 0x4, IsArcher = 0x8 }
}

flags! {
    /// Elementalist basic job change quest progress.
    JobBasic_06 {
        ChoseElementalist = 0x1, HeardElementMagicLesson = 0x2, QuestDone = 0x4, JobChangeSucceeded = 0x8,
        IsElementalist = 0x10,
    }
}

flags! {
    /// Farmer basic job change quest progress.
    JobBasic_10 { ChoseFarmer = 0x1, QuestDone = 0x2, JobChangeSucceeded = 0x4, IsFarmer = 0x8 }
}

flags! {
    /// Knight basic job change quest progress.
    JobBasic_02 { ChoseKnight = 0x1, QuestDone = 0x2, JobChangeSucceeded = 0x4, IsKnight = 0x8 }
}

flags! {
    /// Magic Striker basic job change quest progress.
    JobBasic_08 {
        ChoseMagicStriker = 0x1, HeartDarkenedBySpirit = 0x2, HeardDarkMagicLesson = 0x4, QuestDone = 0x8,
        JobChangeSucceeded = 0x10, IsMagicStriker = 0x20,
    }
}

flags! {
    /// Merchant basic job change quest progress.
    JobBasic_12 {
        ChoseMerchant = 0x1, DeliveredGuildMasterLetter = 0x2, GaveOldManWallet = 0x4, GaveOldManHandkerchief = 0x8,
        GaveOldManWand = 0x10, GaveOldManGlasses = 0x20, GaveOldManPants = 0x40, GaveOldManDentures = 0x80,
        QuestDone = 0x100, JobChangeSucceeded = 0x200, IsMerchant = 0x400,
    }
}

flags! {
    /// Miner basic job change quest progress.
    JobBasic_09 { ChoseMiner = 0x1, QuestDone = 0x2, JobChangeSucceeded = 0x4, IsMiner = 0x8 }
}

flags! {
    /// Priest basic job change progress.
    JobBasic07 key "JobBasic_07" {
        ChosePriest = 0x1, HeardHealingMagicFromPhil = 0x2, PriestQuestDone = 0x4, PriestChangeSucceeded = 0x8,
        BecamePriest = 0x10,
    }
}

flags! {
    /// Swordsman basic job change progress.
    JobBasic01 key "JobBasic_01" {
        ChoseSwordsman = 0x1, SwordsmanQuestDone = 0x2, SwordsmanChangeSucceeded = 0x4, BecameSwordsman = 0x8,
    }
}

flags! {
    /// Thief basic job change progress.
    JobBasic03 key "JobBasic_03" {
        ChoseThief = 0x1, ThiefQuestDone = 0x2, ThiefChangeSucceeded = 0x4, BecameThief = 0x8,
    }
}

flags! {
    /// Wizard basic job change progress.
    JobBasic05 key "JobBasic_05" {
        ChoseWizard = 0x1, HeardNoviceMagicLore = 0x2, WizardQuestDone = 0x4, WizardChangeSucceeded = 0x8,
        BecameWizard = 0x10,
    }
}

flags! {
    /// Apprentice Blacksmith Arus's Request quest.
    Lv35Clothes01 key "LV35_Clothes_01" { ArusRequestDone = 0x1 }
}

flags! {
    /// Beginner quest part 1 (opening, shop, battle and skill tutorials).
    Beginner01 key "Beginner_01" {
        CommanderFiredMainCannon = 0x1, MetWeiweiAgain = 0x2, TransformedIntoSalamander = 0x4, MetEnemy = 0x8,
        LeftAcropolis = 0x10, TalkedToEmil = 0x20, GotEmilBadge = 0x40, GotEmilLetter = 0x80,
        ShopTutorialStarted = 0x100, SoldChocolate = 0x200, BoughtApple = 0x400, ShopTutorialDone = 0x800,
        TalkedToBerill = 0x1000, BerillExplanationStarted = 0x2000, HadBattleTutorial = 0x4000,
        BattleTutorialStarted = 0x8000, HpRecoveryTutorialDone = 0x10000, BattleTutorialDone = 0x20000,
        HadSkillTutorial = 0x40000, SkillTutorialStarted = 0x80000, GotSecondSkillStone = 0x100000,
        GotThirdSkillStone = 0x200000, SkillTutorialDone = 0x400000, GotBeginnerRibbon = 0x800000,
        TalkedToMarsha = 0x1000000, FoundItemsUnderBed = 0x2000000, EmilApple = 0x4000000, EmilHeavyItem = 0x8000000,
        EmilPuppet = 0x10000000, EmilPeach = 0x20000000, EmilKnife = 0x40000000,
    }
}

flags! {
    /// Beginner quest part 2 (town NPC introductions and tutorials).
    Beginner02 key "Beginner_02" {
        AskedMarshaAboutMaos = 0x1, TalkedToKnightOfficers = 0x2, ThankYouLetterStarted = 0x4, LetterGivenToGuide = 0x8,
        ThankYouLetterDone = 0x10, TalkedToPossessionGirl = 0x20, TalkedToSeniorAdventurer = 0x40, GotPotions = 0x80,
        TalkedToTeacher = 0x100, TalkedToFemaleNovice = 0x200, TalkedToMaleNovice = 0x400,
        OverweightTutorialStarted = 0x800, OverweightTutorialDone = 0x1000, UsedMarshaHotline = 0x2000,
        GotCookiesAndJuice = 0x100000,
    }
}

flags! {
    /// Beginner quest part 3 tutorial step progress.
    TutorialStep key "Tutorial_Step" {
        Step1Done = 0x1, Step2Done = 0x2, Step3Done = 0x4, Step4Done = 0x8, Step5Done = 0x10, Step6Done = 0x20,
        Step7Done = 0x40, Step8Done = 0x80, Step9Done = 0x100, Step10Done = 0x200, Step11Done = 0x400,
        Step12Done = 0x800,
    }
}

flags! {
    /// Collect Spellbook Fragments quest.
    Badge01 key "Badge_01" { TalkedToStreetBoy = 0x1 }
}

flags! {
    /// Cursed Clothes quest.
    Lv85Clothes key "LV85_Clothes" {
        QuestStarted = 0x1, QuestDone = 0x2, TalkedToArus = 0x4, TalkedToArusLover = 0x8, CurseLifted = 0x10,
        FinalTalk = 0x20,
    }
}

flags! {
    /// Emil Introduction Letter quest.
    EmilLetter key "Emil_Letter" { QuestStarted = 0x1, QuestDone = 0x2 }
}

flags! {
    /// Exchange Dragu quest.
    Degura { FirstTalk = 0x1, HasCrimsonDraguEgg = 0x2 }
}

flags! {
    /// Fallen Tania quest progress.
    FallenTitantia {
        QuestStarted = 0x1, GaveFlower = 0x2, QuestDone = 0x4, ToldNeedFlower = 0x8, GrandMentorSaidReturn = 0x10,
    }
}

flags! {
    /// Fortune Teller Remia's crystal quest progress.
    Crystal {
        StartedCollecting = 0x1, MetLightSpirit = 0x2, MetDarkSpirit = 0x4, MetFireSpirit = 0x8, MetWaterSpirit = 0x10,
        MetEarthSpirit = 0x20, MetWindSpirit = 0x40, FirstCrystal = 0x80, AskedForWand = 0x100, SecondCrystal = 0x200,
        ContinueCollectingCrystals = 0x400,
    }
}

flags! {
    /// Guild Council's Gift quest progress.
    Hearts_Gift { AskedDowntownAuntAboutHeartTicket = 0x1 }
}

flags! {
    /// Gurudo's Will quest progress.
    Last_Words { QuestStarted = 0x1, TalkedToDaughters = 0x2 }
}

flags! {
    /// Infinite Corridor skill point NPCs talked to.
    MUGEN_JND {
        Kiura = 0x1, Kara = 0x2, Koira = 0x4, Nira = 0x8, Gurura = 0x10, Agura = 0x20, Rira = 0x40, Mora = 0x80,
    }
}

flags! {
    /// Katy series: Akaneko quest progress.
    Neko_05 {
        AkanekoQuestStarted = 0x1, AkanekoQuestDone = 0x2, StartedTalking = 0x4, StartedGuidance = 0x8,
        ToldToFindCraftsman = 0x10, GotScrapPaper = 0x20, WentToHarleleriFlyingGarden = 0x40, SearchMarshaTrail = 0x80,
        AskedDowntownAuntAboutMarsha = 0x100, AskedMarshaAboutEngine = 0x200, LearnedMarshaEmilRelation = 0x400,
        LearnedNeedMemory = 0x800, LearnedMemorySource = 0x1000, EnteredLightTower = 0x2000,
        AskedToGreetMarsha = 0x4000, GaveRomToHarleleri = 0x8000, FlyingGardenDone = 0x10000, GotAkaneko = 0x20000,
    }
}

flags! {
    /// Katy series: Anzu quest progress.
    Neko_06 {
        GotAnzu = 0x1, AnzuQuestStarted = 0x2, TalkedToMiranda = 0x4, CheckedBottle = 0x8, TalkedToAnzu = 0x10,
        AskedTailorAunt = 0x20, AskedTaniaRep = 0x40, TalkedToTito = 0x80, SearchAis = 0x100, TalkedToEmil = 0x200,
        TalkedToMarsha = 0x400, LearnedRecoveryMethod = 0x800, GotMomokoShard = 0x1000, GotAkanekoShard = 0x2000,
        GotAokoShard = 0x4000, GotSumirekoShard = 0x8000, GotYamabukiShard = 0x10000, BodyRestored = 0x20000,
        EndedTalk = 0x40000,
    }
}

flags! {
    /// Katy series: Aoko quest progress.
    Neko_02 {
        AokoQuestDone = 0x1, AokoQuestStarted = 0x2, FirstTalkTailorAunt = 0x4, LearnedRepairMethod = 0x8,
        StartedRepair = 0x10, HeardAdvice = 0x20, LearnedOrigin = 0x40, GotAoko = 0x80, GotBandana = 0x100,
        AokoQuestFailed = 0x200,
    }
}

flags! {
    /// Katy series: Fresh Green quest progress.
    Neko_09 {
        FreshGreenQuestStarted = 0x1, GotGreenBandana = 0x2, GotDarkGrail = 0x4, GotSoulShard1 = 0x8,
        GotSoulShard2 = 0x10, GotSoulShard3 = 0x20, GotSoulShard4 = 0x40, DarkGrailFull = 0x80, DemVanished = 0x100,
        GoToBattleshipIsland = 0x200, Completed = 0x400,
    }
}

flags! {
    /// Katy series: Momoko quest progress.
    Neko_01 {
        MomokoQuestStarted = 0x1, GotUnknownWhiskers = 0x2, MomokoQuestDone = 0x4, TalkedToMaos = 0x8,
        UsedUnknownWhiskers = 0x10, TalkedToRemia = 0x20, TalkedToPriest = 0x40, TalkedToLightSpirit = 0x80,
        TalkedToPriestAgain = 0x100, GotTailorBandana = 0x200, GotMomoko = 0x400,
    }
}

flags! {
    /// Katy series: Sumireko quest progress.
    Neko_03 {
        SumirekoQuestStarted = 0x1, AcceptedDowntownAuntTask = 0x2, SumirekoQuestDone = 0x4,
        TalkedToNoviceTeacher = 0x8, TalkedToMarshaAtMerchantHouse = 0x10, TalkedToMarshaOnAirship = 0x20,
        TalkedToMomokoOnAirship = 0x40, TalkedToPotaka = 0x80, FoundRiro = 0x100, UsedTransistor = 0x200,
        LeftWithRiro = 0x400, TalkedToPotakaAgain = 0x800, GotSumireko = 0x1000, FoundRobot = 0x2000,
    }
}

flags! {
    /// Katy series: Yamabuki quest progress.
    Neko_04 {
        YamabukiQuestStarted = 0x1, AskedWhyCantProceed = 0x2, AskedAntiqueClerkAboutBarrier = 0x4,
        CrystalResonatorMade = 0x8, QuestStarted = 0x100, QuestDone = 0x200, GotMerchantDelivery = 0x400,
        HandedMerchantDelivery = 0x800, ToldOfAttack = 0x1000, TalkedToGuide = 0x2000, AskedAboutCulprit = 0x4000,
        ToldToFindRobot = 0x8000, ToldCulpritIsChild = 0x10000, ToldChildNotSeen = 0x20000, HitInvisibleWall = 0x40000,
        ToldAboutCheckpoint = 0x80000, MakingResonator = 0x100000, TalkedToChild = 0x200000,
        RetrievedUnknownPart = 0x400000, ReturnedUnknownPart = 0x800000, ReportedBack = 0x1000000,
        Overweight = 0x2000000,
    }
}

flags! {
    /// Knight Order quest: joining the knight orders and border checks.
    Knights {
        ToldCannotJoinOrder = 0x1, HeardOrderExplanation = 0x2, ConsideringJoiningOrder = 0x4, JoinedOrder = 0x8,
        GotUptownPass = 0x10, GotOrderLeatherArmor = 0x20, HeardEastArmyExplanation = 0x40, JoinedEastArmy = 0x80,
        ToldCannotJoinSouthArmy = 0x100, HeardSouthArmyExplanation = 0x200, JoinedSouthArmy = 0x400,
        HeardWestArmyExplanation = 0x800, ToldCannotJoinWestArmy = 0x1000, JoinedWestArmy = 0x2000,
        ToldCannotJoinNorthArmy = 0x4000, HeardNorthArmyExplanation = 0x8000, JoinedNorthArmy = 0x10000,
        ToldHowToJoinOrder = 0x20000, ToldWhyCommanderIgnores = 0x40000, ToldNoPass = 0x80000,
        NorthBorderCheckDone = 0x100000, SouthBorderCheckDone = 0x200000, WestBorderCheckDone = 0x400000,
        EastBorderCheckDone = 0x800000, ShowedWestPermit = 0x1000000,
    }
}

flags! {
    /// Kumataro's Request quest.
    LV35_Clothes_04 { KumataroRequestDone = 0x1 }
}

flags! {
    /// Maimai quest: black powder, ruin seals and army uniforms.
    maimai {
        LearnedBlackPowder = 0x1, HeardRuinExplanation = 0x2, GotKey = 0x4, UnlockedGreen = 0x8, UnlockedYellow = 0x10,
        UnlockedRed = 0x20, UnlockedBlue = 0x40, GotEastArmyUniform = 0x80, GotWestArmyUniform = 0x100,
        GotSouthArmyUniform = 0x200, GotNorthArmyUniform = 0x400,
    }
}

flags! {
    /// Main story: Mysterious Boy 01.
    Emojie_01 { MetMysteriousBoy = 0x1 }
}

flags! {
    /// Main story: episode 8 main quest 01.
    saga8_01 { FirstTalk = 0x1, SecondTalk = 0x2, GotVictorsProof = 0x4 }
}

flags! {
    /// Make 'Event Puppet Circuit Machine' quest.
    Puppet_01 { GotTinSawGear = 0x1, RequestedTinHeart = 0x2, GotEmptyHeart = 0x4, GotTinHeart = 0x8 }
}

flags! {
    /// Make Teddy quest.
    Puppet_02 { AskedToMakeTeddy = 0x1 }
}

flags! {
    /// Maos quest: obtaining the Omas fish puppet.
    Puppet_Fish { AgreedToHelpMaos = 0x1, GotOmas = 0x2, HelpedMaosElder = 0x4 }
}

flags! {
    /// Morgan Morgan's Request quest.
    mogenmogen {
        AcceptedRequest = 0x1, TalkedToMengmeng = 0x2, TalkedToLika = 0x4, TalkedToMobo = 0x8, TalkedToHana = 0x10,
        RequestDone = 0x20, TalkedToPetSage = 0x40, GotPet = 0x80,
    }
}

flags! {
    /// Norton reset marker: skill and stat point resets.
    Reset { ResetSkillPoints = 0x1, ResetStatPoints = 0x2 }
}

flags! {
    /// Obtain Forged Pass quest.
    Acropolisut_Pass_03 {
        AskedDoctorAboutWeakness = 0x1, GotForgedUptownPass = 0x2, AnswerManWantsCurry = 0x4,
        AskedDoctorCurryRecipe = 0x8, GaveCurry = 0x10, AnswerManApproved = 0x20,
    }
}

flags! {
    /// Obtain Puppet quest.
    Puppetry { FirstTalkWithElena = 0x1, GotPuppet = 0x2, FirstTalkWithSteward = 0x4 }
}

flags! {
    /// Quest record: Obtain Sidi's Pendant.
    Sinker {
        ReadNoticeBoard = 0x1, AwaitingCompoundDrug = 0x2, GotCompoundDrug = 0x4, RefusedHelp = 0x8,
        AwaitingUnknownAlloy = 0x10, GotUnknownAlloy = 0x20, AwaitingPresidentLetter = 0x40,
        AwaitingSynthesisReport = 0x80, AwaitingPin = 0x100, GotPin = 0x200, PendantCrafted = 0x400,
        JewelerGavePendant = 0x800,
    }
}

flags! {
    /// Quest record: Obtain Uptown Pass.
    Acropolisut_Pass_02 { AuntGaveUptownPass = 0x1 }
}

flags! {
    /// Quest record: Ruins quest series.
    INSD { WestLegionAskedRuins = 0x1, WestLegionAskedHelp = 0x2, TalkedToEastLegion = 0x4 }
}

flags! {
    /// Quest record: Sage Leader's Request.
    Magic_Book { KnowledgeBookGiven = 0x1, MagicBookGiven = 0x2 }
}

flags! {
    /// Quest record: Sapane's Request.
    LV35_Clothes_03 { SapaneRequestDone = 0x1 }
}

flags! {
    /// Quest record: Senhime's Challenge.
    LV75_Clothes { TalkedToSenhime = 0x1, GotKey = 0x2, GaveKey = 0x4, QuestDone = 0x8 }
}

flags! {
    /// Quest record: Solo's Request.
    LV35_Clothes_02 { SoloRequestDone = 0x1 }
}

flags! {
    /// Quest record: Subjugate the Underworld King.
    Crusade_Pluto { AgreedToHelp = 0x1, RefusedToHelp = 0x2 }
}

flags! {
    /// Town record: Acropolis city NPC progress.
    Acropolisut_01 {
        TalkedToUptownGuards = 0x1, TalkedToGuildPalaceGuide = 0x2, AskedPriestAboutQuestCounter = 0x4,
        TalkedToHairSalon = 0x8, TalkedToDoctor = 0x10, AskedDoctorHowToEnterUptown = 0x20, TalkedToDowntownAunt = 0x40,
        AcceptedCleaningQuest = 0x80, GreetedAuntAgain = 0x100, AuntGaveBronzeBadge = 0x200, AuntGaveSkillPoint = 0x400,
        TalkedToEastStallClerk = 0x800, FirstEastStallPurchase = 0x1000, TalkedToAnswerMan = 0x2000,
        AskedAnswerManAboutQuestCounter = 0x4000, TalkedToJeweler = 0x8000, TalkedToLegionManager = 0x10000,
        TalkedToUptownTeddy = 0x20000, TeddyWarpedToTeddyIsland = 0x40000, GotHandbook = 0x80000,
    }
}

flags! {
    /// Town record: Teddy Island NPC progress.
    Tinyis_Land_01 {
        TalkedToTeddy = 0x1, TalkedToLakeTeddy = 0x2, TalkedToLakesideWeiwei = 0x4, TalkedToGuildMerchant = 0x8,
        TalkedToCafeClerk = 0x10, VisitedEcoTown = 0x20, GreetedTeddyFriends = 0x40, GreetedPuppetAis = 0x80,
        GreetedPuppetMaos = 0x100, GreetedPuppetGreenOreSpirit = 0x200, GreetedPuppetSalamander = 0x400,
        GreetedPuppetMandragora = 0x600, GreetedPuppetHumra = 0x800, GreetedPuppetTai = 0x1000,
        GreetedPuppetPino = 0x2000, GuideTeddyMarkedIslandVisited = 0x4000,
    }
}

flags! {
    /// World record: Acronia East Coast NPC progress.
    DHAFlags { TalkedToLightSpirit = 0x1, TalkedToMissPamela = 0x2, GotPet = 0x4, TalkedToPetBreedingResearcher = 0x8 }
}

flags! {
    /// World record: Aion City NPC and quest progress.
    AYEFlags key "AYE" {
        AskedAboutRuins = 0x1, WarpedToRuins = 0x2, TalkedToFlowerGirl = 0x4, TalkedToFurnitureCrafter = 0x8,
        CollectQuestStarted = 0x10, CollectingDone = 0x20, CollectQuestDone = 0x40, SearchArusStarted = 0x80,
        FoundArus = 0x100, SearchArusDone = 0x200, SwordmanOutfit = 0x400, KnightOutfit = 0x800, ThiefOutfit = 0x1000,
        ArcherOutfit = 0x2000, MageOutfit = 0x4000, JobOutfitQuestDone = 0x8000, TalkedToIronsausMother = 0x10000,
        IronsausMotherSkillPoint = 0x20000, ReturnedPaoerVoucherFirst = 0x40000, ReturnedPaoerVoucherSecond = 0x80000,
        TalkedToPaoer = 0x100000, DarkMerchantShopOpen = 0x200000, TalkedToShopOwner = 0x400000,
        TalkedToSteelFactoryOwner = 0x800000, HeardEnhanceExplanation = 0x1000000, GotLifeCrystal = 0x2000000,
        TalkedToHibiki = 0x4000000,
    }
}

#[allow(non_upper_case_globals)]
impl AYEFlags {
    pub const ClaimAllowed: Self = Self::TalkedToPaoer;
}

flags! {
    /// Battleship Island: wind spirit talk and Jellico collection quest.
    JJDFlags { WindSpiritFirstTalk = 0x1, JellicoQuestStarted = 0x2, JellicoQuestDone = 0x4, GaveJellico = 0x8 }
}

flags! {
    /// Airship boarding: check-in, ticket and pass state.
    TravelFGarden { CheckedIn = 0x1, BoughtTicket = 0x2, CheckedInForTonka = 0x4, HasSouthernLegionPass = 0x8 }
}

flags! {
    /// Demon Realm: graveyard item use.
    Jief { UsedItem = 0x1 }
}

flags! {
    /// ECO Town: Emil dragon fights.
    ECOchen {
        FirstTalkWithEmilDragon = 0x1, AfterWaterDragon = 0x2, AfterSeriousDragon = 0x4, DefeatedDragonOnce = 0x8,
    }
}

flags! {
    /// Eastern Cape: earth spirit, Sapane search, shop and shell collection milestones.
    DFHJFlags {
        EarthSpiritFirstTalk = 0x1, SapaneSearchStarted = 0x2, FoundSapane = 0x4, SapaneSearchDone = 0x8,
        ShopOpened = 0x10, GaveVegetables = 0x20, ShellCollectStarted = 0x100, ShellCollect100k = 0x200,
        ShellCollect200k = 0x400, ShellCollect500k = 0x800, ShellCollect550k = 0x1000, ShellCollect600k = 0x2000,
        ShellCollect650k = 0x4000, ShellCollect700k = 0x8000, ShellCollect750k = 0x10000, ShellCollect800k = 0x20000,
        ShellCollect900k = 0x40000, ShellCollect1M = 0x80000,
    }
}

flags! {
    /// Ice Island: Ais chief talk and strange crystal.
    AYSD { FirstTalk = 0x1, GaveStrangeCrystal = 0x2, AnsweredCrystalState = 0x4 }
}

flags! {
    /// Igol: stone statue collection quest.
    YGLFlags { StatueQuestStarted = 0x1, GaveStatue = 0x2, StatueQuestDone = 0x4 }
}

flags! {
    /// Iris cards: Downtown intro and Dr. Genia at the card lab.
    Iris_1 { AfterFirstTalk = 0x1, MetDoctor = 0x2, DoctorStep2 = 0x4, GotCardPack = 0x8, Talked = 0x10 }
}

flags! {
    /// Iron Volcano: Salamander talk.
    THSFlags { SalamanderFirstTalk = 0x1 }
}

flags! {
    /// Killer Bee Mountain Path: western army subjugation soldier talk.
    SRFSLFlags { WestArmySoldierFirstTalk = 0x1 }
}

flags! {
    /// Lutena Lake: caravan merchant talk and deluxe seat.
    LLHPFlags { TalkedToCaravanMerchant = 0x1, GotDeluxeSeat = 0x2 }
}

flags! {
    /// Maimai Island: tavern clerk talks.
    maimaidao { ClerkFirstTalk = 0x1, NoviceTalk = 0x2 }
}

flags! {
    /// Market Pier ore collection quest progress.
    MarkPier { CollectQuestStarted = 0x1, OreGiven = 0x2, QuestDone = 0x4 }
}

flags! {
    /// Moo Moo Plains world records.
    NNCYFlags { GotWelcomeFlower = 0x1, TalkedToCrawlerLatin = 0x2 }
}

flags! {
    /// Morgan City job change and hair tonic records.
    MorgFlags {
        GotBasicJob = 0x1, GotExpertJob = 0x2, GotTechJob = 0x4, HairTonicGiven = 0x8, AcceptedBasicJob = 0x10,
        AcceptedExpertJob = 0x20, AcceptedTechJob = 0x40,
    }
}

flags! {
    /// Mystery Group Fortress quests (ores, teddy crown, riddle mask, medicine delivery).
    MZTYSFlags {
        GotCobblestone = 0x1, GotIronIngot = 0x2, GotSilverIngot = 0x4, GotGoldIngot = 0x8, TeddyCrownHinted = 0x10,
        GotTeddyCrown = 0x20, TalkedToWeaponShopClerk = 0x40, FirstQuest = 0x80, AskedMystery1 = 0x100,
        AskedMystery2 = 0x200, DeliveringMedicine = 0x400, DeliveringRiddleMask = 0x800, MedicineHandedOver = 0x1000,
        AskedRiddleMask = 0x2000, GotRiddleMask = 0x4000, RiddleMaskHandedOver = 0x8000,
    }
}

flags! {
    /// Northern Cape world records.
    BFHJFlags { TalkedToNortonBorderGuard = 0x1, TalkedToFurnitureMaker = 0x2 }
}

flags! {
    /// Northern Dungeon world records.
    BBDLFlags { TalkedToPanickedMerchant = 0x1 }
}

flags! {
    /// Northern Plateau world records.
    BFGYFlags { TalkedToHeatPackVendor = 0x1 }
}

flags! {
    /// Norton city quests and NPC first-talk records.
    NDFlags {
        NortonElixir = 0x1, TalkedToBallerinaBrother = 0x2, MetBallerinaInUptown = 0x4, DesperateMerchantTalk1 = 0x100,
        DesperateMerchantTalk2 = 0x200, DesperateMerchantDone = 0x400, GotItemFromBallerinaBrother = 0x1000,
        HeardRuins = 0x2000, AgreedToHelp = 0x4000, TalkedToGrandMentor = 0x8000, TalkedToBerdgard = 0x10000,
        JobOutfitQuest = 0x20000, FirstJobOutfit = 0x40000, TalkedToTrueVerdigard = 0x80000,
    }
}

flags! {
    /// Pastel Street farm manager record.
    PSTJDFlags { JoinedGardeningClub = 0x1 }
}

flags! {
    /// Pastel city quests (cafe, herbs, cow, lost chicks).
    PSTFlags {
        TalkedToTourismClerk = 0x1, GotJade = 0x2, TalkedToVillageSpring = 0x4, GotSkillPoint = 0x8, GotLunchBox = 0x10,
        LunchBoxHandedOver = 0x20, CafeOwnerFirstQuest = 0x40, HealthDrinkGiven = 0x80, SearchingHerb = 0x100,
        HerbGiven = 0x200, SearchingSweetGrass = 0x400, SweetGrassGiven = 0x800, CowOffered = 0x1000, GotCow = 0x2000,
        ChickSearchStarted = 0x4000, FoundChick1 = 0x8000, FoundChick2 = 0x10000, FoundChick3 = 0x20000,
        FoundChick4 = 0x40000, FoundChick5 = 0x80000, FoundChick6 = 0x100000, FoundChick7 = 0x200000,
        ChickSearchDone = 0x400000, TalkedToGreenShieldSoldier = 0x800000,
    }
}

flags! {
    /// Refugee Tent teleport point toggle.
    Emojie00 key "emojie_00" { Toggle = 0x1 }
}

flags! {
    /// Relus Crossroads world records.
    RLSFCLFlags { TalkedToMrLouis = 0x1, KnitCapDone = 0x2 }
}

flags! {
    /// Relus Snowfield first-talk records.
    RLSXYFlags { TalkedToPetBreedingResearcher = 0x1, TalkedToWaterSpirit = 0x2, TalkedToMashusha = 0x4 }
}

flags! {
    /// Southern Cape first-talk records.
    HZFlags { TalkedToIronSouthBorderGuard = 0x1, TalkedToMarta = 0x2 }
}

flags! {
    /// Southern Dungeon special medicine quest for Humura.
    NBDLFlags { AcceptedMedicineQuest = 0x1, SearchingForMedicine = 0x2, MedicineNotObtained = 0x4 }
}

flags! {
    /// Step Desert first-talk records.
    JLFlags { TalkedToFireSpirit = 0x1, TalkedToCorridorCleaner = 0x100, TalkedToMasterD = 0x200 }
}

flags! {
    /// Tonka Island first-talk records.
    Tangka { TalkedToLeo = 0x1, TalkedToGuideRobot = 0x2 }
}

flags! {
    /// Tower of Light homesick boy pocket watch and job choice.
    LightTower { PocketWatchGiven = 0x1, ChoseBasicJob = 0x2, ChoseExpertJob = 0x4, ChoseTechnicalJob = 0x8 }
}

flags! {
    /// Undead Imperial Castle lost earrings search.
    BSHCFlags {
        EarringSearchStarted = 0x1, FoundLeftEarring = 0x2, FoundRightEarring = 0x4, LeftEarringSpot1 = 0x8,
        LeftEarringSpot2 = 0x10, LeftEarringSpot3 = 0x20, RightEarringSpot1 = 0x40, RightEarringSpot2 = 0x80,
        RightEarringSpot3 = 0x100,
    }
}

flags! {
    /// Undead Island crest paper use.
    BSDFlags { UsedCrestPaper = 0x1 }
}

flags! {
    /// General world records: trash can, synthesis quests, crafter first talks.
    World_01 {
        UsedTrashCan = 0x1, HairTonicQuestStarted = 0x2, HairTonicQuestDone = 0x4, TalkedToItemRefiner = 0x8,
        TalkedToAppraiser = 0x10, TalkedToRokuki = 0x20, WingDecorQuestStarted = 0x40, WingDecorQuestDone = 0x80,
    }
}

flags! {
    /// Level 110 weapon quest progress.
    Arms_110 {
        TalkedToMotherOfTanka = 0x1, TalkedToResearcherFirstTime = 0x2, EngagedWithResearcherFirstStep = 0x4,
        TalkedToDEMDragonFirstTime = 0x8,
    }
}

flags! {
    /// Deputy dialog records.
    ace_kujierdiag { TalkedWithDeputy = 0x1, JokedWithDeputy = 0x2 }
}

flags! {
    /// Main Story (navigator category 5) records: chapter ends and the World in Motion mission branch.
    MainStory {
        PathWeWalkDone = 0x1, WorldInMotionDone = 0x2, BeyondTheTruthDone = 0x4, FinalBattleDone = 0x8,
        BranchStein = 0x10, BranchScout = 0x20, BranchEnvoy = 0x40,
    }
}
