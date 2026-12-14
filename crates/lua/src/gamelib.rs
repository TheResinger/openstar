//! `GameLib` (preloaded, `FUN_140709460`): the in-game library of the player, the target, the death state, time and
//! the game's enums. Each function cites its binding. The unit functions read the [`Units`] store attached to the
//! Lua state (`LuaRuntime::attach_units`); what the client knows of the session (character, realm, world) comes
//! from the host through [`GameInfo`].
//!
//! Only part of the library's 241 functions exist so far; the rest stay nil, so an addon that calls one reports it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::TargetUnitChanged;

use crate::apollo::set_enum;
use crate::death::{rez_type, SERVICE_TOKENS};
use crate::money::{currency_type, Money, WAR_COINS};
use crate::module::ApiModule;
use crate::unit::{units, ClientRequest, LuaUnit, Units};

/// What the host knows of the session, which `GameLib` reports.
#[derive(Debug, Default)]
pub struct GameInfo {
    /// `world + 0x88` (`GetPlayerCharacterName`).
    pub character_name: RefCell<String>,
    /// `DAT_140c635f0 + 0x1678` (`GetRealmName`); nil until known.
    pub realm_name: RefCell<Option<String>>,
    /// The current world's id (`GetCurrentWorldId`: `world + 0x48` vtable + 0x08).
    pub world_id: Cell<u32>,
    /// `world + 0x7b48 == 0x7f` (`IsCharacterLoaded`). PROVISIONAL: the host sets it once it is in the world; the
    /// client's load states before 0x7f are not modelled.
    pub loaded: Cell<bool>,
}

/// `GameLib`.
pub struct GameLib {
    pub info: Rc<GameInfo>,
    /// The start of `GetTickCount`'s count.
    started: Instant,
}

impl GameLib {
    pub fn new(info: Rc<GameInfo>) -> GameLib {
        GameLib { info, started: Instant::now() }
    }
}

/// The enums `FUN_140709460` registers: the inline tables read from its decompilation (`RezType` through
/// `CodeEnumInputMouse`, whose entries from `X1` on are set through `FUN_1400eff50`) and the rest from
/// `docs/lua_api_catalogue.md`. Not here: `CodeEnumPetStance` and `MapZone`, filled in loops (the latter from the
/// map zone table), and two nested tables the catalogue could not separate (`CharacterRecustomizationResult`,
/// `DuelState`).
const ENUMS: &[(&str, &[(&str, i64)])] = &[
    ("ChannelUpdateCraftingType", &[("Item", 1)]),
    ("ChannelUpdateLootType", &[("Item", 1), ("Currency", 2), ("ItemDestroy", 3)]),
    ("ChannelUpdateProgressType", &[("RewardPoints", 1), ("Experience", 2), ("RestExperience", 3), ("ElderPoints", 4), ("RestElderPoints", 5), ("SignatureExperience", 6), ("SignatureElderPoints", 7)]),
    ("CityDirectionType", &[("Mailbox", 1), ("Bank", 2), ("AuctionHouse", 3), ("CommodityMarket", 4), ("AbilityVendor", 5), ("Tradeskill", 6), ("General", 7), ("HousingNpc", 8), ("Transport", 9), ("Fortune", 10)]),
    ("CodeEnumAccountPrivilegeRestriction", &[("Chat", 0), ("Invite", 1), ("PvpMatch", 2), ("Trade", 3)]),
    ("CodeEnumAddonSaveLevel", &[("General", 1), ("Account", 2), ("Realm", 3), ("Character", 4)]),
    ("CodeEnumClass", &[("Warrior", 1), ("Engineer", 2), ("Esper", 3), ("Medic", 4), ("Stalker", 5), ("Spellslinger", 7)]),
    ("CodeEnumCombatResult", &[("Avoid", 0), ("Critical", 1), ("Hit", 2), ("NeedsTelegraphEvaluation", 3), ("OutsideTelegraph", 4), ("OutsideTelegraphInvalid", 5), ("InsideTelegraph", 6), ("NeedsHitResultCalc", 7)]),
    ("CodeEnumConfirmButtonType", &[("SendMail", 1), ("CommitTrade", 2), ("DeleteItem", 3), ("SalvageItem", 4), ("EquipItem", 5), ("LootItem", 6), ("EldanForge", 7), ("CraftingAbandon", 10), ("MarketplaceAuctionSellSubmit", 11), ("MarketplaceAuctionBuySubmit", 12), ("MarketplaceCommoditiesSubmit", 13), ("AccountClaimItem", 14), ("AccountTakeItem", 15), ("AccountGiftItem", 16), ("AccountGiftItemReturn", 17), ("CREDDExchangeSubmit", 18), ("AccountCreddRedeem", 19), ("CopyToClipboard", 20), ("MatchingGameRespondToPending", 21), ("GenericMapNodeChoose", 22), ("ReportPlayer", 23), ("SubmitSupportTicket", 24), ("RuneSlotReroll", 25), ("RuneSlotAdd", 26), ("RuneSlotClear", 27), ("UnlockCostumeItem", 28), ("ForgetCostumeItem", 29), ("SaveCostumeChanges", 30), ("CommitCustomizationChanges", 31), ("RapidTransport", 32), ("CastSpellService", 33), ("WakeHereService", 34), ("SaveKeyBinding", 35), ("UnlockPath", 36), ("ChangePath", 37), ("DecorColorShift", 38), ("PurchaseDecorColorShift", 39), ("ResourceConversion", 40), ("SavePrimalMatrix", 41), ("PurchaseCommunity", 42), ("RenameCommunity", 43)]),
    ("CodeEnumDamageType", &[("Physical", 1), ("Tech", 2), ("Magic", 3), ("Heal", 4), ("HealShields", 5), ("Fall", 6), ("Suffocate", 7)]),
    ("CodeEnumDuelState", &[("None", 0), ("WaitingToAccept", 1), ("Pending", 2), ("Dueling", 3)]),
    ("CodeEnumEquipItemResult", &[("Ok", 0), ("Cooldown", 1), ("Invalid", 5), ("LevelTooLow", 2), ("WrongClass", 3), ("WrongRace", 4)]),
    ("CodeEnumEquippedItems", &[("Chest", 0), ("Legs", 1), ("Head", 2), ("Shoulder", 3), ("Feet", 4), ("Hands", 5), ("WeaponTool", 6), ("WeaponAttachment", 7), ("System", 8), ("Augment", 9), ("Implant", 10), ("Gadget", 11), ("DEPRECATED3", 12), ("DEPRECATED2", 13), ("DEPRECATED1", 14), ("Shields", 15), ("WeaponPrimary", 16), ("Bag0", 17), ("Bag1", 18), ("Bag2", 19), ("Bag3", 20), ("BankBag0", 21), ("BankBag1", 22), ("BankBag2", 23), ("BankBag3", 24), ("BankBag4", 25), ("BankBag5", 26), ("BankBag6", 27), ("BankBag7", 28), ("BankBag8", 29), ("BankBag9", 30)]),
    ("CodeEnumExitEvent", &[("None", 0), ("Camp", 1), ("Quit", 2)]),
    ("CodeEnumGameCommandType", &[("GadgetAbility", 0), ("DefaultAttack", 1), ("ClassInnateAbility", 2), ("ActivateTarget", 3), ("FollowTarget", 4), ("Sprint", 5), ("ToggleWalk", 6), ("Dismount", 8), ("Vacuum", 9), ("PathAction", 10), ("ToggleScannerBot", 11), ("DashForward", 12), ("DashBackward", 13), ("DashLeft", 14), ("DashRight", 15), ("PathAction2", 16), ("Interact", 17), ("GoToBind", 18), ("GoToHouse", 19), ("EscapeHouse", 20), ("GoToWarplot", 21), ("WarplotBossTokenUI", 23), ("SummonMount", 26), ("UsePotion", 27), ("GoToIllium", 28), ("GoToThayd", 29), ("HousingLandscape", 30), ("HousingRemodel", 31), ("HousingCrate", 32), ("HousingVendor", 33), ("HousingList", 34), ("HousingEditMode", 35)]),
    ("CodeEnumGameMode", &[("West", 0), ("China", 1)]),
    ("CodeEnumGenericError", &[("Ok", 0), ("Params", 1), ("PlayerBusy", 2), ("UnknownTargetUnit", 3), ("TargetFaction", 4), ("DbFailure", 5), ("Item_BadId", 6), ("Reserved02", 7), ("Reserved03", 8), ("Reserved04", 9), ("Vendor_StackSize", 11), ("Vendor_SoldOut", 13), ("Vendor_UnknownItem", 14), ("Vendor_FailedPreReq", 15), ("Vendor_NotAVendor", 16), ("Vendor_TooFar", 17), ("Vendor_BadItemRec", 18), ("Vendor_NotEnoughToFillQuantity", 19), ("Vendor_NotEnoughCash", 20), ("Vendor_UniqueConstraint", 21), ("Vendor_ItemLocked", 22), ("Vendor_IWontBuyThat", 23), ("Vendor_NoQuantity", 24), ("Vendor_BagIsNotEmpty", 25), ("Item_OverFlowChestCreated", 26), ("Item_InventoryFull", 27), ("Item_UnknownItem", 28), ("Item_QuestViolation", 29), ("Item_Unique", 30), ("Item_NotValidforSlot", 31), ("Item_Locked", 32), ("Item_AlreadyEquipped", 33), ("Item_NotEquipped", 34), ("Item_BagMustBeEmpty", 35), ("Item_CannotFindBag", 36), ("Item_BagToSmall", 37), ("Item_CantPutBagInItself", 38), ("Item_WrongRace", 39), ("Item_WrongClass", 40), ("Item_FailedProficiency", 41), ("Item_LevelToLow", 42), ("Embark_PlayerAlreadyinSeat", 43), ("Embark_PlayerUnableToEmbark", 44), ("Embark_InvalidVehicleUnit", 45), ("Embark_NoSplineForTaxi", 46), ("Embark_VehicleIsBroken", 47), ("Embark_InvalidSeat", 48), ("Embark_SeatTaken", 49), ("Embark_SeatEmpty", 50), ("Embark_NotInRange", 51), ("Embark_CannotDoWhileOnTaxi", 52), ("Mail_CannotFindPlayer", 53), ("Mail_FailedToCreate", 54), ("Vendor_CuratorOnlyBuysRelics", 55), ("Vendor_CannotBuyRelics", 56), ("Player_CantDoWhileDead", 57), ("Vendor_NoBuyer", 58), ("Vendor_NoVendor", 59), ("Vendor_Buyer_NoActionCC", 60), ("Vendor_Vendor_NoActionCC", 61), ("Vendor_Vendor_Disposition", 62), ("Player_CannotWhileInCombat", 63), ("Mail_Busy", 64), ("Mail_MailBoxOutOfRange", 65), ("Mail_NoAttachment", 66), ("Mail_InsufficientFunds", 67), ("Mail_InvalidInventorySlot", 68), ("Mail_UniqueExists", 69), ("Mail_CannotDelete", 70), ("Mail_DoesNotExist", 71), ("Item_CannotBeSalvaged", 72), ("Conversion_BadConversionRec", 73), ("Conversion_CannotRemoveSource", 74), ("Conversion_CannotAddTarget", 75), ("Faction_NotEnoughRep", 76), ("Item_NoItems", 77), ("Craft_TierTooLow", 78), ("Craft_MissingMaterials", 79), ("Craft_IncompleteCircuit", 80), ("UnlockItemFailed", 81), ("Craft_DuplicateChip", 82), ("DisEmbark_PlayerNotInWorld", 83), ("Item_NeedsRepair", 84), ("Craft_TooManyAdditives", 85), ("Item_SlotDisabled", 86), ("Matching_NoRoleSelected", 87), ("Instance_NotFound", 88), ("Auction_NotReady", 89), ("Auction_CannotFillOrder", 90), ("Mail_CannotTransferItem", 91), ("Mail_InvalidText", 92), ("Mail_CanNotHaveCoDAndGift", 93), ("Auction_TooManyOrders", 94), ("Auction_OrderTooBig", 95), ("Auction_NotFound", 96), ("Auction_BidTooLow", 97), ("Auction_OwnItem", 98), ("Auction_BidTooHigh", 99), ("Auction_AlreadyHasBid", 100), ("Mail_InvalidDeliverySpeed", 101), ("Housing_InvalidDecorPlacement", 103), ("Instance_LimitExceeded", 110), ("Craft_UnknownSchematic", 111), ("Craft_MicrochipInvalidSocket", 112), ("UNUSED113", 113), ("Craft_FailChanceTooHigh", 114), ("Instance_EncounterInProgress", 115), ("Instance_Full", 116), ("Housing_CrateFull", 117), ("TargetBusy", 118), ("Mail_CannotReturn", 119), ("Mail_CannotMailSelf", 120), ("Faction_AtMax", 121), ("Housing_MaxDecor", 122), ("Auction_ItemAuctionDisabled", 123), ("Auction_CommodityDisabled", 124), ("Mail_CannotMailTrialAccount", 125), ("MissingEntitlement", 126), ("Instance_TransferPending", 127), ("Instance_InvalidDestination", 128), ("Instance_NotInGroup", 129), ("Instance_DifferentSavedInstance", 130), ("Instance_InstanceInUse", 131), ("Item_WrongFaction", 132), ("Instance_WrongLevel", 133), ("Mail_Squelched", 134), ("LootForge_QualityMismatch", 135), ("LootForge_InvalidItem", 136), ("LootForge_CountMismatch", 137), ("LootForge_Invalid", 138), ("RewardTrack_CannotClaim", 139), ("RewardTrack_InvalidRewardChoice", 140), ("RewardTrack_InvalidTrackChoice", 141), ("RewardTrack_TrackNotActive", 142), ("RewardTrack_TrackAlreadyActive", 143), ("Item_EquipPrereqFailed", 144), ("Instance_PenaltyMap", 145), ("Auction_TooManyBids", 146), ("AccountItem_MaxEntitlementCount", 147), ("Item_BadParams", 148), ("Item_BadStaticData", 149), ("Craft_TooFar", 150), ("Craft_InvalidTier", 151), ("Craft_BadId", 152), ("Craft_BadParams", 153), ("Craft_InvalidPowerCore", 154), ("RewardTrack_Locked", 155), ("Item_CannotBeDeleted", 156), ("MTXChest_AlreadyOpened", 157), ("Mail_CannotSendAttachments", 158), ("ExceedsMoneyTradeLimit", 159), ("Mail_LevelRequirement", 161), ("Path_AlreadyUnlocked", 162), ("Path_InsufficientFunds", 163), ("PathChange_InsufficientFunds", 164), ("PathChange_NotUnlocked", 165), ("PathChange_OnCooldown", 166), ("PathChange_Requested", 167), ("PathUnlock_Requested", 168), ("InvalidGenericUnlock", 172), ("GenericUnlock_AlreadyUnlocked", 173), ("Housing_CommunityMaxDecor", 174)]),
    ("CodeEnumGenericUnlockType", &[("None", 0), ("Dye", 1)]),
    ("CodeEnumHealthyGamingStatus", &[("Normal", 0), ("Fatigue", 1), ("Unhealthy", 2)]),
    ("CodeEnumHintType", &[("PathMission", 0), ("Quest", 1), ("PublicEvent", 3), ("PublicEventObjective", 4), ("Unit", 6), ("Challenge", 7), ("NavPoint", 8), ("ServerPoint", 9), ("None", 10)]),
    ("CodeEnumHoloMark", &[("Left", 0), ("Right", 1), ("Back", 2)]),
    ("CodeEnumInputAction", &[("Nothing", 1), ("Options", 2), ("CharacterPanel", 3), ("Inventory", 4), ("QuestLog", 5), ("Communicator", 6), ("Escape", 7), ("Shift", 8), ("Control", 9), ("Select", 10), ("MouseInteract", 11), ("Interact", 12), ("HostileInteract", 13), ("TargetSelf", 14), ("TargetParty1", 15), ("TargetParty2", 16), ("TargetParty3", 17), ("TargetParty4", 18), ("TargetNextEnemy", 19), ("TargetPreviousEnemy", 20), ("TargetNextFriend", 21), ("TargetPreviousFriend", 22), ("AssistTarget", 23), ("MoveForward", 24), ("MoveBackward", 25), ("StrafeLeft", 26), ("StrafeRight", 27), ("TurnLeft", 28), ("TurnRight", 29), ("PitchUp", 30), ("PitchDown", 31), ("MouseTurn", 32), ("SprintModifier", 33), ("VacuumLoot", 34), ("PathAction", 35), ("Jump", 36), ("Dismount", 37), ("ToggleSit", 38), ("ToggleWalk", 39), ("ToggleAutoRun", 40), ("CameraUp", 41), ("CameraDown", 42), ("CameraLeft", 43), ("CameraRight", 44), ("CameraIn", 45), ("CameraOut", 46), ("MouseLook", 47), ("CastObjectiveAbility", 48), ("LimitedActionSet1", 49), ("LimitedActionSet2", 50), ("LimitedActionSet3", 51), ("LimitedActionSet4", 52), ("LimitedActionSet5", 53), ("LimitedActionSet6", 54), ("LimitedActionSet7", 55), ("LimitedActionSet8", 56), ("CastGadgetAbility", 57), ("CastPathAbility", 58), ("ActionBar0_Unused1", 59), ("ActionBar0_Unused2", 60), ("ActionBar1_Slot1", 61), ("ActionBar1_Slot2", 62), ("ActionBar1_Slot3", 63), ("ActionBar1_Slot4", 64), ("ActionBar1_Slot5", 65), ("ActionBar1_Slot6", 66), ("ActionBar1_Slot7", 67), ("ActionBar1_Slot8", 68), ("ActionBar1_Slot9", 69), ("ActionBar1_Slot10", 70), ("ActionBar1_Slot11", 71), ("ActionBar1_Slot12", 72), ("ActionBar2_Slot1", 73), ("ActionBar2_Slot2", 74), ("ActionBar2_Slot3", 75), ("ActionBar2_Slot4", 76), ("ActionBar2_Slot5", 77), ("ActionBar2_Slot6", 78), ("ActionBar2_Slot7", 79), ("ActionBar2_Slot8", 80), ("ActionBar2_Slot9", 81), ("ActionBar2_Slot10", 82), ("ActionBar2_Slot11", 83), ("ActionBar2_Slot12", 84), ("ActionBar3_Slot1", 85), ("ActionBar3_Slot2", 86), ("ActionBar3_Slot3", 87), ("ActionBar3_Slot4", 88), ("ActionBar3_Slot5", 89), ("ActionBar3_Slot6", 90), ("ActionBar3_Slot7", 91), ("ActionBar3_Slot8", 92), ("ActionBar3_Slot9", 93), ("ActionBar3_Slot10", 94), ("ActionBar3_Slot11", 95), ("ActionBar3_Slot12", 96), ("Unused1", 97), ("Unused2", 98), ("Unused3", 99), ("Unused4", 100), ("Unused5", 101), ("Unused6", 102), ("SetStance1", 103), ("SetStance2", 104), ("SetStance3", 105), ("Unused7", 106), ("Unused20", 107), ("Unused11", 108), ("ToggleInterface", 109), ("ToggleFramerate", 110), ("Unused21", 111), ("Unused23", 112), ("Unused22", 113), ("WorldMap", 114), ("LimitedActionSetBuilder", 115), ("Unused8", 116), ("Unused9", 117), ("ExplicitMouseLook", 118), ("ToggleWeapons", 119), ("LeftMouseHold", 120), ("RightMouseHold", 121), ("CenterMouseHold", 122), ("CastInnateAbility", 123), ("MarkingMenuLeftClick", 124), ("MarkingMenuLeftHold", 125), ("MarkingMenuRightClick", 126), ("MarkingMenuRightHold", 127), ("HUDShowQuests", 128), ("ToggleCameraAngle", 129), ("ToggleScannerBot", 130), ("Codex", 131), ("PathAction2", 133), ("FloatingActionBar_Slot1", 134), ("FloatingActionBar_Slot2", 135), ("FloatingActionBar_Slot3", 136), ("FloatingActionBar_Slot4", 137), ("FloatingActionBar_Slot5", 138), ("FloatingActionBar_Slot6", 139), ("ScaleRampedMotion", 146), ("ScaleRampedRotation", 147), ("BrakeRampedMotion", 148), ("BrakeRampedRotation", 149), ("MoveDown", 150), ("GroupFinder", 151), ("CastMiscSpell", 152), ("SetTargetMark1", 154), ("SetTargetMark2", 155), ("SetTargetMark3", 156), ("SetTargetMark4", 157), ("SetTargetMark5", 158), ("SetTargetMark6", 159), ("SetTargetMark7", 160), ("SetTargetMark8", 161), ("DashForward", 162), ("DashBackward", 163), ("DashLeft", 164), ("DashRight", 165), ("Unused12", 166), ("Unused13", 167), ("ChatReply", 168), ("ChatReWhisper", 169), ("Unused14", 170), ("Unused15", 171), ("Unused16", 172), ("Unused17", 173), ("Unused18", 174), ("Unused19", 175), ("TargetNearestEnemy", 176), ("TargetNearestFriend", 177), ("Achievements", 178), ("AuctionListings", 179), ("Challenges", 180), ("Unused10", 181), ("FriendsList", 182), ("Lore", 183), ("Mail", 184), ("Path", 185), ("Social", 187), ("Tradeskills", 188), ("DirectionalDash", 189), ("PrimaryPetActionBar_Slot1", 190), ("PrimaryPetActionBar_Slot2", 191), ("PrimaryPetActionBar_Slot3", 192), ("PrimaryPetActionBar_Slot4", 193), ("PrimaryPetActionBar_Slot5", 194), ("PrimaryPetActionBar_Slot6", 195), ("GhostModeMap", 196), ("Mount", 197), ("UsePotion", 198), ("Guild", 199), ("StunBreakoutUp", 200), ("StunBreakoutDown", 201), ("StunBreakoutLeft", 202), ("StunBreakoutRight", 203), ("ExplicitMouseLookHold", 205), ("Store", 206), ("AccountInventory", 207), ("CreddExchange", 208), ("Collectibles", 209), ("Contracts", 210), ("HoloWardrobe", 211), ("LevelUpUnlocks", 212), ("Who", 214), ("NonCombatAbilities", 215), ("Macros", 216), ("Reputation", 217), ("FloatingActionBar_Slot7", 218), ("WelcomeWindow", 219), ("Leaderboards", 221), ("PrimalMatrix", 222)]),
    ("CodeEnumInputDevice", &[("None", 0), ("Keyboard", 1), ("Mouse", 2)]),
    ("CodeEnumInputEventType", &[("Raw", 0), ("Click", 1), ("Hold", 2), ("DoubleClick", 3), ("DoubleHold", 4), ("Rapid", 5)]),
    ("CodeEnumInputKeyLookupGroup", &[("Main", 0), ("First", 0), ("StunBreakoutGameplay", 1), ("Last", 1), ("Count", 2)]),
    ("CodeEnumInputModifier", &[("Shift", 1), ("Control", 2), ("Alt", 4)]),
    ("CodeEnumInputModifierScancode", &[("LeftCtrl", 29), ("LeftShift", 42), ("RightShift", 54), ("LeftAlt", 56), ("RightCtrl", 285), ("RightAlt", 312)]),
    ("CodeEnumInputMouse", &[("Left", 0), ("Right", 1), ("Middle", 2), ("X1", 3), ("X2", 4), ("WheelUp", 5), ("WheelDown", 6)]),
    ("CodeEnumInputSets", &[("Default1", 0), ("Default2", 1), ("Default3", 2), ("Account", 3), ("Character", 4), ("Count", 6)]),
    ("CodeEnumItemSlots", &[("Chest", 1), ("Legs", 2), ("Head", 3), ("Shoulder", 4), ("Feet", 5), ("Hands", 6), ("Tool", 7), ("Weapon", 20), ("Shields", 43), ("Gadget", 46), ("Attachment", 57), ("System", 58), ("Augment", 59), ("Implant", 60)]),
    ("CodeEnumMapOverlayType", &[("Unit", 0), ("Object", 1), ("PathObjective", 2), ("QuestObjective", 3), ("TrackedUnit", 4)]),
    ("CodeEnumMissType", &[("Dodge", 0)]),
    ("CodeEnumMoveSpeed", &[("Walk", 0), ("Run", 1), ("Sprint", 2)]),
    ("CodeEnumRace", &[("Human", 1), ("Granok", 3), ("Aurin", 4), ("Draken", 5), ("Mechari", 12), ("Chua", 13), ("Mordesh", 16)]),
    ("CodeEnumRecallCommand", &[("BindPoint", 18), ("House", 19), ("Warplot", 21), ("Illium", 28), ("Thayd", 29)]),
    ("CodeEnumRewardRotationContentType", &[("None", 0), ("Dungeon", 1), ("PeriodicQuest", 2), ("Expedition", 3), ("WorldBoss", 4), ("PvP", 5), ("DungeonNormal", 6)]),
    ("CodeEnumRewardRotationItemType", &[("None", 0), ("Currency", 1), ("Item", 2), ("AccountCurrency", 3)]),
    ("CodeEnumRewardRotationRewardType", &[("None", 0), ("Item", 1), ("Essence", 2), ("Modifier", 3)]),
    ("CodeEnumSetNavPointFailed", &[("Unknown", 0), ("InMicro", 1)]),
    ("CodeEnumStoryPanel", &[("Default", 1), ("Low", 2), ("Center", 3), ("FullScreen", 4), ("Whiteout", 5), ("Urgent", 6), ("FullScreenBlackNoFlash", 7), ("Informational", 8)]),
    ("CodeEnumStoryPanelStyle", &[("Default", 0), ("Paper", 1), ("Electronic", 2), ("Eldan", 3), ("Arcane", 4), ("Natural", 5), ("Exile", 6), ("Dominion", 7)]),
    ("CodeEnumTutorial", &[("Crafting_UI_Tutorial", 23), ("Special_Ability_Chips", 26), ("Tradeskill_Codex_Tutorial", 28), ("Crafting_Components_Tutorial", 29), ("Crafting_Station_Tutorial", 30), ("Basic_Salvaging_Tutorial", 56), ("QuestCommunicatorGiven", 62), ("QuestAccepted", 63), ("QuestAchieved", 64), ("QuestBotched", 65), ("QuestCommunicatorReceived", 66), ("ChallengeUnlocked", 68), ("ChallengeCompleted", 70), ("ChallengeRewardPanel", 71), ("AchievementCompleted", 72), ("Telegraphs", 73), ("NewBindpoint", 74), ("Path_MissionComplete", 75), ("Path_EpisodeComplete", 76), ("Soldier_MissionUnlock", 78), ("Soldier_TowerDefense", 82), ("Soldier_Assassinate", 83), ("Soldier_SWAT", 84), ("Soldier_Demolition", 85), ("Soldier_Rescue", 86), ("Explorer_MissionUnlock", 87), ("Explorer_Vista", 88), ("Explorer_ClaimTerritory", 89), ("Explorer_Door", 90), ("Explorer_ScavengerHunt", 91), ("Explorer_PowerMap", 92), ("Scientist_MissionUnlock", 93), ("Scientist_FieldStudy", 94), ("Settler_MissionUnlock", 95), ("Settler_Infrastructure", 97), ("Settler_DepotActivate", 98), ("Codex", 99), ("CharacterPanel", 100), ("AbilityWindow", 102), ("Hazards", 106), ("PublicEventStart", 108), ("GalacticArchive_NewEntry", 111), ("Soldier_StopTheThieves", 114), ("Soldier_WhackAMole", 115), ("Farmer_Powershrooms", 116), ("General_Quest_SpellShortcut", 126), ("CoordinateCrafting", 129), ("CombatBuff", 132), ("General_Social", 138), ("LootDropped", 144), ("QuestCommunicatorMissed", 146), ("MailMenu", 156), ("CSI_PressAndHold", 164), ("CSI_RapidTapping", 165), ("CSI_PrecisionTapping", 166), ("CSI_Memory", 167), ("CSI_KeyPad", 168), ("CSI_Metronome", 169), ("QuestCommunicatorDeclined", 177), ("General_Lore", 184), ("GroupFinderMenu", 191), ("Renown", 194), ("AMPs", 195), ("Reputation", 196), ("Housing_Landscape", 249), ("Housing_House", 250), ("Housing_Crate", 251), ("Housing_Vendor", 252), ("Housing_Room", 253), ("Death", 289), ("AMPTab", 290), ("General_CREDD", 306), ("General_AccountServices", 307), ("RentalMountReceived", 335), ("Contracts", 338), ("InventoryBag", 343), ("TradeskillsInventory", 350), ("Discoveries", 351), ("QuestGivingItem", 352), ("QuestIntroduction", 353), ("QuestCanAccept", 354), ("AMPSave", 355), ("LASSave", 356), ("LASBuilder", 357), ("CharacterWindow", 359), ("MultipleQuests", 374), ("CraftingPowerCore", 376), ("CraftingSlotColor", 377), ("CraftingSlotCharge", 378), ("CraftingApSp", 379), ("CraftingFailChance", 380), ("AbandonCraft", 381), ("Path_AbilityUnlock", 385), ("Daze", 387), ("CraftingImprint", 394), ("FortuneCoin", 395), ("PvPFlagTutorial", 398), ("PrimalMatrixCurrency", 410), ("PrimalMatrixExchange", 411), ("PrimalMatrixHeroism", 412), ("PrimalMatrixStartingNode", 413), ("PrimalMatrixPending", 414), ("PrimalMatrixWelcome", 415)]),
    ("CodeEnumTutorialAnchor", &[("Codex", 1), ("Abilities", 2), ("Character", 3), ("Mail", 4), ("GalacticArchive", 5), ("Social", 6), ("GroupFinder", 7), ("Challenge", 8), ("Datachron", 9), ("Inventory", 10), ("AbilityBarSlotOne", 11), ("MiniMap", 12), ("QuestTracker", 13), ("HUDAlert", 14), ("PressAndHold", 15), ("RapidTapping", 16), ("PrecisionTapping", 17), ("None", 18), ("Memory", 19), ("Keypad", 20), ("Metronome", 21), ("ShieldBar", 22), ("InnateAbility", 23), ("DashMeter", 24), ("SprintMeter", 25), ("HealthBar", 26), ("BuffFrame", 27), ("ClassResource", 28), ("QuestCommunicatorReceived", 29), ("DatachronBody", 30), ("Recall", 31), ("InterruptArmor", 32), ("Contracts", 33), ("InterfaceMenuListCharacter", 34), ("EquippedBags", 35), ("TradeskillInventory", 36), ("SalvageIcon", 37), ("NPCInteraction", 38), ("QuestIntroduction", 39), ("QuestAccept", 40), ("InterfaceMenuListInventory", 41), ("InventoryItem", 42), ("LASBuilderButton", 43), ("LASSaveActionSetButton", 44), ("LASAmpTabButton", 45), ("LASAbilityTypeTab", 46), ("LASAbilityTier", 47), ("AbandonCraft", 48), ("CraftingSlotColor", 49), ("CraftingSlotCharge", 50), ("CraftingPowerCore", 51), ("CraftingFailChance", 52), ("CraftingApSp", 53), ("FloatingActionBar", 54), ("FloatingActionBarBase", 55), ("FloatingActionBarHorz", 56), ("FloatingActionBarVert", 57), ("PathAbility", 58), ("FloatingActionBarSecondButton", 59), ("FloatingActionBarFifthButton", 60), ("PathTracker", 61), ("PublicEventTracker", 62), ("PublicEventTrackerButton", 63), ("FortuneButton", 64), ("StorefrontButton", 66), ("AbilityBarSlotThree", 67), ("PrimalMatrixCurrency", 68), ("PrimalMatrixExchangeButton", 69), ("PrimalMatrixHeroism", 70), ("PrimalMatrixStartingNode", 71), ("PrimalMatrixPending", 72)]),
    ("CodeEnumTutorialAnchorOrientation", &[("North", 1), ("Northeast", 2), ("East", 3), ("Southeast", 4), ("South", 5), ("Southwest", 6), ("West", 7), ("Northwest", 8)]),
    ("CodeEnumTutorialCategory", &[("General", 0), ("Beginner", 1), ("Combat", 2), ("PVP", 3), ("Housing", 4), ("Challenges", 5), ("PublicEvents", 6), ("Adventures", 7), ("Path_Soldier", 8), ("Path_Settler", 9), ("Path_Scientist", 10), ("Path_Explorer", 11), ("UNUSED12", 12), ("UNUSED13", 13), ("UNUSED14", 14), ("UNUSED15", 15), ("UNUSED16", 16), ("UNUSED17", 17), ("UNUSED18", 18), ("UNUSED19", 19), ("UNUSED20", 20), ("UNUSED21", 21), ("UNUSED22", 22), ("UNUSED23", 23), ("UNUSED24", 24), ("UNUSED25", 25), ("UNUSED26", 26), ("UNUSED27", 27), ("Tradeskills", 28), ("Zones", 29), ("Classes", 30)]),
    ("CodeEnumUserText", &[("CharacterName", 0), ("ScientistScanbotName", 1), ("GuildName", 2), ("GuildRankName", 4), ("GuildBankTabName", 5), ("HousingResidenceName", 6), ("Chat", 7), ("MailSubject", 8), ("MailBody", 9), ("ChatCustomChannelName", 10), ("ReadyCheck", 11), ("FriendshipNote", 12), ("ChatCustomChannelPassword", 13), ("GuildMessageOfTheDay", 14), ("GuildMemberNote", 15), ("GuildRecruitDescription", 16), ("GuildInfoMessage", 17), ("FriendshipAccountName", 18), ("FriendshipAccountPrivateNote", 19), ("FriendshipAccountPublicNote", 20), ("FriendshipAccountEmail", 21), ("FriendshipInviteNote", 22), ("PlayerTicketText", 24), ("PlayerTicketSubject", 26)]),
    ("CodeEnumUserTextFilterClass", &[("Strict", 0), ("Standard", 1), ("Low", 2)]),
    ("CodeEnumVital", &[("Invalid", 0), ("Health", 1), ("Breath", 2), ("ShieldCapacity", 3), ("KineticCell", 4), ("Resource0", 5), ("Resource1", 6), ("Resource2", 7), ("Resource3", 8), ("Resource4", 9), ("Resource5", 10), ("Resource6", 11), ("StalkerA", 12), ("StalkerB", 13), ("StalkerC", 14), ("Focus", 15), ("Resource7", 16), ("MedicCore", 18), ("SpellSurge", 19), ("InterruptArmor", 20), ("Absorption", 21), ("PublicResource0", 22), ("PublicResource1", 23), ("PublicResource2", 24), ("Volatility", 26), ("Resource8", 27), ("Resource9", 28), ("Resource10", 29), ("HealingAbsorption", 30)]),
    ("CodeEnumWhoResult", &[("OK", 0), ("Partial", 1), ("UnderCooldown", 2)]),
    ("CodeEnumZoneCompletionType", &[("EpisodeQuest", 0), ("TaskQuest", 1), ("Challenge", 2), ("Datacube", 4), ("Tale", 5), ("Journal", 6)]),
    ("CodeEnumZonePvpRules", &[("None", 0), ("ExileStronghold", 1), ("DominionStronghold", 2), ("Sanctuary", 3), ("Pvp", 4), ("ExilePVPStronghold", 5), ("DominionPVPStronghold", 6)]),
    ("DisabledGameplaySystem", &[("Mail", 0), ("Store", 1), ("Omnibits", 2), ("GachaProbabilty", 3), ("PremiumLockboxKeys", 4), ("FreeLevel50Promotion", 5)]),
    ("GuildHolomark", &[("Left", 0), ("Right", 1), ("Back", 2)]),
    ("LevelUpUnlock", &[("WorldMapDungeon_Stormtalon", 1), ("WorldMapDungeon_KelVoreth", 2), ("WorldMapDungeon_Skullcano", 3), ("WorldMapDungeon_SwordMaiden", 4), ("WorldMapNewZone_Algoroc", 11), ("WorldMapNewZone_Celestion", 12), ("WorldMapNewZone_Deradune", 13), ("WorldMapNewZone_Ellevar", 14), ("WorldMapNewZone_Galeras", 15), ("WorldMapNewZone_Auroria", 16), ("WorldMapNewZone_Whitevale", 17), ("WorldMapNewZone_Farside", 18), ("WorldMapNewZone_Wilderrun", 19), ("WorldMapNewZone_Malgrave", 20), ("WorldMapNewZone_Grimvault", 21), ("WorldMapNewZone_NorthernWilds", 22), ("WorldMapNewZone_EverstarGrove", 23), ("WorldMapNewZone_CrimsonIsle", 24), ("WorldMapNewZone_LevianBay", 25), ("Builder_AMPSystem", 26), ("Builder_TierPointSystem", 27), ("Builder_LASSlot2", 28), ("Builder_LASSlot3", 29), ("Builder_LASSlot4", 30), ("Builder_LASSlot5", 31), ("Builder_LASSlot6", 32), ("Builder_LASSlot7", 33), ("Builder_LASSlot8", 34), ("Builder_AMPPoint", 36), ("Character_GearSlot_Shield", 101), ("Character_GearSlot_Gloves", 102), ("Character_GearSlot_WeaponAttachment", 103), ("Character_GearSlot_SupportSystem", 104), ("Character_GearSlot_Shoulders", 105), ("Character_GearSlot_Gadgets", 106), ("Character_GearSlot_Implants", 107), ("Character_GearSlot_Helm", 108), ("Character_GearSlot_RaidKey", 109), ("GroupFinder_General", 110), ("GroupFinder_Arenas", 111), ("GroupFinder_Warplots", 112), ("WorldMapAdventure_Hycrest", 116), ("WorldMapAdventure_Astrovoid", 117), ("WorldMapAdventure_NorthernWilds", 118), ("WorldMapAdventure_Malgrave", 119), ("GroupFinder_Dungeons", 120), ("GroupFinder_Adventures", 121), ("Inventory_Salvage", 127), ("Tradeskills", 128), ("Runecrafting", 131), ("Customization_Mount", 135), ("Customization_Scanbot", 136), ("WorldMapAdventure_Whitevale", 138), ("Character_CostumeSystem", 142), ("Character_CostumeSlot2", 143), ("Character_CostumeSlot3", 144), ("Character_CostumeSlot4", 145), ("Character_CostumeSlot5", 146), ("Character_CostumeSlot6", 147), ("WorldMapCapital_Thayd", 161), ("WorldMapCapital_Illium", 162), ("Builder_AbilityTier2", 165), ("Builder_AbilityTier3", 166), ("Builder_AbilityTier4", 167), ("Builder_AbilityTier5", 168), ("WorldMapAdventure_Galeras", 169), ("Builder_NewTierPoint", 170), ("Builder_AbilityTier6", 171), ("Builder_AbilityTier7", 172), ("Builder_AbilityTier8", 173), ("WorldMapDungeon_UltimateProtogames", 178), ("WorldMapDungeon_ProtogamesAcademyExile", 179), ("WorldMapDungeon_ProtogamesAcademyDominion", 180), ("GroupFinder_Expeditions", 182), ("Expedition_FragmentZero", 183), ("Expedition_OutpostM13", 184), ("Expedition_Infestation", 185), ("Expedition_RageLogic", 186), ("Expedition_SpaceMadness", 187), ("Expedition_DeepSpaceExploration", 188), ("Expedition_Gauntlet", 189), ("Contracts", 190), ("Builder_AMPPoint_PerLevel", 191), ("ActionSetBuilder", 192), ("HoloWardrobe", 193), ("Inventory", 194), ("LevelUpUnlocks", 195)]),
    ("LevelUpUnlockSystem", &[("Level", 0), ("Path", 1)]),
    ("LevelUpUnlockType", &[("Dungeon_New", 1), ("Adventure_New", 2), ("Content_Zone", 3), ("Content_Feature", 20), ("Class_Feature", 21), ("Class_Ability", 22), ("Class_LAS_Slot", 23), ("Class_Improvement", 24), ("PvP_Feature", 25), ("PvP_Battleground", 26), ("Social_Feature", 27), ("General_Feature", 28), ("Gear_Slot", 29), ("Raid_20", 30), ("Raid_40", 31), ("General_Expanded_Feature", 32), ("Content_Capital", 33), ("Class_Tier", 34), ("Path_Item", 36), ("Path_Spell", 37), ("Path_Title", 38), ("Path_Quest", 39), ("Path_ScanBot", 40), ("Class_Attribute", 41), ("Shiphand_New", 42)]),
    ("RezType", &[("WakeHere", 1), ("Holocrypt", 2), ("ExitInstance", 32), ("SpellCasterLocation", 4), ("WakeHereServiceToken", 64)]),
    ("SharedChallengePreference", &[("AutoAccept", 0), ("Prompt", 1), ("AutoReject", 2)]),
    ("SupportStuckAction", &[("RecallBind", 1), ("RecallHouse", 2), ("RecallDeath", 3)]),
    ("TelegraphColorSet", &[("Default", 0), ("Deuteranopia", 1), ("Protanopia", 2), ("Tritanopia", 3), ("Custom1", 4), ("Custom2", 5)]),
    ("WorldRemovalReason", &[("GroupMembership", 0), ("KickedFromCommunity", 1), ("CommunityDisband", 2), ("LeftCommunity", 3)]),
];

/// A unit handle, or nil.
fn unit_value(lua: &Lua, id: Option<u32>) -> mlua::Result<Value> {
    match id {
        Some(id) => mlua::IntoLua::into_lua(LuaUnit(id), lua),
        None => Ok(Value::Nil),
    }
}

/// The id of a `Unit` argument the client knows (`FUN_1406622c0` then `FUN_1403d90d0`).
fn unit_arg(units: &Units, v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    let id = ud.borrow::<LuaUnit>().ok()?.0;
    units.get(id).map(|_| id)
}

/// The local player's unit (`world + 0x78`), when the client has it.
fn player(units: &Units) -> Option<u32> {
    units.player().filter(|&id| units.get(id).is_some())
}

/// `tDeathState` (`FUN_14050e830`).
fn death_state(lua: &Lua, units: &Units) -> mlua::Result<Table> {
    let d = units.death_state();
    let t = lua.create_table()?;
    t.set("bIsDead", d.is_dead)?;
    t.set("bHasCasterRezRequest", d.has_caster_rez_request)?;
    // Remaining ms as float seconds (`(float)ms * 0.001`).
    let secs = |ms: u32| f64::from(ms as f32 * 0.001);
    t.set("fDeathPenalty", secs(d.death_penalty_ms))?;
    t.set("fWakeHereCooldown", secs(d.wake_here_cooldown_ms))?;
    t.set("fForceRezTimer", secs(d.force_rez_ms))?;
    // Credits; Service Tokens are account currency 9.
    t.set("monRezCost", Money::credits(d.rez_cost.into()))?;
    t.set("monRezServiceTokenCost", Money::account(SERVICE_TOKENS, d.service_token_cost.into()))?;
    t.set("bWakeHere", d.offers(rez_type::WAKE_HERE))?;
    t.set("bHolocrypt", d.offers(rez_type::HOLOCRYPT))?;
    t.set("bExitInstance", d.offers(rez_type::EXIT_INSTANCE))?;
    t.set("bAcceptCasterRez", d.offers(rez_type::SPELL_CASTER_LOCATION))?;
    t.set("bWakeHereServiceToken", d.offers(rez_type::WAKE_HERE_SERVICE_TOKEN))?;
    Ok(t)
}

impl ApiModule for GameLib {
    fn name(&self) -> &'static str {
        "GameLib"
    }

    /// `GameLib` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;

        // 0x1406f6560: nil without a player unit.
        t.set("GetPlayerUnit", lua.create_function(|lua, ()| unit_value(lua, units(lua).and_then(|u| player(&u))))?)?;
        // 0x1406f6700: `world + 0x6490`, the corpse or ghost while dead.
        t.set(
            "GetControlledUnit",
            lua.create_function(|lua, ()| unit_value(lua, units(lua).and_then(|u| u.controlled_unit())))?,
        )?;
        // 0x1406f6780.
        t.set(
            "IsControlledUnit",
            lua.create_function(|lua, v: Value| {
                let Some(units) = units(lua) else { return Ok(false) };
                Ok(unit_arg(&units, &v).is_some_and(|id| Some(id) == units.controlled_unit()))
            })?,
        )?;
        // 0x1406f6730: the controlled unit's target (`+ 0x108`), with a player; nothing otherwise.
        t.set(
            "GetTargetUnit",
            lua.create_function(|lua, ()| {
                let Some(units) = units(lua) else { return Ok(MultiValue::new()) };
                let target = player(&units)
                    .and_then(|_| units.controlled_unit())
                    .and_then(|c| units.get(c).map(|u| u.target))
                    .filter(|&t| t != 0 && units.get(t).is_some());
                Ok(match target {
                    Some(id) => MultiValue::from_vec(vec![unit_value(lua, Some(id))?]),
                    None => MultiValue::new(),
                })
            })?,
        )?;
        // 0x1406f7410: `FUN_14055b0e0` with the unit's id (0 for none or an unknown unit), then true; nothing
        // without a player.
        t.set(
            "SetTargetUnit",
            lua.create_function(|lua, v: Value| {
                let Some(units) = units(lua) else { return Ok(None) };
                if player(&units).is_none() {
                    return Ok(None);
                }
                let id = unit_arg(&units, &v).unwrap_or(0);
                units.set_player_target(id);
                units.push_request(ClientRequest::Target(TargetUnitChanged { target_unit_id: id }));
                Ok(Some(true))
            })?,
        )?;
        // 0x1406f7370: nil for an unknown id.
        t.set(
            "GetUnitById",
            lua.create_function(|lua, id: f64| {
                let id = units(lua).and_then(|u| {
                    let id = id as i64 as u32;
                    u.get(id).map(|_| id)
                });
                unit_value(lua, id)
            })?,
        )?;
        // 0x1406f6610: the effective level (`+ 0x3c`) unless it is 0, the base level (`+ 0x38`) when an argument
        // other than nil or false is given; nil without a player.
        t.set(
            "GetPlayerLevel",
            lua.create_function(|lua, base: Value| {
                let Some(units) = units(lua) else { return Ok(None) };
                let Some(u) = player(&units).and_then(|id| units.get(id)) else { return Ok(None) };
                let base = !matches!(base, Value::Nil | Value::Boolean(false));
                Ok(Some(if base || u.scaled_level == 0 { u.level } else { u.scaled_level }))
            })?,
        )?;
        // 0x1406f7b60: a new money of type `eType` (1 by default) and alt type `eAltType` (0) holding what the
        // character has of it: types 1..14 from the wallet, war coins from the player's group entry (not
        // modelled: 0), anything else 0.
        t.set(
            "GetPlayerCurrency",
            lua.create_function(|lua, (t, alt): (Option<f64>, Option<f64>)| {
                let money_type = t.map_or(currency_type::CREDITS, |t| t as i64 as i32);
                let alt_type = alt.map_or(0, |a| a as i64 as i32);
                let held = match units(lua) {
                    Some(_) if money_type == currency_type::GROUP_CURRENCY && alt_type == WAR_COINS => 0,
                    Some(u) => u.wallet().currency(money_type),
                    None => 0,
                };
                Ok(Money { amount: held as i64, money_type, alt_type, ..Money::default() })
            })?,
        )?;
        // 0x1406f72b0 -> FUN_14050e830.
        t.set(
            "GetPlayerDeathState",
            lua.create_function(|lua, ()| match units(lua) {
                Some(units) => death_state(lua, &units).map(Value::Table),
                None => Ok(Value::Nil),
            })?,
        )?;

        let info = Rc::clone(&self.info);
        // 0x1406f6800.
        t.set("IsCharacterLoaded", lua.create_function(move |_, ()| Ok(info.loaded.get()))?)?;
        let info = Rc::clone(&self.info);
        // 0x1406f6590: `world + 0x88`, "" when unset.
        t.set("GetPlayerCharacterName", lua.create_function(move |_, ()| Ok(info.character_name.borrow().clone()))?)?;
        let info = Rc::clone(&self.info);
        // 0x1406f6830.
        t.set("GetRealmName", lua.create_function(move |_, ()| Ok(info.realm_name.borrow().clone()))?)?;
        let info = Rc::clone(&self.info);
        // 0x1406fb070.
        t.set("GetCurrentWorldId", lua.create_function(move |_, ()| Ok(info.world_id.get()))?)?;

        // 0x1406f74f0: the client clock (`DAT_140c636a8`) in seconds.
        t.set(
            "GetGameTime",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0.0, |u| f64::from(u.clock()) * 0.001)))?,
        )?;
        // 0x1406f79b0: Win32 `GetTickCount` (ms since boot) as an int. PROVISIONAL: counted from when the library
        // was built instead; addons only compare two readings.
        let started = self.started;
        t.set("GetTickCount", lua.create_function(move |_, ()| Ok(started.elapsed().as_millis() as i32))?)?;
        // 0x140027fc0: `DAT_140c635f0 + 0x1708`; Openstar is the West build (`CodeEnumGameMode.West`).
        t.set("GetGameMode", lua.create_function(|_, ()| Ok(0))?)?;

        for (name, values) in ENUMS {
            set_enum(lua, &t, name, values)?;
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn enums() {
        let find = |n: &str| super::ENUMS.iter().find(|(k, _)| *k == n).unwrap().1;
        assert_eq!(
            find("RezType"),
            [("WakeHere", 1), ("Holocrypt", 2), ("ExitInstance", 32), ("SpellCasterLocation", 4), ("WakeHereServiceToken", 64)]
        );
        assert!(find("CodeEnumAddonSaveLevel").contains(&("Character", 4)));
        assert!(find("CodeEnumInputMouse").contains(&("WheelDown", 6)));
        assert!(find("CodeEnumClass").contains(&("Spellslinger", 7)));
        let mut names: Vec<_> = super::ENUMS.iter().map(|(n, _)| *n).collect();
        names.dedup();
        assert_eq!(names.len(), super::ENUMS.len());
    }
}
