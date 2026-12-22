# AGENTS.md

Guidance for AI coding agents working in this repository.

## What this is

Openstar is a from-scratch reimplementation of the **WildStar** game client in
**Rust** with a **Vulkan** renderer. The design is reconstructed from the shipped
binary (`Client64/WildStar64.exe`), its game data and its own UI scripts. The
client's protocol and game rules are written up in `spec/` (see "Provenance"
below), which is the source of truth for anything the binary decides.

Current scope: login screen (3D planet + skybox), full STS/SRP6 login,
realm handshake, world connection, and a character-select screen with 3D
characters (costumes, skin atlas, dyes, animation). Both screens' UI is the
game's own PreGame Lua addons and form XML, run by `openstar-lua` and drawn
through `openstar-ui` and our Vulkan renderer. After character select the
client enters the world. It streams and draws the terrain, props and sky,
and the player's character walks with blended animation and collision,
sending its movement to the server. The other units the server registers are
drawn with their creature models, humanoids in their gear. A headless mode
does the same without a window, and also tracks the units around the player
and their combat and casts abilities. The in-game Lua addons run in both and
draw in the window, with the keys and buttons dispatched through the input
map's bindings; every library native the stock addons call is built, some in
part (`docs/LUA_NATIVES_TODO.md`). The window client also targets units, casts
from the action bar and draws spell animations and telegraphs. Not built yet:
interacting with units, voices and reverb (music, ambience, the UI's sounds and the units' spells and steps play), character create/delete and
most other gameplay.
`README.md` has the user-facing summary.

## Where to read more

This file holds what every task needs. The details live in the files below: read one when your task touches its
area, not up front, and search the long ones instead of reading them whole.

| File | Read it when |
|------|--------------|
| `docs/agents/crates.md` | working inside a crate: its modules and files, and how wire messages are generated |
| `docs/agents/lua-modules.md` | working on `openstar-lua`: one line per module with its natives and opcodes (long: search it) |
| `docs/agents/debugging.md` | checking a change headless, taking captures, profiling, or adding an `OPENSTAR_*` switch |
| `docs/agents/provenance.md` | reversing something, writing or editing a spec, or importing code |

Keep this file short: it is loaded into every session. Put new detail in the file that covers it, link files by
path, and do not `@`-import them here, which would load them every time.

## Workspace layout

| Crate | Path | Role |
|-------|------|------|
| `openstar-protocol` | `crates/protocol` | The client's view of the protocol over `openstar-wire` (re-exported as `wire`): pre-game types built from wire messages (`pregame`: `CharacterSummary`, `ChangeWorld`, `decode_character_list`), movement and chat command helpers (`commands`), GUID helpers (`guid`), SRP6 (`srp6`) and RC4 (`rc4`) for STS. No I/O. |
| `openstar-net` | `crates/net` | TCP connections: STS auth (`sts`, port 6600), and the realm (23115) and world connections (`conn`: frames opened and sealed with `openstar-wire` per connection state, ping/pong, rekey). Emits `NetEvent`s to the client, with every message it does not handle itself as `NetEvent::Message(AnyMessage)`. |
| `openstar-vfs` | `crates/vfs` | Game data: KCAP `.index`/`.archive` mounting, `.tex` (raw + DCT codec), `.m3` models (geometry, skinning, bones, animation, collision, and the particle effects: emitter blocks, their tracks, life curves and spawn shapes, in `m3/particle.rs`), `.sky`, `.tbl` tables, `.area` map tiles (placed props, terrain heights and layers). |
| `openstar-ui` | `crates/ui` | Retained window tree for the game's UI: form XML (`form`, `template`), anchors and layout (named anchors: a form edge's `*EdgeControlsAnchor` that siblings' `*AnchorPoint` follow), sprites (`sprite`), colours, fonts, text layout and glyph atlas (`font`), the glyphs as GDI makes them (`glyph`, over skrifa), AML markup (`aml`), input and window events (`input`), the SliderBar's value, parts and dragging (`slider`), the Grid's columns, rows, selection and focus (`grid`), the TabWindow's tab groups, tab strip, tab switching and dragging (reordering, tearing a tab off into its own window and dropping it on another strip) (`tab`), moving and sizing windows with the mouse (`Moveable`, `Sizable`, `RequireMetaKeyToMove` with Ctrl, the sizing handles and limits, `WindowMove`) (`window_move`), the drag in progress and what the mouse does to it (`drag`), the BagWindow's layout, mouse and drawing (`bag`), tooltips (`tooltip`), and a `DrawList` of textured quads (`render`, `draw`). No GPU or I/O: files come through `UiFiles`. |
| `openstar-lua` | `crates/lua` | UI addon scripting host: `LuaRuntime` (mlua, Lua 5.1 vendored, matching the client's 5.1.4), `stdlib` (the client's library set: no io/coroutine, trimmed os, bit32), `ApiModule` trait for native libraries registered eagerly or via `package.preload`, addon loading (`addon`: toc.xml, reading and writing `Addons.xml` and the client's rules for which addons load; `LuaRuntime::add_addons` / `load_addons`: replacements, `ModuleLoaded`, `OnLoad` in name order; `LuaRuntime::addons_xml`; `LuaError` and the error limit in `host`; `RequestReloadUI`'s flag, `LuaRuntime::take_reload_request`, which the hosts act on by rebuilding the in-game UI) through an `AddonSource`, the Options screen's environment, its 35 globals and the `OptionsScreen` enums over the in-game addon manager (`options`: `AddonManager`, `OptionsLink`, `OptionsRequest`; the console variables are one `ConsoleVariables` store the runtimes share), event/timer dispatch (`host`), the `Apollo` (with `SetNavTextAnchor`'s anchor), `ApolloTimer`, `ApolloColor`, `CColor`, `Vector3` and `PreGameLib` libraries, the window bindings (`window`: `Apollo.LoadForm`, `XmlDoc`, `Apollo.BeginDragDrop` / `BeginClickStick` and the drag-drop events, the `Window` classes over `openstar-ui`, with the `CashWindow` amounts and display width and the Lua window subclasses forms name), the `Unit` class over a `Units` store (`unit`, `unit_stats`) that `unit_sync`, `cast`, `ability` and `combat_state` keep in step with the server's unit, spell and ability messages (casts, cast bars, `CombatEvent`s, the ability list and the cast requests built from it, tagging, crowd control, threat, cooldowns), `buff` the units' buffs from the casts' target nodes (and `Unit:GetBuffs`, the `Game.Spell` class and its tooltip getters), `weasel` the client's text formatter behind `String_GetWeaselString` (`spec/rules/text-formatter.md`) and `spell_tokens` the game values its `$(eff=...)` / `$(spell=...)` tokens read, `ui_event` and `combat_log` the Apollo events those messages raise (`CombatLog*`, `DamageOrHealingDone`, `SpellCastFailed`, buff and CC events), queued by `Units::apply` and fired by `LuaRuntime::fire_unit_events`, with `death` keeping the local player's death state, the resurrect dialog's events and its resurrect requests, `money` its wallet and `item` its items (and `Unit:GetInventoryItems` / `GetEquippedItems`, the containers' active slots, `GameLib.GetTotalInventorySlots` and `GameLib.DoAnyItemsBeginQuest`, and `Unit:GetBasicStats` in `unit`), `GameLib` (`gamelib`) over that store (and a drag's item location, `DragDropDataToItemLocation` / `ItemLocationToDragDropData`), the `Money` library and `Game.Money` class (`money`), the `Item` library and `Game.ItemData` class (`item`), the items' tooltip data, `GetDetailedInfo`, `GetRuneSlots` and the trade and salvage checks (`item_tooltip`), the `Unit` methods the unit tooltip reads, with the instance portals' and harvestables' rows (`unit_tooltip`), the `Unit` library and its enums (`unit_lib`), the `Spell` library and its enums (`spell_lib`), the `CombatFloater` library and the floater requests it queues (`combat_floater`), the `DialogSys` library over the NPC and communicator dialog, its quest accept, retry and complete requests, which 0x0358 DialogEnd ends (`dialog`), the communicator's messages from 0x0757 and `CommunicatorLib`, with the triggers that offer them by zone, level, reputation and quests (`communicator`), the `Quest` library and its constants (`quest`), `PathMission` and `P2PTrading` over the player-to-player trade from 0x0193 / 0x018E / 0x0195 / 0x0196 / 0x0198: both sides, commit flags, items and money, and the initiate, accept, add, remove, money and commit requests (`trading`), the local player's paths, their level caps and `PathLevel.tbl` / `PathReward.tbl` level rewards, the Scientist's scanbot from 0x0669, its unlocked profiles and the 0x068C scanner name, the Settler hubs' avenue totals from 0x08B7 and the infrastructures from 0x0674, and `PlayerPathLib` (`path`, `settler_hub`), its path episodes, `PlayerPathLib.GetCurrentEpisode` / `GetEpisodes` and the `Game.PathEpisode` / `Game.PathMission` objects with a mission's subtype, completed and needed counts and map regions (`path_episode`), the Soldier holdouts' statuses from 0x067B / 0x0679 / 0x067C / 0x0678 / 0x067A / 0x0680 / 0x0681, the active set behind a holdout mission's state and the `Game.SoldierEvent` object (`soldier_event`), its quest log from 0x035F / 0x035C, the episodes derived from it, `QuestLib.GetTrackedEpisodes`, `QuestLib.IsInitialized`, the PvP quest count and `QuestLib.AbandonAllPvPQuests` and `Quest:Abandon` with their 0x035A requests, the known quest categories (`QuestLib.GetKnownCategories`, `Game.QuestCategory`) the `Game.Episode` object and its `Game.QuestHub` (`quest_log`), the level-up unlocks, `GameLib.GetLevelUpUnlock`, `GameLib.GetPendingLevelUpUnlocks` and the viewed set (`level_up`), the reward rotations from 0x07CA and their grants from 0x07C7 / 0x07C8 / 0x07C9 / 0x07CB, `GameLib.GetRewardRotation` / `GetRewardRotations`, and `GameLib.RequestRewardUpdate` with its per-type send limit (`reward_rotation`), `GameLib.GetLocalTime` / `GetServerTime` over a host `WallClock` and 0x0117's server time offset and the `Time` object (`wall_clock`), the player's zone, `GetCurrentZoneName`, `GameLib.GetCurrentZoneId`, `GameLib.GetCurrentZonePvpRules`, `GameLib.GetPvpFlagInfo` and its unflag countdown, `GameLib.TogglePvpFlags`, and `SubZoneChanged` (`zone`), 0x00F1's world settings, 0x025E's realm PvP flag (`GameLib.IsPvpServer`), 0x01B2's prime levels (`GameLib.GetPrimeLevelAchieved` / `GetPrimeLevelsAchieved`), the instance portal dialog from 0x0164 with `SetInstanceSettings`, `ResetSingleInstance` and `OnClosedInstanceSettings` (0x0163 / 0x0153 / 0x00D2) and the reset results from 0x0155 / 0x0154, the current world's `GetWorldMaxPrimeLevel` and `GetWorldHeroismMenaceLevel`, the pending-removal warning, the nav point flag and the city directions of `CityDirection.tbl` with `MarkCityDirection`, and `OpenFortunes` with no Fortunes screen (`world_state`), the input map's key bindings, `GameLib.GetKeyBinding`, the current keyset and the server's keysets from 0x056F laid over the base map, with their 0x0570 / 0x0571 requests, the rebinds saved and sent back as 0x056F, `IsKeyBindable`, `GetInputActionCategories` and `PauseGameActionInput` (`keybinding`), the `ActionConfirmButton`'s `SetActionData` and click, so far the `SaveKeyBinding`, `DeleteItem`, `SalvageItem`, `EquipItem` and `WakeHereService` types (`confirm`), the `BagWindow` class over the player's items, its natives and the item requests its clicks and drops send (`bag_window`), the input manager's dispatch from a key or button through the bindings to the input actions going down and up, and the Apollo events the world's listener fires for them (`input_dispatch`), the map zone under the player, `GameLib.GetCurrentZoneMap`, `GameLib.GetZoneMap`, `GameLib.IsTutorialZone`, `GameLib.IsInLocation` and the zones' explored hexes from 0x01B4 with `GameLib.GetZoneExplorationPercent` (`map_zone`), a unit's name, race, class and sex (`unit_identity`), `Unit:GetDispositionTo` from threat, groups and factions and `Unit:IsPvpFlagged` (`disposition`), the unit clusters from 0x0262 and `Unit:GetClusterUnits` (`cluster`), the premium system, tier and account currencies in `AccountItemLib` (`account_item`), the account's and the character's entitlements from 0x0968 / 0x0973 / 0x0918 and `AccountItemLib.GetEntitlementCount` (`entitlement`), the store-link check, the catalog-ready flag from 0x0987 / 0x0989 and the (empty) store banners in `StorefrontLib` (`storefront`), `Prerequisite.tbl` and the level, own-level, base-faction and nested prerequisite checks (`prerequisite`), the class innate abilities, `GameLib.GetClassInnateAbilitySpells` and the current innate index with its 0x016F request (`innate`), the account's pending and bound items, `AccountItemLib.GetPendingAccountItemGroups` and `GetAccountItems` (`account_inventory`), `CSIsLib.IsCSIRunning` (`csi`), `MarketplaceLib`'s commodity and auctionable browse trees and searches, its auction and order limits, the auction deposit, `GetItemProperties`, and its 0x03ED / 0x03EC / 0x03E6 / 0x07DC requests (`marketplace`), `CREDDExchangeLib.RequestExchangeInfo`'s 0x0269, `GetCREDDHistory`'s 0x03E7 and `CancelOrder`'s 0x0267 requests and the `Game.CREDDExchangeOrder` object (`credd`), `CraftingLib` over the universal schematics' materials, the tradeskill talents with their pick and reset requests (0x084E / 0x0858), the station checks, the professions, schematics and schematic lists, current craft, power cores, circuit board crafting groups and the additive and catalyst lists (`crafting`), the static tradeskill database, the professions from 0x0856..0x0861, the current craft from 0x0854 / 0x0853 and the supply satchel from 0x025E / 0x0199 (`tradeskill`), `ContractsLib`'s contract limit from reward property 37, its per-type contract lists and the contract-board check (`contracts`), the resource conversions of `ResourceConversion.tbl` / `ResourceConversionGroup.tbl` and `MatrixWindow:GetResourceConversions` (`resource_conversion`), the Primal Matrix's node store from `PrimalMatrixNode.tbl` / `PrimalMatrixReward.tbl`, 0x06DF's saved ranks and `MatrixWindow`'s `GetStarterNode`, allocation counts and `GetAllRewards` (`primal_matrix`), the Galactic Archive's articles from 0x0104 / 0x0102, `GalacticArchiveArticle.GetArticles` and the article and entry objects (`galactic_archive`), the enum globals of the window classes such as `ZoneMapWindow` (`window_class`) and the zone map's `CreateOverlayType` (in `window`), the live events running for 0x0700's public events, `LiveEventsLib.GetBonusLiveEventList` and the `Game.LiveEvent` object (`live_event`), the active hazards from 0x010A / 0x0109 / 0x010B, `HazardsLib.GetHazardActiveList` and `GetHazardDisplayString` (`hazard`), the PvP leaderboards from 0x057A, their 0x0799 requests and `LeaderboardLib.GetLeaderboard` / `GetNextUpdate` (`leaderboard`), the player's macros, `MacrosLib.GetMacrosList` / `GetMacro`, `CreateMacro`, `SetMacroData`, `DeleteMacro`, `DoMacro` through the chat commands and `GetMacroIconList` over the `IconSprites` skill folders (`macros`), the achievements from 0x00AE / 0x00AF, their points, the category tree and parents, the recent completions, `Game.Achievement`, the tradeskill achievement trees from `TradeskillAchievementLayout.tbl` and `GetCategoryForMatchingGame` (`achievement`), the player's titles from 0x018B / 0x018A / 0x0189, `CharacterTitle` and the `Game.CharacterTitle` object (`character_title`), the pending customer surveys from 0x033E, `CustomerSurveyLib.GetPending` / `GetPendingCount` and the `Game.CustomerSurvey` object (`customer_survey`), the character friends, ignores, rivals and friend invites from 0x03BE / 0x03B5 / 0x03C3 / 0x03CB / 0x03CA / 0x03BA / 0x03BB, `FriendshipLib.GetList` / `GetById` / `GetInviteList` / `GetInviteById` / `IsLoaded` / `IsLocked`, the account friends and invites from 0x03A3 / 0x03B0 / 0x039F / 0x03A0 with `GetAccountById` / `GetAccountInviteById`, the `AddByName` / `Remove` / `RespondToInvite` requests, and the note, type, lock, account-invite, display-name, private-note and residence setters (`friendship`), the `Game.IncidentReport` object, the two last targeted players and the natives that prepare a report from a target, a name, a chat line, a friend, group, guild or neighbor invite or a trade (`incident_report`), the `Game.CommodityOrder` object, its tax and count cap, the owned orders from 0x064C and the 0x0093 cancel request (`commodity_order`), the chat manager's channels from `ChatChannel.tbl`, the `Game.ChatChannel` class, `ChatSystemLib.GetChannels` / `GetEmotes` and the slash-command routine behind `ChatSystemLib.Command` and `Apollo.ParseInput` (`chat`), the server's chat lines, the echo of the player's own, results, system lines, the realm broadcasts and realm-first announcements on the Realm channel, and the joinable channels (`chat_inbound`), the mail inbox from 0x05A3 / 0x05A7, `MailSystemLib.GetInbox` / `IsThereUnreadMail`, its mark-read, take-all and delete requests (0x0122 / 0x0125 / 0x011E), `GetItemFromInventoryId` and the `Game.MailSystem` object (`mail`), the `Tooltip` library's placeholder form natives (`tooltip`), `HousingLib`'s edit and control modes (`SetControlMode` included), dye options, `GetResidence`, `RefreshUI`, `RequestVendorList` and `GetPlot` with no plot, `IsHousingWorld`, `IsOnMyResidence`, `IsOnMyCommunity`, 0x010E's owned residence, the random residence and community lists from 0x0527 / 0x0526 with their visits, the neighbor visit, evict and invite-answer requests, the neighbor inviter from 0x0514, the community's rank checks, plot reservation and visit, `RequestTakeMeHome`, the mannequin poses, the decor catalog, the plug vendor list from 0x0508 and `AddItemToCrate`'s 0x04E7 (`housing`), the `Game.Decor` object and the decor previews, which find no plot (`decor`), `CollectiblesLib.GetMountList` over the tag-5 spells and the Ability Book, `GetVanityPetList` and `HasPurchasedAllStorePets` over the tag-10 ones, `PetCustomizationLib.CanCustomize`, `GetUnlockedPetFlairByType` and `GetCustomization`, the unlocked pet flair from 0x012E / 0x068D / 0x023B, and the `Game.PetCustomization` and `Game.PetFlair` objects with the 0x07ED flair requests (`collectibles`), the `Sound` library's play requests (`sound`), `AlienFxLib` with no AlienFX runtime (`alienfx`), riders, vehicle seats, `GameLib.GetPlayerTaxiUnit` / `GetPlayerMountUnit` / `GetPlayerVehicleUnit` / `GetPlayerGenericVehicleUnit`, `Unit:IsMounted` and `Unit:IsInVehicle` (`vehicle`), `GameLib.GetTextTypeMaxLength` and `GameLib.IsTextValid` (`user_text`), the default recall command and the bind point (`recall`), the mount and potion shortcuts (`shortcut`), the local player's duel, its events and requests (`duel`), the player's pets from 0x0068 / 0x077F, the pet bars' shortcuts from 0x016C / 0x016B, `GameLib.GetPlayerPets`, `GetPetDismissCommand` and `SummonVanityPet` (`pet`), `GameLib.GetReputationLevels`' names and fixed thresholds, the player's reputations from 0x025E / 0x01A5 with their events and `GameLib.GetReputationInfo` (`reputation`), `TaxiNode.tbl` and `GameLib.GetRapidTransportDestinationsForWorld` with its prices, `GetTaxisForWorld` over the unlocked taxi nodes from 0x0188 / 0x0186 / 0x0187 and `GetNearestRapidTransportNodeForWorldLocation` (`taxi`), the generic unlocks from 0x0981..0x0985, `GameLib.GetUnlocksForType` and `GameLib.ConfirmPartialUnlock` with its 0x0400 request (`generic_unlock`), the game commands of `GameLib.GetGameCommand` (`game_command`), the level caps, teleport spells, base faction and class names of `GameLib` (`player_info`), the player's XP, rest XP and Elder Points and the `GetXp` globals (`xp`), the rune schematics, levels, sets and element masks with the runecrafting lists, filters and property ids, and the items' rune slots (layout and socketed runes from 0x056B / 0x056D, kept in `item`) with `GetItemsWithRuneSlots`, `GetValidRuneItems`, `GetEngravingInfo` and `InstallRuneIntoSlot`'s 0x085B (`runecrafting`), 0x092C's reward properties and their modifiers, the static per-tier ones from `RewardPropertyPremiumModifier.tbl`, `GameLib.GetOmnibitsBonusInfo`, `HasXPBonus` and `GetXpBonusData` (`reward_property`), 0x0971's privilege restrictions and `GameLib.IsPrivilegeRestricted` (`privilege`), `GameLib.GetKnownDyes` over the type-1 generic unlocks and `GetDyeCost` (`dye`), `TargetMarker.tbl`, `GameLib.GetAvailableTargetMarkers`, `GetTargetMarkerIcon` and `ClearAllTargetMarkers` with its 0x0432 requests (`target_marker`), `GameLib.SearchRelationshipStatusByCharacterName` over the friends, neighbors and group (`relationship`), `CostumesLib`'s active slot, slot count and maximum, `SetCostumeIndex` with its 0x0256 request and cooldown, and the Holo-Wardrobe's unlocked items from 0x025A / 0x0259 / 0x0258 (`costume`), the guild list from 0x0497 / 0x0493 / 0x0495, the pending guild invite from 0x0491, `GuildLib.GetGuilds`, `GetPermissions`, `GetCreateCost`, the `Create` / `Accept` / `Decline` requests and the `Game.Guild` object (`guild`), the reward tracks from 0x07D3 / 0x07CD / 0x07D5, the active track per type, the track and reward templates, `RewardTrackLib.GetActiveRewardTracks` / `GetActiveRewardTrackByType` and the `Game.RewardTrack` object with `GetAllRewards` (`reward_track`), the challenges from 0x00C7, the running one per type, `ChallengesLib.GetActiveChallengeList`, their timers, the activate, abandon and shared-challenge requests, the reward track points and the `Game.Challenges` object (`challenge`), the bug report categories, `GameLib.GetErrorCategories` and `GameLib.ReportBug`'s 0x0830, and the support ticket categories of `PlayerTicket_GetErrorTypeList` / `PlayerTicket_GetSubtype` (`bug_report`), the zone completion manager's per-zone counters, `GameLib.GetWorldCompletionPercent` and `GameLib.GetZoneCompletion` (`zone_completion`), `TutorialLayout.tbl`, `GameLib.GetTutorialLayouts`, `GameLib.GetPendingTutorials`, the tutorials of `Tutorial.tbl` / `TutorialPage.tbl` with `GameLib.GetAllTutorials` / `GetTutorial`, the tutorial visibility flags, the tutorial sound and `TutorialAnchor.tbl` with `GameLib.GetTutorialAnchorInfo` (`tutorial`), the loot drops, roll set and master-loot map from 0x07F2 / 0x08A2 / 0x08A3, `GameLib.GetLootRolls`, `GameLib.CanVacuum`, `GameLib.IsNeedRollAllowed`, `GameLib.GetMasterLoot`, the roll choices of `RollOnLoot` / `PassOnLoot` and `AssignMasterLoot`'s 0x00B5 (`loot`), `GameLib.CanRepairAll` / `GetRepairAllCost` over the items' durability and base value (`repair`), the exit manager's logout countdown from 0x0092 and `GameLib.GetGameExitInfo` (`game_exit`), 0x096E's daily login counters `DailyLoginUpdate`, `AccountItemLib.GetDailyLoginRewardsAvailable` / `GetDailyLoginRewards`, `GetLoginDays` and `GetPremiumLockboxKeyInfo` (`daily_login`), the quest and settler callout toggles (`callouts`), `GameLib.SetSharedChallengePreference`'s 0x012B request and `RefreshCustomTelegraphColors` (`preference`), 0x00FE's character flags, the duel-request and guild holomark natives (`character_flags`), the client's console variables, their types, defaults and settings layers, and the settings `.ini` files' format (`cvars`, the table generated by `python tools/gen_cvar_defaults.py`), `AbilityBook.GetAbilitiesList` over the Ability Book, `ActivateSpell`'s 0x017A request and `CheckSpellActivateRequirements` over `SpellLevel.tbl`, 0x0169's ability points, the AMP power from 0x01A1 / 0x01A3 and `GetEldanAugmentationData`'s AMP and category tables (`ability_book`), 0x019D's action sets, `ActionSetLib.GetCurrentActionSet` and `IsSlotUnlocked` over `ActionSlotPrereq.tbl` (`action_set`; the shortcut bars' visibility from 0x016C / 0x016B is kept in `ability`), the action bar keys: a slot's shortcut pressed and released, its debounce and the 0x04DB / 0x009A requests (`action_bar`), the hidden-interface flag of ToggleInterface and `GameLib.ShowUI` (`interface`), the primary and secondary groups and `GroupLib`'s getters and member tables (`group`), the current match, the matchmaking queues and pending game, `MatchingGameLib`'s getters, `MatchMakingLib.IsQueuedForMatching` and `MatchMakingLib.Queue` / `QueueAsGroup` with their 0x05EF / 0x05F3 / 0x05F8 / 0x05F9 requests over the per-`MatchType` capability table (`matching`), the personal PvP ratings from 0x0140 / 0x05ED with `PvpRatingUpdated` and `MatchMakingLib.GetPvpRatingByType` with its `PvPRatingFloor.tbl` floor (`pvp_rating`), `ContentFinderLib.GetSuggestedContent`'s PvE and PvP suggestions over `MatchingGameMap.tbl` / `MatchingGameType.tbl` and its suggested quest, the `Game.MatchMakingEntry` object with `GetInfo`, and `MatchMakingEntry.is` (`content_finder`), the joined public events, `PublicEvent.GetActiveEvents`, the public event votes from 0x06F1 / 0x06FE / 0x06FF / 0x06FD with `PublicEvent.GetActiveVote` / `CanVote` / `CastVote`'s 0x06EE, the zone's active events from 0x0700 and `PublicEventsLib.GetActivePublicEventList` (`public_event`), every other library's constants and native names generated from the client (`catalog` over `generated/lua_libs.rs`, `LuaRuntime::register_catalog`; natives not built raise errors naming them), the in-game globals (`ingame`), the addons' saved data files (`saved_data`: `OnSave` / `OnRestore` levels, the `AddonSaveData` paths and the XML format), per-addon `profiler` (time/memory/watchdog, mirrors `GetAddonInfo`). No I/O. Status table in `docs/LUA_API.md`. |
| `openstar-wire` | `crates/wire` | The full wire codec generated from `spec/protocol`: LSB-first bitstream (`bits`), outer/inner framing and envelopes (`frame`, `envelope`), the startup and session `FrameCipher` (`cipher`), connection-state routing (`route`, `ConnState`), and a typed struct for every specified message (`generated`). `std` only, edition 2024. Imported from a clean-room client SDK; MIT, see `crates/wire/LICENSE`. |
| `openstar-tables` | `crates/tables` | Self-describing `.tbl` reader and byte-exact writer, character creation/appearance helpers, and a `build.rs` that generates typed readers from the tables' own headers when `WS_TBL_DIR` points at extracted `.tbl` files (a synthetic fixture otherwise). `std` only. MIT, see `crates/tables/LICENSE`. |
| `openstar-nav` | `crates/nav` | World geometry parsers (`.area` terrain, props, water, zones; `.m3` geometry; `.i3`/`.dgn`) and a layered walkable navigation grid with A* (`bake`, `grid`, `path`, `clear`). `std` only. MIT, see `crates/nav/LICENSE`. |
| `openstar-rules` | `crates/rules` | The client's game rules from `spec/rules`, one module per spec, each function citing the client function it mirrors. So far `combat-formulas.md`: `GameFormula.tbl` rows (`formula`), unit properties (`unit`, `CombatUnit`), rating curves, secondary stats, mitigation, Assault/Support Power, power softcap and PvP multipliers (`combat`), a `Spell4Effects` row's tooltip magnitude (`spell`), and a cast's duration and cast bar from `Spell4` / `Spell4Base`, and an ability's `Spell4` row at a tier (`cast`); `spell-effects.md` §4: which targets of a cast get a buff, how long it lasts and which buff bar lists it (`buff`); `creature-presentation.md` §3.4: the `Faction2` chains and `Faction2Relationship` levels a disposition comes from (`faction`); `creature-stats.md`: a creature's base properties from `CreatureLevel` and its archetype, difficulty and tier (`creature`), which `openstar-lua` gives each creature it registers; `item-data.md` §6: an item's stats from its stat and budget rows and its slot (`item`); `creature-presentation.md` §5.1: which units die and the sequence of a death (`death`); `text-formatter.md` §4: the table rows the spell texts' tokens read (`tooltip_data`); `spell-animation.md`: the model sequences and sounds a spell plays on its caster and targets, by weapon, the effect models it holds at their attachment points, and which of several playing moves each bone (`spell_visual`); `audio.md` §8: what units sound like when they step, hit and are hit (`unit_sound`); `telegraphs.md`: the ground telegraphs a spell draws, their shapes, timing and colours (`telegraph`); `spell-visuals-and-beams.md` §6: the `Spell4ClientMissile` rows a cast launches, from where to where, their flight and their sounds (`missile`). Only what the client computes; outcomes the server decides arrive resolved. No I/O. |
| `openstar-audio` | `crates/audio` | The client's audio: its Wwise sound banks (`.bnk` v88: `bank`, `hirc`) and media (`.wem`: ADPCM, and Vorbis with the codebooks of the user's own `WildStar64.exe`), an engine that posts events and mixes what they start (`engine`, no I/O), where sounds are heard from (`place`), and the threads and device around it (`system`, cpal). `spec/rules/audio.md`. |
| `openstar-client` | `crates/client` | Binary `openstar`: winit + Vulkan 1.3 (ash, dynamic rendering) + egui. `renderer.rs` (Vulkan context), `backdrop.rs` (the PreGame scenes as the scripts build them: map props, skies, actor rigs, cameras), `scene.rs` + `scene.wgsl` (draws them), `env_map.rs` (the sky environment cube the lighting reflects), `post.rs` + `post.wgsl` (the client's bloom and colour grade between the scene and the UI), `costume.rs` (character assembly: skin and armour atlases, gear), `dye.rs`, `loader.rs` (background asset loading), `world.rs` (World.tbl row, terrain meshes, tile and model streaming around the player), `world_camera.rs` (the camera behind the player: turning, zoom, collision), `play.rs` (the world session: loading screen, walking, movement to the server), `cast_anim.rs` (the server's spell messages as the animations they play on units), `spell_fx.rs` (the effect models they hold at the units' attachment points, played for their particles and drawn with their meshes' render states), `particles.rs` (the CPU particle emitter of model effects: spawning and moving their particles, their variations and baked life curves) and `scene/particle_pass.rs` + `particle.wgsl` (draws them after the scene: camera-facing, flat or upright quads, texture sheets, the four blend modes, soft particles), `spell_missile.rs` (and as the missiles they launch: projectiles over their birth, trajectory and death anchors, built on `spell_fx.rs`'s effect models, with their sounds), `weather.rs` (the skies' snow, rain and dust around the camera), `unit_sound.rs` (and the units' sounds: their spells, steps and cries), `telegraph.rs` (and as the telegraphs they draw on the ground, with the telegraph settings), `scene/telegraphs.rs` + `telegraph.wgsl` (draws those: a mask over the ground's depth, then its colours and outline) and `scene/actions.rs` (those mixed over the legs' sequences), `entities.rs` (the other units the server registers, the creature models they are drawn with and the humanoids' appearances, assembled on a worker thread), `collision.rs` (terrain and prop collision triangles, the swept-ellipsoid mover), `scene/world_view.rs` (draws the streamed world), `config.rs`, `units.rs` (the unit store from `GameFormula.tbl` / `UnitProperty2.tbl`), `user_data.rs` (the user folder: user addons, `Addons.xml`, the addons' saved data and the console variables' settings files), `options_ui.rs` (the Options screen's environment, built once per run, opened by `InvokeOptionsScreen` and drawn over the game), `store_ui.rs` (the in-game store's environment, built with the in-game UI and drawn over the game while it is open), `video.rs` (the Video page's settings applied: window mode, windowed size and position, vertical sync, frame cap and the display-mode list), `graphics.rs` (its graphics quality settings: view distance, gamma, texture filter and render scale), `lua_host.rs` (runs the PreGame addons per screen and the in-game addons once in the world, routes input), `world_input.rs` + `scancode.rs` (the window's keys and buttons as the input manager's scan codes, through the bindings to the input actions the world and the addons get), `ingame_ui.rs` (the in-game addon folders and libraries, shared with headless, and the window client's game state: units, `GameInfo`, the zone under the player), `charscreen.rs` (stand-in `CharacterScreenLib` etc.), `ui_render.rs` + `ui.wgsl` (draws the UI draw list; textures decode on a background thread). egui is only used for the F8 log and F9 profiler overlays, and for a temporary server panel on the login screen (`server_picker.rs`: host and ports for the next login, optionally saved to `config/client.toml`). |

Dependency direction: `client → net → protocol`, `client → vfs`, `client → audio → vfs`,
`client → lua → ui`; `wire`, `tables` and `nav` depend on nothing (std only)
and may be used by any crate; `rules` depends only on `tables`. Keep `protocol`, `wire`, `tables`, `nav` and
`vfs` free of networking/GPU dependencies. New message codecs belong in
`openstar-wire` (generated from `spec/protocol`), not as hand-written bodies in
`openstar-protocol`. After adding or changing a spec, rerun
`python tools/gen_wire.py` (see `docs/agents/crates.md`). Shared dependency versions live in
the root `Cargo.toml` `[workspace.dependencies]`; crates use `dep.workspace = true`.

## Reference docs (read before changing the related area)

- `ARCHITECTURE.md`: RE findings and how they map to the code (transport,
  framing, crypto, STS, world connection, renderer).
- `docs/ARCHIVE_FORMAT.md`: `.index`/`.archive` format.
- `docs/WORLD_LOADING.md`: what `ServerChangeWorld` carries and how the client turns
  a world id into files (World.tbl, `.map`, `.area` tiles, loading screen).
- `docs/CHARACTERS.md`: how appearance data resolves to models and textures, then
  the open character rendering issues, plus debugging tips.
- `spec/`: the client's protocol and game rules, reverse-engineered from the
  binary. `spec/protocol/<opcode>-<Name>.md` has one spec per message,
  `spec/rules/*.md` the client-side game rules (combat formulas, spell effects,
  telegraphs, threat, locomotion, death, quests, ...), and `spec/INDEX.md`,
  `spec/INDEX-opcodes.tsv` / `.json` index every opcode. Read the matching
  spec before implementing a message or a rule.
- `docs/SERVER_OPCODES_TODO.md`: the client→server opcodes as a roadmap. It is
  **generated** from `spec/INDEX-opcodes.tsv`: regenerate with
  `python tools/gen_server_opcodes.py docs/SERVER_OPCODES_TODO.md` instead of
  hand-editing the table, and tick boxes when you implement an opcode.
- `docs/LUA_API.md`: the client's embedded Lua (5.1.4 + sandbox), how natives are
  registered, addon lifecycle, event dispatch and the PreGame minimum API. The
  full generated catalogue is `docs/lua_api_catalogue.md`; regenerate it with
  the scripts in `tools/lua_api/` (commands in `docs/LUA_API.md`).
- `docs/LUA_NATIVES_TODO.md`: the library natives as a roadmap, each ticked when built, with how often the stock
  addons call it. It is **generated**: regenerate with
  `cargo run -p openstar-client -- --gen-natives-todo docs/LUA_NATIVES_TODO.md` (needs the game data) instead of
  hand-editing it, after building natives. The headless `unbuilt` command lists the same natives in a live session.
- `docs/CONTROLS.md`: how a key reaches the game through the client's bindings, the input actions we do not act on
  yet, saving rebinds, and the recommended order.
- `docs/OPTIONS_SETTINGS.md`: how the Options screen's console variables are to reach the game: the shared
  plumbing, saving and loading, what each setting drives, and the recommended order.
- `tools/frida/`: Frida scripts for capturing the real client's traffic.

Update these docs when your change confirms, corrects or extends what they say.
Mark guesses as **PROVISIONAL** and confirmed facts with their source (decompiled
address, `spec/` file, or verified against real data).

## Provenance (clean room)

Everything in this repository is derived only from the client binary (`WildStar64.exe`, build 16042), the client's
data files, its stock Lua addons and form XML, and captures or screenshots of an unmodified client.

Do not read, port or cite third-party server emulators, asset viewers or other
reimplementations, and do not describe what "a server" or "another project"
does as evidence. The test server on the LAN is a black box to talk to, not a source.

The spec in `spec/` is the source of truth. When code and spec disagree, find out which is wrong from the binary
or data, fix it, and update the spec. When you reverse something new, write it into `spec/` in the same format.
Generated code (`crates/wire/src/generated`, `crates/lua/src/generated`, `docs/lua_api_catalogue.md`) is
regenerated, never hand-edited. The spec format, the status levels, how to cite each source and the rules for
imported crates are in `docs/agents/provenance.md`.

## Build, test, run

Windows, stable Rust, a Vulkan runtime (`vulkan-1.dll`). No Vulkan SDK or shader
toolchain is needed: WGSL shaders are compiled to SPIR-V at startup with `naga`.

```sh
cargo build --workspace
cargo test  --workspace
cargo clippy --workspace

cargo run -p openstar-client                                  # GUI client (reads config/client.toml)
cargo run -p openstar-net  --example handshake [-- host port] # headless handshake probe
cargo run -p openstar-vfs  --example vfs_ls -- <Patch dir> [path|grep:<s>|tblgrep:<table>|text:<id>,...|props:<map>|terrain:<map>[@x,z]|<s>] [out]
cargo run -p openstar-vfs  --example m3_lut -- <Patch dir> <vfs path>
```

Dependencies and `openstar-vfs` are built at `opt-level = 3` even in dev builds
(LZMA + DCT decoding is ~10x slower otherwise). Don't remove that profile override.

### Configuration and game data

- `config/client.toml`: server `host`, `port` (realm), `sts_port`, and
  `data_path` (the WildStar `Patch` folder). If `data_path` is unset, the client
  mounts `Patch` next to the exe. The GUI client exits with an error naming
  the folder (and whether it came from the env var, the config or the default)
  if no archives mount there, and on a config file that does not parse.
- `Client64/` holds the original proprietary client binaries. It is git-ignored
  and **must never be committed**. The same applies to any extracted game assets,
  captures, or dumps: write those outside the repo or to a git-ignored location.

### Headless verification

The renderer can be checked without anyone looking at the screen:

- `OPENSTAR_CAPTURE=<file.ppm>` (+ `OPENSTAR_CAPTURE_FRAME=<n>`) renders that
  frame to a PPM and exits. Frames are counted only while nothing holds the
  capture (the character, UI textures or the world still loading), so `<n>`
  is that many frames after the wait. `OPENSTAR_SCENE_ONLY=1` hides the UI. `OPENSTAR_NO_POST=1` skips the bloom and colour
  grade (`post.rs`), to compare the scene as drawn.
- `OPENSTAR_FAKE_CHARACTERS=1` seeds a sample roster without a server;
  `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` seeds one character.
  `OPENSTAR_CHAR_ZOOM=<0..1>` sets the char-select camera slider (1 = the
  client's face close-up). `OPENSTAR_HIDE_PROPS=<substr>,...` drops map props
  by path and `OPENSTAR_HIDE_SKY=<substr>,...` drops sky models;
  `OPENSTAR_SHOW_ALL_PROPS=1` also draws the ones held back until their
  materials can be shaded (`backdrop::is_unshaded_prop`).
- `OPENSTAR_WINDOW_SIZE=<w>x<h>` sets the window size in physical pixels (to
  match a reference screenshot's aspect); `OPENSTAR_SCENE_TIME=<seconds>`
  starts the scene clock (camera loop, animated props) that far in, so
  captures are reproducible.
- `openstar --dump-backdrop [<race> <sex> <faction>]` prints both PreGame
  scenes' cameras, the char-select stage layout and the nearby map props.
- `openstar --dump-costume <race> <sex>` prints an assembled costume;
  `--dump-atlas <race> <sex> <out_dir>` writes the composited skin atlas;
  `--dump-account <email> <password>` logs in to the live server and dumps
  each character's real costume. `OPENSTAR_ATLAS_SKIP=<slot>,...` drops atlas layers.
  `--dump-change-world <email> <password> [<index>]` enters the world with
  that character and prints the decoded `ServerChangeWorld`, its World.tbl row
  and the terrain under the spawn. `--dump-spawn <world> <x> <y> <z>` prints
  that spawn report offline for any position.
  `--dump-particles <m3 path> [<seconds>]` runs a model's particle emitters at
  the origin through its first sequence and prints their live counts and boxes.
- Frame profiling (`crates/client/src/frame_profile.rs`, log target `perf`):
  `OPENSTAR_FRAME_PROFILE=<frames>` logs the fps and each frame phase's
  average and worst time (world tick, Lua, egui, and the renderer's fence
  wait, scene update, recording, submit) every N frames.
- Lua profiling (`crates/lua/src/profiler.rs`, log target `lua::perf`):
  `OPENSTAR_LUA_PROFILE=<frames>` logs a per-addon report every N frames;
  `OPENSTAR_LUA_FRAME_BUDGET_MS` / `OPENSTAR_LUA_SLOW_CALL_MS` set the warning
  thresholds; `OPENSTAR_LUA_WATCHDOG_ABORT_MS` aborts runaway calls.
  In the client, F9 toggles the profiler overlay (`OPENSTAR_LUA_OVERLAY=1`
  opens it at startup) and `OPENSTAR_LUA_SCRIPT=<file.lua>` runs a Lua file at
  startup (`crates/client/src/lua_host.rs`); `OPENSTAR_OPTIONS_SCRIPT=<file.lua>`
  runs one in the Options screen's environment each time it opens, e.g. to pick
  a page for a capture (`crates/client/src/options_ui.rs`). F8 toggles the dev log
  (`OPENSTAR_LOG_OVERLAY=1` opens it at startup).
- `openstar --headless [<email> <password>] [--host <h>] [--char <i|name>]
  [--cmd "a; b"] [--script <file>] [--verify [<m>]] [--no-ui] [--interactive]`
  enters the world with no window, loads the in-game addons and takes movement
  commands (`help`); `--verify` walks and checks the server followed via the
  server's `!where` command (exit code 1 on failure). Credentials can come from
  `OPENSTAR_EMAIL` / `OPENSTAR_PASSWORD`. See `docs/WORLD_LOADING.md`.
- `OPENSTAR_WORLD=<world> <x> <y> <z> [<yaw>]` enters that world with no
  server (loading screen, then the world); `OPENSTAR_WORLD_CAMERA=<distance>
  <pitch> [<yaw>]` sets its starting camera orbit (radians; the yaw turns it
  from behind the player). Captures wait for the loading screen
  and the player's figure; with `OPENSTAR_FAKE_CHARACTERS` the selected fake
  character is the player. `OPENSTAR_WORLD_CAST=<Spell4 id>`
  casts that spell on the player over and over (its animations, missiles and telegraphs only). `OPENSTAR_WORLD_HOLD=<keys>` (some of `wasdqe`, space and
  `1`..`8`) presses those keys through the bindings once the world is in, to capture the figure moving or, with the
  digits, casting from the action bar (with a server).
  `OPENSTAR_WORLD_FX=<m3 path> [<height>]` plays that model's particle effects and mesh at the player over and over
  (`height` metres above its feet, 1.5 by default), to capture them.
  An offline world also runs the in-game addons, with no player unit.
  `OPENSTAR_HIDE_UNITS=1` leaves the other units (`entities.rs`) out of the
  world, to compare captures, and `OPENSTAR_HIDE_WEATHER=1` the weather.
- `OPENSTAR_AUTO_LOGIN=<character index or name>` logs the window client in
  with `OPENSTAR_EMAIL` / `OPENSTAR_PASSWORD` and enters the world with that
  character, to capture the live in-game UI (`OPENSTAR_CAPTURE`).
- `OPENSTAR_MOUSE=<x>,<y>` holds the in-game UI's mouse there (physical pixels), whatever the real one does, to
  capture a tooltip or a hovered window.
- `OPENSTAR_DATA_PATH=<Patch dir>` overrides `data_path` (e.g. on a Linux box
  next to the Windows config).
- `OPENSTAR_NO_SOUND=1` starts the client without sound, as `OPENSTAR_CAPTURE` does. `OPENSTAR_CLIENT_EXE=<file>` is the
  `WildStar64.exe` music is decoded with, if not `Client64/` next to the `Patch` folder or in the working directory.
- `OPENSTAR_USER_DIR=<dir>` overrides the user folder the in-game addons'
  `Addons`, `Addons.xml` and `AddonSaveData` come from (the real client's
  `%APPDATA%\NCSOFT\WildStar`, `~/.local/share/Wildstar` on Linux); point it at
  a copy to test without touching the real client's settings.
  `OPENSTAR_NO_ADDON_SAVE=1` restores addon data and reads the settings `.ini` files but never writes them, nor `Addons.xml`.
- Other `OPENSTAR_*` variables in `crates/client/src` are ad-hoc debug switches;
  grep for them before adding a new one, and document any you add for others to use.

Live-server testing needs the test server on the LAN (`192.168.1.11` by default);
the user provides test credentials. Don't hard-code credentials in source or tests.

## Conventions

- **Fidelity first.** The goal is to match the real client. Base behaviour on
  evidence (decompilation, `spec/`, the real data files), not on
  guesses that happen to look right. When you can't confirm something, say so in a
  comment and in the relevant doc.
- **One implementation per thing.** Before writing a parser or codec, check
  whether `openstar-wire`, `openstar-tables` or `openstar-nav` already has it,
  and build on or replace the older one rather than keeping two.
- Cite the source in comments where it helps: e.g. the decompiled function
  (`FUN_14033bb50`), the table/field name verbatim from `.tbl`, the `spec/` file.
- Errors: `thiserror` in library crates, `anyhow` in the client binary. Use
  `log` macros, not `println!`, outside examples and dev dump tools.
- Unit-test format parsers and crypto with known vectors or real-data round trips
  (see existing tests in `protocol` and `vfs`). Tests must not need game data or
  a network unless they are clearly gated.
- Keep heavy asset decoding off the render thread (`loader.rs`).
- Shaders live in `crates/client/src/scene.wgsl` and `ui.wgsl`; vertex layouts
  in `scene.rs` / `ui_render.rs` must stay in sync with the WGSL inputs. WGSL
  clip space is y-up: naga's SPIR-V writer flips y for Vulkan.

## Git

- Work on a feature branch; `main` is the integration branch.
- Run `cargo test --workspace` and make sure the workspace builds before committing.

## Commits, issues and documents

* Write commit messages in the repository's style: a short imperative-ish summary line (`git log --oneline` shows
  it), then a body that says why when the change is not obvious.
* **No attribution of how the work was produced.** Do not add co-author trailers naming a tool, "made by"
  footers or similar lines to commits, pull requests, issues, comments, code, documents, changelogs or
  release notes. The person who submits a change takes responsibility for it. Language models as a subject of the
  software (an LLM gateway, a model name in a config example) are fine; talk about how a change was made is not.
* Do not push, force-push, rewrite published history or change remotes unless the person you work for asks you to.
* Keep changes focused. Do not reformat files you did not otherwise touch, and do not delete tests to make a
  suite pass.
* If something looks wrong in the data or the protocol, report it with its evidence (a file and line, a packet
  dump, a recording) rather than silently changing it.