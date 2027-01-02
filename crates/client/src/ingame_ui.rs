//! The in-game UI's Lua state, shared by the window client ([`crate::lua_host`]) and the headless client
//! ([`crate::headless`]): which addon folders it loads and the libraries it registers before them.
//!
//! The addon set is every folder directly under `UI` or `UI/Addons` with a `toc.xml`: the folders the client's in-game
//! setup (FUN_140538fd0) lists with FUN_1401396e0, marked Carbine, then the user's own `Addons` folder
//! ([`crate::user_data`]). `openstar_lua::LuaRuntime::add_addons` decides which of them load from `Addons.xml`, the
//! player's names and the API version (FUN_140139ae0). **PROVISIONAL**: the order (`UI/Util` first, then by path).

use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use openstar_lua::{
    AccountItemLib, ChallengesLib, ChallengesTypeLib, ChatSystemLib, CombatFloaterLib, ContentFinderLib, CostumesLib,
    CostumeLib, AchievementsLib, CharacterTitleLib, ContractsLib, CraftingLib, CreddExchangeLib, CsisLib, CustomerSurveyLib, CustomerSurveyTypeLib, DialogSysLib, EpisodeLib,
    AddonEntry, CommunicatorLib, FriendshipLib, GalacticArchiveArticleLib, GalacticArchiveEntryLib, GameInfo, GameLib, GroupLib, GuildLib,
    GuildTypeLib, HazardsLib, HousingLib, ItemLib, LeaderboardLib, LiveEventsLib, LuaRuntime, MailSystemLib, MarketplaceLib,
    MatchMakingEntryLib, MatchMakingLib, MatchingGameLib, MoneyLib, P2PTradingLib, PathEpisodeLib, PathMissionLib,
    PlayerPathLib, PublicEventLib, PublicEventsLib, QuestCategoryLib, QuestLib, QuestLogLib, RewardTrackLib, RewardTrackTypeLib,
    SpellLib, StorefrontLib, TooltipLib, UnitLib, Units, ClientRequest, LoadContext,
};
use openstar_net::{NetEvent, NetHandle, Status};
use openstar_vfs::FileSystem;

use crate::lua_host::read_ui_file;
use crate::world::ZoneProbe;

/// The in-game window tree's strata, in the order `FUN_1404218a0` adds them, topmost first.
pub(crate) const INGAME_STRATA: &[&str] = &[
    "TooltipStratum",
    "DefaultStratum",
    "FixedHudStratumHigh",
    "FixedHudStratum",
    "FixedHudStratumLow",
    "InWorldHudStratum",
];

/// Addon folders loaded before the others (the shared helpers).
const BASE_ADDONS: &[&str] = &["UI/Util"];

/// Every in-game addon folder: `UI/*` and `UI/Addons/*` with a `toc.xml` (Carbine), then the user's addons
/// ([`crate::user_data::USER_ADDONS`]), `UI/Util` first, then the stock ones by path. Which of them load is
/// `add_addons`' decision. **PROVISIONAL** order (module docs).
pub(crate) fn ingame_addon_folders(fs: &FileSystem) -> Vec<AddonEntry> {
    let mut stock = stock_addon_folders(fs);
    stock.sort_by_key(|f| (!BASE_ADDONS.iter().any(|b| b.eq_ignore_ascii_case(f)), f.to_lowercase()));
    let user = crate::user_data::user_addon_folders();
    stock
        .into_iter()
        .map(|folder| AddonEntry { folder, carbine: true })
        .chain(user.into_iter().map(|folder| AddonEntry { folder, carbine: false }))
        .collect()
}

/// The game's own addon folders with a `toc.xml`, in archive order: `UI/*` and `UI/Addons/*`, one level each. The
/// PreGame, external-tool and options addons are still among them (see [`ingame_addon_folders`]).
pub(crate) fn stock_addon_folders(fs: &FileSystem) -> Vec<String> {
    let Some(archive) = fs.archive("ClientData") else { return Vec::new() };
    let mut block = archive.root_block();
    let (dirs, _) = archive.read_dir(block);
    match dirs.into_iter().find(|d| d.name.eq_ignore_ascii_case("UI")) {
        Some(d) => block = d.block,
        None => return Vec::new(),
    }
    // FUN_140538fd0 lists `UI\Addons\*` and `UI\*` (FUN_1401396e0), one level each, so a nested folder such as
    // `UI/PreGame/AccountServices` is never an in-game addon.
    let mut found = Vec::new();
    let (dirs, _) = archive.read_dir(block);
    for d in dirs {
        let path = format!("UI/{}", d.name);
        let (subdirs, files) = archive.read_dir(d.block);
        if files.iter().any(|f| f.name.eq_ignore_ascii_case("toc.xml")) {
            found.push(path.clone());
        }
        if d.name.eq_ignore_ascii_case("Addons") {
            for sub in subdirs {
                let (_, files) = archive.read_dir(sub.block);
                if files.iter().any(|f| f.name.eq_ignore_ascii_case("toc.xml")) {
                    found.push(format!("{path}/{}", sub.name));
                }
            }
        }
    }
    found
}

/// What the host drains of the libraries [`register_ingame_libs`] registers.
pub(crate) struct IngameLibs {
    /// The sounds to play.
    pub sound: openstar_lua::SoundLib,
    /// The floaters to show.
    pub floaters: Rc<openstar_lua::combat_floater::Floaters>,
}

/// Registers the in-game libraries on `runtime` (whose UI is attached already) with `units` and `GameLib` attached,
/// so the addons' `OnLoad` already sees the player. Returns the libraries whose requests the host drains.
pub(crate) fn register_ingame_libs(
    runtime: &mut LuaRuntime,
    fs: &Arc<FileSystem>,
    units: Rc<Units>,
    info: Rc<GameInfo>,
    items: Rc<openstar_lua::ItemData>,
) -> IngameLibs {
    runtime.attach_units(units);
    // Before any library: their constants are set as they are registered, and `Sound`'s are all of these rows'.
    runtime.attach_lib_rows(Rc::new(crate::units::lib_rows(Some(fs))));
    if let Err(e) = runtime.register(UnitLib) {
        log::warn!("Unit unavailable: {e}");
    }
    if let Err(e) = runtime.register(SpellLib) {
        log::warn!("Spell unavailable: {e}");
    }
    let floater_lib = CombatFloaterLib::new();
    let floaters = floater_lib.floaters();
    if let Err(e) = runtime.register(floater_lib) {
        log::warn!("CombatFloater unavailable: {e}");
    }
    if let Err(e) = runtime.register(DialogSysLib) {
        log::warn!("DialogSys unavailable: {e}");
    }
    if let Err(e) = runtime.register(QuestLib) {
        log::warn!("Quest unavailable: {e}");
    }
    if let Err(e) = runtime.register(PlayerPathLib) {
        log::warn!("PlayerPathLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(AccountItemLib { info: Some(Rc::clone(&info)) }) {
        log::warn!("AccountItemLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(GroupLib) {
        log::warn!("GroupLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MatchingGameLib) {
        log::warn!("MatchingGameLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MatchMakingLib) {
        log::warn!("MatchMakingLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(PublicEventLib) {
        log::warn!("PublicEvent unavailable: {e}");
    }
    if let Err(e) = runtime.register(PublicEventsLib) {
        log::warn!("PublicEventsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(StorefrontLib) {
        log::warn!("StorefrontLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CsisLib) {
        log::warn!("CSIsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MarketplaceLib) {
        log::warn!("MarketplaceLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CreddExchangeLib) {
        log::warn!("CREDDExchangeLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(ContractsLib) {
        log::warn!("ContractsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CraftingLib) {
        log::warn!("CraftingLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::DatacubeLib) {
        log::warn!("DatacubeLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::MacrosLib) {
        log::warn!("MacrosLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(GalacticArchiveArticleLib) {
        log::warn!("GalacticArchiveArticle unavailable: {e}");
    }
    if let Err(e) = runtime.register(GalacticArchiveEntryLib) {
        log::warn!("GalacticArchiveEntry unavailable: {e}");
    }
    if let Err(e) = runtime.register(CharacterTitleLib) {
        log::warn!("CharacterTitle unavailable: {e}");
    }
    if let Err(e) = runtime.register(AchievementsLib) {
        log::warn!("AchievementsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(HazardsLib) {
        log::warn!("HazardsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(LeaderboardLib) {
        log::warn!("LeaderboardLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CustomerSurveyLib) {
        log::warn!("CustomerSurveyLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CustomerSurveyTypeLib) {
        log::warn!("CustomerSurveyTypeLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(FriendshipLib) {
        log::warn!("FriendshipLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CommunicatorLib) {
        log::warn!("CommunicatorLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::controller::ControllerLib) {
        log::warn!("OpenstarControllerLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(ChatSystemLib) {
        log::warn!("ChatSystemLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CostumesLib) {
        log::warn!("CostumesLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CostumeLib) {
        log::warn!("Costume unavailable: {e}");
    }
    if let Err(e) = runtime.register(GuildLib) {
        log::warn!("GuildLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(GuildTypeLib) {
        log::warn!("GuildTypeLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::iccomm::ICCommLib) {
        log::warn!("ICCommLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::iccomm::ICCommTypeLib) {
        log::warn!("ICComm unavailable: {e}");
    }
    if let Err(e) = runtime.register(RewardTrackLib) {
        log::warn!("RewardTrackLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(RewardTrackTypeLib) {
        log::warn!("RewardTrack unavailable: {e}");
    }
    if let Err(e) = runtime.register(ChallengesLib) {
        log::warn!("ChallengesLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(ChallengesTypeLib) {
        log::warn!("Challenges unavailable: {e}");
    }
    if let Err(e) = runtime.register(MailSystemLib) {
        log::warn!("MailSystemLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(LiveEventsLib) {
        log::warn!("LiveEventsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(ContentFinderLib) {
        log::warn!("ContentFinderLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MatchMakingEntryLib) {
        log::warn!("MatchMakingEntryLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(TooltipLib) {
        log::warn!("Tooltip unavailable: {e}");
    }
    if let Err(e) = runtime.register(HousingLib) {
        log::warn!("HousingLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::CollectiblesLib) {
        log::warn!("CollectiblesLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::PetCustomizationLib) {
        log::warn!("PetCustomizationLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::ActionSetLib) {
        log::warn!("ActionSetLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::AbilityBookLib) {
        log::warn!("AbilityBook unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::AlienFxLib) {
        log::warn!("AlienFxLib unavailable: {e}");
    }
    let sound = openstar_lua::SoundLib::default();
    if let Err(e) = runtime.register(sound.clone()) {
        log::warn!("Sound unavailable: {e}");
    }
    if let Err(e) = runtime.register(PathMissionLib) {
        log::warn!("PathMission unavailable: {e}");
    }
    if let Err(e) = runtime.register(QuestLogLib) {
        log::warn!("QuestLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(EpisodeLib) {
        log::warn!("Episode unavailable: {e}");
    }
    if let Err(e) = runtime.register(QuestCategoryLib) {
        log::warn!("QuestCategory unavailable: {e}");
    }
    if let Err(e) = runtime.register(PathEpisodeLib) {
        log::warn!("PathEpisode unavailable: {e}");
    }
    if let Err(e) = runtime.register(P2PTradingLib) {
        log::warn!("P2PTrading unavailable: {e}");
    }
    if let Err(e) = runtime.register(GameLib::new(info)) {
        log::warn!("GameLib unavailable: {e}");
    }
    runtime.attach_currencies(Rc::new(crate::units::currencies(Some(fs))));
    if let Err(e) = runtime.register(MoneyLib) {
        log::warn!("Money unavailable: {e}");
    }
    // The Holo-Wardrobe sorts its unlocked items by their `Item2` slot (`openstar_lua::costume`).
    if let Some(units) = runtime.units() {
        units.set_costume_items(&items);
        units.set_loot_items(&items);
    }
    runtime.attach_items(items);
    if let Err(e) = runtime.register(ItemLib) {
        log::warn!("Item unavailable: {e}");
    }
    // Every other library the client registers in-game, from the catalogue: its constants, and its natives as
    // errors naming them until they are built.
    if let Err(e) = openstar_lua::ingame::install_ingame_globals(runtime.lua()) {
        log::warn!("in-game globals unavailable: {e}");
    }
    match runtime.register_catalog() {
        Ok(added) => log::info!("{} more Lua libraries from the catalogue", added.len()),
        Err(e) => log::warn!("catalogue libraries unavailable: {e}"),
    }
    IngameLibs { sound, floaters }
}

/// Adds every in-game addon folder to `runtime` and runs the scripts of those that load (not `OnLoad` yet: the caller
/// runs `load_addons`), with the user's `Addons.xml` and the session's names (`info`). Returns how many it recorded.
pub(crate) fn add_ingame_addons(runtime: &LuaRuntime, fs: &FileSystem, info: &GameInfo) -> usize {
    let entries = ingame_addon_folders(fs);
    let settings = crate::user_data::load_addons_xml();
    let threshold = match runtime.console_variable(openstar_lua::addon::IGNORE_API_VERSION_CVAR) {
        Some(openstar_lua::CVar::Number(n)) => n as i64,
        _ => 0,
    };
    let ctx = LoadContext {
        account: info.account_name.borrow().clone(),
        realm: info.realm_name.borrow().clone().unwrap_or_default(),
        character: info.character_name.borrow().clone(),
        api_version: openstar_lua::addon::INGAME_API_VERSION,
        ignore_version_threshold: threshold,
    };
    let source = |path: &str| read_ui_file(fs, path);
    runtime.add_addons(&source, &entries, &settings, &ctx).len()
}

/// Sends a request the in-game libraries queued (`Units::drain_requests`) to the server.
pub(crate) fn send_request(net: &NetHandle, request: ClientRequest) {
    match request {
        ClientRequest::LogoutRequest(m) => net.send(&m),
        ClientRequest::LogoutConfirm(m) => net.send(&m),
        ClientRequest::MapPing(m) => net.send(&m),
        ClientRequest::ResetAttributePoints(m) => net.send(&m),
        ClientRequest::PtrCharacterCopy(m) => net.send(&m),
        ClientRequest::PetSetStance(m) => net.send(&m),
        ClientRequest::FriendshipRemoveByName(m) => net.send(&m),
        ClientRequest::FriendshipSetNoteByName(m) => net.send(&m),
        ClientRequest::RandomRoll(m) => net.send(&m),
        ClientRequest::SubmitSuggestion(m) => net.send(&m),
        ClientRequest::Emote(m) => net.send(&m),
        ClientRequest::Who(m) => net.send(&m),
        ClientRequest::PlayedTime(m) => net.send(&m),
        ClientRequest::RealmName(m) => net.send(&m),
        ClientRequest::Resurrect(m) => net.send(&m),
        ClientRequest::ItemMove(m) => net.send(&m),
        ClientRequest::ItemSplit(m) => net.send(&m),
        ClientRequest::ItemUse(m) => net.send(&m),
        ClientRequest::ItemToSupplySatchel(m) => net.send(&m),
        ClientRequest::BankQuickMove(m) => net.send(&m),
        ClientRequest::CancelBuff(m) => net.send(&m),
        ClientRequest::ItemDelete(m) => net.send(&m),
        ClientRequest::ItemSalvage(m) => net.send(&m),
        ClientRequest::AbilityButton(m) => net.send(&m),
        ClientRequest::CastAbilitySlot(m) => net.send(&m),
        ClientRequest::CastAbilitySlotAtPosition(m) => net.send(&m),
        ClientRequest::Dash(m) => net.send(&m),
        ClientRequest::KnockdownBreak(m) => net.send(&m),
        ClientRequest::Target(m) => net.send(&m),
        ClientRequest::LeavePendingRemoval(m) => net.send(&m),
        ClientRequest::SetCharacterTitle(m) => net.send(&m),
        ClientRequest::FriendshipGetLocations(m) => net.send(&m),
        ClientRequest::RequestRewardUpdate(m) => net.send(&m),
        ClientRequest::PlayerPreference(m) => net.send(&m),
        ClientRequest::StorefrontCatalog(m) => net.send(&m),
        ClientRequest::StorefrontHistory(m) => net.send(&m),
        ClientRequest::StorefrontPurchase(m) => net.send(&m),
        ClientRequest::StorefrontGift(m) => net.send(&*m),
        ClientRequest::TakeAccountItem(m) => net.send(&m),
        ClientRequest::ClaimPendingItemGroup(m) => net.send(&m),
        ClientRequest::GiftPendingToAccount(m) => net.send(&m),
        ClientRequest::GiftPendingToCharacter(m) => net.send(&m),
        ClientRequest::RedeemCredd(m) => net.send(&m),
        ClientRequest::IgnoreDuels(m) => net.send(&m),
        ClientRequest::DuelInitiate(m) => net.send(&m),
        ClientRequest::LootRollChoice(m) => net.send(&m),
        ClientRequest::LootMasterAssign(m) => net.send(&m),
        ClientRequest::TogglePvpFlags(m) => net.send(&m),
        ClientRequest::SetInnateIndex(m) => net.send(&m),
        ClientRequest::DuelAccept(m) => net.send(&m),
        ClientRequest::DuelDecline(m) => net.send(&m),
        ClientRequest::DuelForfeit(m) => net.send(&m),
        ClientRequest::SummonVanityPet(m) => net.send(&m),
        ClientRequest::CancelCast(m) => net.send(&m),
        ClientRequest::CancelTrade(m) => net.send(&m),
        ClientRequest::DeclineTrade(m) => net.send(&m),
        ClientRequest::InitiateTrade(m) => net.send(&m),
        ClientRequest::AcceptTrade(m) => net.send(&m),
        ClientRequest::AddTradeItem(m) => net.send(&m),
        ClientRequest::RemoveTradeItem(m) => net.send(&m),
        ClientRequest::SetTradeMoney(m) => net.send(&m),
        ClientRequest::CommitTrade(m) => net.send(&m),
        ClientRequest::CustomerSurveySendResult(m) => net.send(&m),
        ClientRequest::SubmitSupportTicket(m) => net.send(&*m),
        ClientRequest::CancelItemAuction(m) => net.send(&m),
        ClientRequest::PlaceItemAuctionBid(m) => net.send(&m),
        ClientRequest::PostItemAuction(m) => net.send(&m),
        ClientRequest::PostCommodityOrder(m) => net.send(&m),
        ClientRequest::PostCreddBuyOrder(m) => net.send(&m),
        ClientRequest::PostCreddSellOrder(m) => net.send(&m),
        ClientRequest::CastServiceTokenSpell(m) => net.send(&m),
        ClientRequest::RequestCommodityInfo(m) => net.send(&m),
        ClientRequest::RequestItemAuctions(m) => net.send(&m),
        ClientRequest::MailMarkRead(m) => net.send(&m),
        ClientRequest::MailTakeAll(m) => net.send(&m),
        ClientRequest::MailDelete(m) => net.send(&m),
        ClientRequest::MailTakeAttachment(m) => net.send(&m),
        ClientRequest::MailTakeMoney(m) => net.send(&m),
        ClientRequest::MailPayCod(m) => net.send(&m),
        ClientRequest::MailReturn(m) => net.send(&m),
        ClientRequest::MailSend(m) => net.send(&*m),
        ClientRequest::ChatSend(m) => net.send(&m),
        ClientRequest::ChatWhisperSend(m) => net.send(&m),
        ClientRequest::ChatChannelJoin(m) => net.send(&m),
        ClientRequest::ServerConsoleCommand(m) => net.send(&m),
        ClientRequest::RequestOwnedItemAuctions(m) => net.send(&m),
        ClientRequest::PvpLeaderboard(m) => net.send(&m),
        ClientRequest::ClaimDailyLoginRewards(m) => net.send(&m),
        ClientRequest::ClaimPremiumLockboxKey(m) => net.send(&m),
        ClientRequest::ArchiveSetViewed(m) => net.send(&m),
        ClientRequest::RequestOwnedCommodityOrders(m) => net.send(&m),
        ClientRequest::RequestCreddExchangeInfo(m) => net.send(&m),
        ClientRequest::KeySetRequest(m) => net.send(&m),
        ClientRequest::SetKeySet(m) => net.send(&m),
        ClientRequest::SaveKeySet(m) => net.send(&m),
        ClientRequest::ConfirmPartialUnlock(m) => net.send(&m),
        ClientRequest::QuestTrack(m) => net.send(&m),
        ClientRequest::QuestAbandon(m) => net.send(&m),
        ClientRequest::SetCostumeIndex(m) => net.send(&m),
        ClientRequest::PetSetFlairInSlot(m) => net.send(&m),
        ClientRequest::CostumeSave(m) => net.send(&m),
        ClientRequest::CommitCustomization(m) => net.send(&m),
        ClientRequest::CostumeUnlock(m) => net.send(&m),
        ClientRequest::CostumeForget(m) => net.send(&m),
        ClientRequest::TradeskillLearn(m) => net.send(&m),
        ClientRequest::CraftingCraftItem(m) => net.send(&m),
        ClientRequest::CraftingCraftItemCatalyst(m) => net.send(&m),
        ClientRequest::CraftingAdditive(m) => net.send(&m),
        ClientRequest::CraftingComplete(m) => net.send(&m),
        ClientRequest::CraftingCompleteCircuit(m) => net.send(&m),
        ClientRequest::CraftingAbandon(m) => net.send(&m),
        ClientRequest::TradeskillPickTalent(m) => net.send(&m),
        ClientRequest::TradeskillResetTalents(m) => net.send(&m),
        ClientRequest::ShowGuildHolomark(m) => net.send(&m),
        ClientRequest::RequestReturnHome(m) => net.send(&m),
        ClientRequest::RequestHousingPlacedResidences(m) => net.send(&m),
        ClientRequest::SetResidencePrivacy(m) => net.send(&m),
        ClientRequest::RequestCommunityRemoveResidence(m) => net.send(&m),
        ClientRequest::CrateAllDecor(m) => net.send(&m),
        ClientRequest::DonateDecorToCommunity(m) => net.send(&m),
        ClientRequest::ModifyResidenceDecor(m) => net.send(&m),
        ClientRequest::UpdateHousingDecor(m) => net.send(&m),
        ClientRequest::UpdateInteriorWallpaper(m) => net.send(&*m),
        ClientRequest::SetResidenceOptions(m) => net.send(&m),
        ClientRequest::UpdateHousingPlug(m) => net.send(&m),
        ClientRequest::RequestPlugCatalog(m) => net.send(&m),
        ClientRequest::RenameResidence(m) => net.send(&m),
        ClientRequest::RequestCommunityPlacement(m) => net.send(&m),
        ClientRequest::SetResidenceEditMode(m) => net.send(&m),
        ClientRequest::AnswerNeighborInvite(m) => net.send(&m),
        ClientRequest::EvictHousingNeighbor(m) => net.send(&m),
        ClientRequest::PlayerLevelUpBroadcast(m) => net.send(&m),
        ClientRequest::RequestCreddHistory(m) => net.send(&m),
        ClientRequest::CancelCreddOrder(m) => net.send(&m),
        ClientRequest::GroupInvite(m) => net.send(&m),
        ClientRequest::GroupSetLootRules(m) => net.send(&m),
        ClientRequest::GroupKick(m) => net.send(&m),
        ClientRequest::GroupSetTargetMarker(m) => net.send(&m),
        ClientRequest::GroupPromote(m) => net.send(&m),
        ClientRequest::GroupLeave(m) => net.send(&m),
        ClientRequest::GroupSetMemberFlags(m) => net.send(&m),
        ClientRequest::GroupAcceptMentoring(m) => net.send(&m),
        ClientRequest::GroupCancelMentoring(m) => net.send(&m),
        ClientRequest::GroupInviteResponse(m) => net.send(&m),
        ClientRequest::GroupJoinRequest(m) => net.send(&m),
        ClientRequest::GroupRequestResponse(m) => net.send(&m),
        ClientRequest::GroupSetFlags(m) => net.send(&m),
        ClientRequest::GroupReadyCheckStart(m) => net.send(&m),
        ClientRequest::GroupSetInstanceDifficulty(m) => net.send(&m),
        ClientRequest::GroupGotoInstance(m) => net.send(&m),
        ClientRequest::GroupSetMemberOrder(m) => net.send(&m),
        ClientRequest::GroupSwapMemberOrder(m) => net.send(&m),
        ClientRequest::GroupMentorAreaDialogClosed(m) => net.send(&m),
        ClientRequest::FriendshipAddByName(m) => net.send(&m),
        ClientRequest::FriendshipRemove(m) => net.send(&m),
        ClientRequest::FriendshipInviteRespond(m) => net.send(&m),
        ClientRequest::FriendshipSetPublicNote(m) => net.send(&m),
        ClientRequest::FriendshipAccountInviteRespond(m) => net.send(&m),
        ClientRequest::FriendshipAccountRemove(m) => net.send(&m),
        ClientRequest::FriendshipInvitesMarkSeen(m) => net.send(&m),
        ClientRequest::FriendshipSetAccountPresenceState(m) => net.send(&m),
        ClientRequest::FriendshipSetAutoResponseMessages(m) => net.send(&m),
        ClientRequest::FriendshipSetNote(m) => net.send(&m),
        ClientRequest::FriendshipAddByIdentity(m) => net.send(&m),
        ClientRequest::FriendshipSetLock(m) => net.send(&m),
        ClientRequest::FriendshipSetIgnoreStrangerInvites(m) => net.send(&m),
        ClientRequest::FriendshipAccountAddByEmail(m) => net.send(&m),
        ClientRequest::FriendshipAccountAddByUpgrade(m) => net.send(&m),
        ClientRequest::FriendshipAccountInviteMarkSeen(m) => net.send(&m),
        ClientRequest::FriendshipSetPublicDisplayName(m) => net.send(&m),
        ClientRequest::FriendshipAccountSetPrivateData(m) => net.send(&m),
        ClientRequest::CancelCommodityOrder(m) => net.send(&m),
        ClientRequest::SelectInstanceSettings(m) => net.send(&m),
        ClientRequest::ResetSingleInstance(m) => net.send(&m),
        ClientRequest::CloseInstanceSettings(m) => net.send(&m),
        ClientRequest::SetInteraction(m) => net.send(&m),
        ClientRequest::ActivateTarget(m) => net.send(&m),
        ClientRequest::ActivateUnitNoSpell(m) => net.send(&m),
        ClientRequest::ActivateUnit(m) => net.send(&m),
        ClientRequest::DefaultAttack(m) => net.send(&m),
        ClientRequest::ResurrectTarget(m) => net.send(&m),
        ClientRequest::ArchiveUnlock(m) => net.send(&m),
        ClientRequest::CorpseLootInteract(m) => net.send(&m),
        ClientRequest::Loot(m) => net.send(&m),
        ClientRequest::BoardVehicle(m) => net.send(&m),
        ClientRequest::Disembark(m) => net.send(&m),
        ClientRequest::SetWeaponSheathed(m) => net.send(&m),
        ClientRequest::VendorBuy(m) => net.send(&m),
        ClientRequest::VendorBuyback(m) => net.send(&m),
        ClientRequest::VendorSell(m) => net.send(&m),
        ClientRequest::VendorSellJunk(m) => net.send(&m),
        ClientRequest::VendorRepair(m) => net.send(&m),
        ClientRequest::LootVacuum(m) => net.send(&m),
        ClientRequest::StunBreakoutInput(m) => net.send(&m),
        ClientRequest::InspectUnit(m) => net.send(&m),
        ClientRequest::ItemFromSupplySatchel(m) => net.send(&m),
        ClientRequest::TaxiTravel(m) => net.send(&m),
        ClientRequest::ConvertResource(m) => net.send(&m),
        ClientRequest::PrimalMatrixSave(m) => net.send(&m),
        ClientRequest::RapidTransport(m) => net.send(&m),
        ClientRequest::PathChange(m) => net.send(&m),
        ClientRequest::PathUnlock(m) => net.send(&m),
        ClientRequest::RuneSlotAdd(m) => net.send(&m),
        ClientRequest::RuneSlotClear(m) => net.send(&m),
        ClientRequest::RuneSlotReroll(m) => net.send(&m),
        ClientRequest::EldanForge(m) => net.send(&m),
        ClientRequest::ReportPlayer(m) => net.send(&*m),
        ClientRequest::GenericMapNodeSelect(m) => net.send(&m),
        ClientRequest::RenameCommunity(m) => net.send(&m),
        ClientRequest::ReturnPendingGift(m) => net.send(&m),
        ClientRequest::GuildInviteRespond(m) => net.send(&m),
        ClientRequest::VisitHousingResidence(m) => net.send(&m),
        ClientRequest::DepositDecorItem(m) => net.send(&m),
        ClientRequest::InviteHousingNeighbor(m) => net.send(&m),
        ClientRequest::SetNeighborPermission(m) => net.send(&m),
        ClientRequest::RequestRandomResidenceList(m) => net.send(&m),
        ClientRequest::RequestRandomCommunityList(m) => net.send(&m),
        ClientRequest::SetCommunityPrivacy(m) => net.send(&m),
        ClientRequest::GuildOperation(m) => net.send(&m),
        ClientRequest::GuildCreate(m) => net.send(&m),
        ClientRequest::GuildModifyStandard(m) => net.send(&m),
        ClientRequest::GuildSetStandard(m) => net.send(&m),
        ClientRequest::GuildActivatePerk(m) => net.send(&m),
        ClientRequest::GuildRenameBankTab(m) => net.send(&m),
        ClientRequest::GuildBankTransferMoney(m) => net.send(&m),
        ClientRequest::GuildBankOpenTab(m) => net.send(&m),
        ClientRequest::GuildBankMoveItem(m) => net.send(&m),
        ClientRequest::GuildBankTransferItem(m) => net.send(&m),
        ClientRequest::WarPartyListBossTokens(m) => net.send(&m),
        ClientRequest::WarPartyUseBossToken(m) => net.send(&m),
        ClientRequest::GuildRecruitmentSubscribe(m) => net.send(&m),
        ClientRequest::CharacterInfo(m) => net.send(&m),
        ClientRequest::ICCommJoin(m) => net.send(&m),
        ClientRequest::ICCommLeave(m) => net.send(&m),
        ClientRequest::ICCommSend(m) => net.send(&m),
        ClientRequest::ChatChannelRequestMembers(m) => net.send(&m),
        ClientRequest::ChatChannelLeave(m) => net.send(&m),
        ClientRequest::ChatChannelKick(m) => net.send(&m),
        ClientRequest::ChatChannelPassOwner(m) => net.send(&m),
        ClientRequest::ChatChannelSetModerator(m) => net.send(&m),
        ClientRequest::ChatChannelSetMute(m) => net.send(&m),
        ClientRequest::ChatChannelSetPassword(m) => net.send(&m),
        ClientRequest::ChallengeAction(m) => net.send(&m),
        ClientRequest::RuneInstall(m) => net.send(&m),
        ClientRequest::RespecAmps(m) => net.send(&m),
        ClientRequest::SetSpec(m) => net.send(&m),
        ClientRequest::CommitAmpSpec(m) => net.send(&m),
        ClientRequest::ActivateToggledSpell(m) => net.send(&m),
        ClientRequest::RequestActionSetChanges(m) => net.send(&m),
        ClientRequest::ScanBotDismiss(m) => net.send(&m),
        ClientRequest::ScanBotSummon(m) => net.send(&m),
        ClientRequest::ScanBotAction(m) => net.send(&m),
        ClientRequest::PathNodeActivate(m) => net.send(&m),
        ClientRequest::PowerMapStart(m) => net.send(&m),
        ClientRequest::CastTableSpell(m) => net.send(&m),
        ClientRequest::CastSpell(m) => net.send(&m),
        ClientRequest::CastIndexedAction(m) => net.send(&m),
        ClientRequest::ActionBarUnitPetCommand(m) => net.send(&m),
        ClientRequest::ActionBarPetCommand(m) => net.send(&m),
        ClientRequest::ExperimentationSolved(m) => net.send(&m),
        ClientRequest::SettlerBuildTier(m) => net.send(&m),
        ClientRequest::SoldierBuild(m) => net.send(&m),
        ClientRequest::PublicEventRequestScoreboard(m) => net.send(&m),
        ClientRequest::ScanBotName(m) => net.send(&m),
        ClientRequest::SupportStuck(m) => net.send(&m),
        ClientRequest::LeaveGame(m) => net.send(&m),
        ClientRequest::MatchVoteSurrenderInitiate(m) => net.send(&m),
        ClientRequest::LeaveAllQueues(m) => net.send(&m),
        ClientRequest::LeaveQueue(m) => net.send(&m),
        ClientRequest::LeaveQueueAsGroup(m) => net.send(&m),
        ClientRequest::MatchReadyResponse(m) => net.send(&m),
        ClientRequest::RaidInfoRequest(m) => net.send(&m),
        ClientRequest::ResetInstancesSlashRequest(m) => net.send(&m),
        ClientRequest::QueueForMatch(m) => net.send(&m),
        ClientRequest::QueuePartyForMatch(m) => net.send(&m),
        ClientRequest::QueueRandomMatch(m) => net.send(&m),
        ClientRequest::QueueRandomPartyMatch(m) => net.send(&m),
        ClientRequest::TransferIntoMatch(m) => net.send(&m),
        ClientRequest::LookForMatchReplacements(m) => net.send(&m),
        ClientRequest::StopLookingForMatchReplacements(m) => net.send(&m),
        ClientRequest::MatchVoteKickInitiate(m) => net.send(&m),
        ClientRequest::MatchCastVoteKick(m) => net.send(&m),
        ClientRequest::MatchCastVoteSurrender(m) => net.send(&m),
        ClientRequest::MatchingRoleCheckResponse(m) => net.send(&m),
        ClientRequest::QuestMentioned(m) => net.send(&m),
        ClientRequest::QuestIgnore(m) => net.send(&m),
        ClientRequest::QuestShare(m) => net.send(&m),
        ClientRequest::QuestShareResponse(m) => net.send(&m),
        ClientRequest::DialogOpened(m) => net.send(&m),
        ClientRequest::QuestAccept(m) => net.send(&m),
        ClientRequest::QuestRetry(m) => net.send(&m),
        ClientRequest::ClaimRewardTrackPoint(m) => net.send(&m),
        ClientRequest::SpellInteraction(m) => net.send(&m),
        ClientRequest::QuestComplete(m) => net.send(&m),
        ClientRequest::PublicEventCastVote(m) => net.send(&m),
        ClientRequest::ReportBug(m) => net.send(&m),
    }
}

/// The window client's game state the in-game libraries read: the units the server registers, what `GameLib`
/// reports of the session, and the zone under the player. Kept from login until the session ends.
pub(crate) struct GameState {
    pub units: Rc<Units>,
    pub info: Rc<GameInfo>,
    /// The Item class's data, which the in-game UI attaches when it starts.
    pub items: Rc<openstar_lua::ItemData>,
    zones: Option<ZoneProbe>,
    started: Instant,
    /// The frame rate's measuring window: when it began (on the clock) and the frames since.
    fps_window: (u32, u32),
    /// Until the character list: the messages that arrive are the account's, kept as the headless client keeps them
    /// (`Units::apply_pregame`).
    pregame: bool,
    /// Where the last 0x00AD puts the player.
    spawn: [f32; 3],
}

/// What a session reads of the game's tables, a few seconds of reading: the unit store ([`crate::units::load`]) and
/// the `Item` class's data ([`crate::units::items`]). Plain data, so it is built on a loading thread.
pub(crate) struct GameTables {
    pub units: Units,
    pub items: openstar_lua::ItemData,
}

impl GameTables {
    fn load(fs: Option<&FileSystem>) -> GameTables {
        GameTables { units: crate::units::load(fs), items: crate::units::items(fs) }
    }
}

/// [`GameTables`] loading on a background thread, so the window keeps drawing: it starts when the data is mounted and
/// is ready by the time a login takes it. One set is loaded at a time; [`GameTablesLoad::prepare`] starts the next
/// once a session's is let go.
pub(crate) struct GameTablesLoad {
    fs: Option<Arc<FileSystem>>,
    pending: Option<std::thread::JoinHandle<GameTables>>,
}

impl GameTablesLoad {
    /// Start loading the first set now.
    pub fn new(fs: Option<Arc<FileSystem>>) -> GameTablesLoad {
        let mut load = GameTablesLoad { fs, pending: None };
        load.prepare();
        load
    }

    /// Start loading a set, unless one is loading or loaded already.
    pub fn prepare(&mut self) {
        if self.pending.is_some() {
            return;
        }
        let fs = self.fs.clone();
        // `units::load` keeps its builder chain in stages for a 1 MB main-thread stack in debug builds; give this
        // thread room to spare.
        self.pending = std::thread::Builder::new()
            .name("game-tables".into())
            .stack_size(16 << 20)
            .spawn(move || GameTables::load(fs.as_deref()))
            .map_err(|e| log::warn!("game tables: no loading thread ({e}); loading on the main thread"))
            .ok();
    }

    /// The loaded set, waiting for it if it is not finished (or loading it here when no load is under way).
    pub fn take(&mut self) -> GameTables {
        let start = Instant::now();
        let tables = match self.pending.take().map(std::thread::JoinHandle::join) {
            Some(Ok(tables)) => tables,
            Some(Err(_)) => {
                log::warn!("game tables: the loading thread panicked; loading on the main thread");
                GameTables::load(self.fs.as_deref())
            }
            None => GameTables::load(self.fs.as_deref()),
        };
        log::debug!(target: "tables", "game tables taken after waiting {:.1?}", start.elapsed());
        tables
    }
}

impl GameState {
    /// A session's state over a fresh set of `tables` ([`GameTablesLoad::take`]).
    pub fn new(fs: Option<&Arc<FileSystem>>, tables: GameTables) -> GameState {
        let GameTables { units, items } = tables;
        let info = Rc::new(GameInfo::default());
        *info.wall_clock.borrow_mut() = Some(Rc::new(crate::wall_clock::SystemClock));
        units.set_wall_clock(std::sync::Arc::new(crate::wall_clock::SystemClock));
        units.host_times_hits();
        GameState {
            units: Rc::new(units),
            info,
            items: Rc::new(items),
            zones: fs.cloned().map(ZoneProbe::new),
            started: Instant::now(),
            fps_window: (0, 0),
            pregame: true,
            spawn: [0.0; 3],
        }
    }
    /// Takes the session's part of a network event, as `headless.rs`'s session does.
    pub fn on_net_event(&mut self, ev: &NetEvent) {
        // Messages start timers by this clock, also before the world's frames tick it (0x0845's time of day).
        self.units.set_time(self.started.elapsed().as_millis() as u32);
        match ev {
            NetEvent::Characters(_) => self.pregame = false,
            NetEvent::Realm { account, name, token, .. } => {
                *self.info.account_name.borrow_mut() = account.clone();
                *self.info.realm_name.borrow_mut() = Some(name.clone());
                self.info.realm_token.set(*token);
            }
            NetEvent::ServerTime(t) => {
                let (server, client) = crate::wall_clock::server_time_sample(*t);
                self.info.set_server_filetime(server, client);
            }
            NetEvent::RealmId(id) => self.info.realm_id.set(*id),
            NetEvent::Latency(ms) => self.info.latency_ms.set(*ms),
            NetEvent::ChangeWorld(cw) => {
                self.spawn = cw.position;
                self.info.world_id.set(cw.world_id);
                // A new world registers its units afresh.
                self.units.change_world(cw.world_id);
            }
            NetEvent::Status(Status::InWorld) => {
                self.info.loaded.set(true);
                // FUN_14043aff0 runs from the world-ready check (FUN_1403e8000). PROVISIONAL: the net thread sends
                // 0x00F2 as soon as 0x00AD arrives, before the player and quest log; 0x0061 is taken instead.
                self.units.communicator_world_ready();
                // `ZoneCompletionUpdated` is found from where the player stands.
                let [x, _, z] = self.spawn;
                self.units.set_player_position(self.spawn);
                if let Some(zones) = &mut self.zones {
                    self.units.set_player_zone(zones.zone(self.info.world_id.get(), x, z));
                }
                self.units.entered_world();
            }
            NetEvent::PlayerUnit(u) => self.units.assign_player(*u),
            NetEvent::InstanceSettings(s) => self.units.world_settings(s),
            NetEvent::Message(m) if self.pregame => {
                self.units.apply_pregame(m);
            }
            NetEvent::Message(m) if !self.units.apply(m) => {
                log::trace!("net: {} (0x{:04X})", m.name(), m.opcode());
            }
            _ => {}
        }
    }

    /// Each frame in the world: the clock, and the player's position and the zone under it (FUN_14053a990 compares
    /// the unit's zone with the world's every frame, `SubZoneChanged`).
    /// `zone`: the zone under the player when the caller has its tile loaded; otherwise it is read here.
    pub fn tick(&mut self, position: [f32; 3], zone: Option<u32>) {
        let now = self.started.elapsed().as_millis() as u32;
        self.units.set_clock(now);
        // GameLib.GetFrameRate: the frames of the last second or so, refreshed once a second.
        let (since, frames) = &mut self.fps_window;
        *frames += 1;
        let elapsed = now.wrapping_sub(*since);
        if elapsed >= 1000 {
            self.units.set_frame_rate(*frames as f32 * 1000.0 / elapsed as f32);
            self.fps_window = (now, 0);
        }
        self.units.set_player_position(position);
        if let Some(zone) = zone {
            self.units.set_player_zone(zone);
        } else if let Some(zones) = &mut self.zones {
            self.units.set_player_zone(zones.zone(self.info.world_id.get(), position[0], position[2]));
        }
    }
}
