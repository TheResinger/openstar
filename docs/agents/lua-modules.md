# `openstar-lua` modules

One entry per module of `crates/lua/src`: what it owns, the Lua natives it builds and the messages it reads or sends.
The list is long: search it for the native, opcode, table or module you need instead of reading it whole.
When you add or extend a module, update its entry here (keep the lists sorted), not `AGENTS.md`.
Not every module has an entry yet: if one is missing, read its source.
The crate does no I/O. `docs/LUA_API.md` has the reverse-engineered API and the status table;
`docs/LUA_NATIVES_TODO.md` lists which natives are built.

## Scripting host

- `LuaRuntime`: mlua, Lua 5.1 vendored, matching the client's 5.1.4.
- `ApiModule`: trait for native libraries registered eagerly or via `package.preload`.
- `addon`: addon loading through an `AddonSource`: toc.xml, reading and writing `Addons.xml` and the client's rules for which addons load; `LuaRuntime::add_addons` / `load_addons` (replacements, `ModuleLoaded`, `OnLoad` in name order); `LuaRuntime::addons_xml`.
- `catalog`: every other library's constants and native names, generated from the client (over `generated/lua_libs.rs`, `LuaRuntime::register_catalog`; natives not built raise errors naming them), and the game's object classes with their methods (`object_classes`, `method_built`).
- `host`: event/timer dispatch; `LuaError` and the error limit; `RequestReloadUI`'s flag, `LuaRuntime::take_reload_request`, which the hosts act on by rebuilding the in-game UI.
- `ingame`: the in-game globals; those not built raise an error naming their native, and are listed in `docs/LUA_NATIVES_TODO.md`.
- `activation`: the client's 102-row activation table, which rows each unit has on (from `Creature2`, quests, taxis, loot, ...), `UnitActivationTypeChanged`, `Unit:GetActivationState`, the prompt texts (`spec/rules/interaction.md` §1), and the models that mark a unit: the overhead icon, the callout and the visuals its creature carries (`creature-presentation.md` §3.5).
- `auto_walk`: the character's walk to a unit out of reach (`world + 0x70b0`), its console variables, what ends it and the units' hit radii (`spec/rules/interaction.md` §3.4).
- `interaction`: the unit the Interact key acts on (`InteractiveUnitChanged`, `GameLib.GetInteractiveUnit`), acting on it (0x07EA, 0x0097, 0x0098, 0x00B3, 0x00E3, 0x00E4, 0x014E, 0x014F, 0x01B0, 0x0943, 0x0103), the player's interaction (world `+0x6640` / `+0x6644`) with its open and close events and 0x0237, and the 25 `Event_Cancel*` globals (`spec/rules/interaction.md`, `spec/rules/interaction-windows.md`).
- `vendor`: the vendor window: 0x090B's stock and categories, the buyback list, `Unit:GetVendorItems` and its siblings, the items' prices, and the buy, buyback, sell, sell-junk and repair requests (0x00BE, 0x00BB, 0x0166, 0x0167, 0x014C).
- `options`: the Options screen's environment, its 35 globals and the `OptionsScreen` enums over the in-game addon manager (`AddonManager`, `OptionsLink`, `OptionsRequest`; the console variables are one `ConsoleVariables` store the runtimes share).
- `profiler`: per-addon time/memory/watchdog, mirrors `GetAddonInfo`.
- `saved_data`: the addons' saved data files: `OnSave` / `OnRestore` levels, the `AddonSaveData` paths and the XML format.
- `stdlib`: the client's library set: no io/coroutine, trimmed os, bit32.
- `window`: the window bindings: `Apollo.LoadForm`, `XmlDoc`, `Apollo.BeginDragDrop` / `BeginClickStick` and the drag-drop events, the `Window` classes over `openstar-ui`, with the `CashWindow` amounts, their coins and display width and the Lua window subclasses forms name; the zone map's display modes, pan and projection.
- `zone_map`: What a `ZoneMapWindow` shows each frame (`spec/rules/zone-map-window.md`): the zone's picture, points of interest and player, or the continent's art, following the player; its label, arrow and points-of-interest setters, `GetZoneInfo`, `GetContinentInfo`, `GetAllSubZoneInfo`, `CanZoomZone` and `IsShowPlayerOn`.
- `zone_map_marks`: What scripts put on a `ZoneMapWindow` or a `MiniMapWindow`: overlay types, objects, units and regions, and the natives that remove, show, hide, highlight and find them.
- `mini_map`: What a `MiniMapWindow` shows each frame (`spec/rules/minimap-window.md`): the player, the way up, the objects and the sky's tint (`Units::set_map_scene`, from the host); its zoom, orientation and point natives, `AddQuestIndicator` and `AddPathIndicator`.
- `minimap_markers`: `Unit:GetMiniMapMarkers` and `IsVisibleOnCurrentZoneMinimap` (`spec/rules/minimap-markers.md`), and `UnitMiniMapMarkerChanged` from 0x088A and 0x08AC.
- `window_class`: the enum globals of the window classes such as `ZoneMapWindow`.

- `window_methods`: every method name of the window classes (generated): those not built are logged no-ops.
- `apollo`: the `Apollo` library (with `SetNavTextAnchor`'s anchor) and the `ApolloTimer` class.
- `color`, `ccolor`, `vector`: `ApolloColor`, `CColor` and `Vector3`.
- `pregame`: `PreGameLib`, with the license window and the credits, and `ActorLooks`, through which `CreateCharacter` reads an actor's looks (`spec/rules/character-creation.md`).
- `stage`: `PreGameLib.uScene`, the PreGame screens' 3D stage: the manager's and the actors' natives, their events, and the windows that hang from actors (`ActorFixedWindow`); the host lends it the models (`spec/rules/screen-model-stage.md`).
- `login`: the client's own login form (`LoginWindow`): its 23 native handlers, the remembered account, the one-time password's keypad and the mailed code, as `LoginRequest`s to the host.
- `realm_select`: `RealmSelectScreenLib` over 0x0761 RealmList.
- `weasel`: the client's text formatter behind `String_GetWeaselString` (`spec/rules/text-formatter.md`).
- `spell_tokens`: the game values the formatter's `$(eff=...)` / `$(spell=...)` tokens read.
- `stored`: Lua values the host keeps between calls, clear of Lua 5.1's stack cap.
- `stub`: stand-ins for native objects not modelled yet.

## The unit store

The `Unit` class works over a `Units` store. The server's unit, spell and ability messages keep it in step;
the Apollo events they raise are queued by `Units::apply` and fired by `LuaRuntime::fire_unit_events`.

- `unit`, `unit_stats`: the `Unit` class and the `Units` store, with `Unit:GetBasicStats` in `unit`.
- `unit_sync`, `cast`, `ability`, `combat_state`: keep the store in step with the messages: casts, cast bars, `CombatEvent`s, the ability list and the cast requests built from it, tagging, crowd control, threat, cooldowns with the global one the client starts itself and what a button shows of them (`shown_cooldown`), how hard the fight is for the music (`combat_difficulty`), what crowd control keeps a unit from (`cc_hold`).
- `buff`: the units' buffs from the casts' target nodes, `Unit:GetBuffs`, the `Game.Spell` class and its tooltip getters.
- `buff_window`: The `BuffContainerWindow` class: an icon window for each buff of its unit that it asks for (`openstar_ui::buff`), their tooltips, and 0x0802 on a right click.
- `unit_presence`: `UnitCreated` / `UnitDestroyed` as units register, leave, go into and out of stealth (0x08F5) or are targeted in it, and for the units known when the UI reloads.
- `world_window`: the `WorldFixedWindow`s that hang from units (nameplates): `SetUnit`, `IsOnScreen`, and their placing each frame through the host's `WorldView`.
- `dash`: the player's evade dash and knockdown break: the client's checks, 0x00DE / 0x015C and `DashCastSuccess` / `DashCastFail`.
- `ui_event`, `combat_log`: the Apollo events those messages raise (`CombatLog*`, `DamageOrHealingDone`, `SpellCastFailed`, buff and CC events).
- `ui_throttle`: the UI manager's throttled events (`UpdateInventory`, `PlayerCurrencyChanged`, `AccountCurrencyChanged`, `MoneyTradeLimitChanged`, `Group_Updated`, `PersonaUpdateCharacterStats`, `UpdateRewardProperties`), asked for with `Units::request_event` and fired by `Units::set_clock`.
- `death`: the local player's death state, its `ShowResurrectDialog` / `UpdateResurrectDialog` events and its resurrect requests.
- `gamelib`: `GameLib` over that store, and a drag's item location, `DragDropDataToItemLocation` / `ItemLocationToDragDropData`.

## Game state and libraries

- `ability_book`: `AbilityBook.GetAbilitiesList` over the Ability Book, `ActivateSpell`'s 0x017A request and `CheckSpellActivateRequirements` over `SpellLevel.tbl`, 0x0169's ability points, the AMP power from 0x01A1 / 0x01A3 and `GetEldanAugmentationData`'s AMP and category tables.
- `account_inventory`: The account's pending and bound items, `AccountItemLib.GetPendingAccountItemGroups` and `GetAccountItems`.
- `account_item`: The premium system, tier and account currencies in `AccountItemLib`.
- `achievement`: The achievements from 0x00AE / 0x00AF, their points, the category tree and parents, the recent completions, `Game.Achievement`, the tradeskill achievement trees from `TradeskillAchievementLayout.tbl` and `GetCategoryForMatchingGame`.
- `cast_check`: What an action bar button shows of its spell: the failures of the caster's states, crowd control, vitals and target, the prompt of a proc, the charges (0x0914), and the flashes.
- `action_bar`: The action bar keys and the ActionBarButtons' mouse clicks: a slot's or built-in's shortcut pressed and released, the cast check before it with the ability queue, its debounce and the 0x04DB / 0x009A requests, and the input action whose key an ActionBarButton shows.
- `action_set`: 0x019D's action sets, `ActionSetLib.GetCurrentActionSet` and `IsSlotUnlocked` over `ActionSlotPrereq.tbl`; the shortcut bars' visibility from 0x016C / 0x016B is kept in `ability`.
- `alienfx`: `AlienFxLib` with no AlienFX runtime.
- `bag_window`: The `BagWindow` class over the player's items: its cells each frame, natives, sorting, tooltips, clicks, drags and drops, what a right click does with a vendor, bank, mail, trade or wardrobe window open, the refusals of a move, and the item move, split, use, salvage, delete, satchel and bank requests (0x0182, 0x017D, 0x0943, 0x015E, 0x0149, 0x012A, 0x00B6).
- `bug_report`: The bug report categories, `GameLib.GetErrorCategories` and `GameLib.ReportBug`'s 0x0830, and the support ticket categories of `PlayerTicket_GetErrorTypeList` / `PlayerTicket_GetSubtype`.
- `callouts`: The quest and settler callout toggles.
- `challenge`: The challenges from 0x00C7 and what 0x00C6 says of them, the running one per type, `ChallengesLib.GetActiveChallengeList`, their timers, the activate, abandon and shared-challenge requests, the reward track points, the zones' and challenges' reward tracks and the `Game.Challenges` object.
- `character_flags`: 0x00FE's character flags, the duel-request and guild holomark natives.
- `character_title`: The player's titles from 0x018B / 0x018A / 0x0189, `CharacterTitle` and the `Game.CharacterTitle` object.
- `chat`: The chat manager's channels from `ChatChannel.tbl`, the `Game.ChatChannel` class, `ChatSystemLib.GetChannels` / `GetEmotes` and the slash-command routine behind `ChatSystemLib.Command` and `Apollo.ParseInput`.
- `chat_inbound`: The chat manager's server messages: received lines (0x01C8) with the ignore check and report ids, the echo of the player's own lines (0x01C2), `ChatResult` / `ChatTellFailed` (0x01D3 / 0x01D9), system lines (0x01CA / 0x01C6), and the joinable channels: joined, numbered, left, renamed by zone, flags, actions and member lists (0x01BC / 0x01BF / 0x01DA / 0x01B7 / 0x01B5 / 0x01BB / 0x01C0).
- `chat_text`: Chat text as the chat manager reads it: the input parse into text and format records, the `arMessageSegments` of `ChatMessage`, and the whitespace split slash commands use.
- `cinematic`: The scripted cinematics' `CinematicsNotify` and `StoryPanelDialog_Hide` events, the globals `Cinematics_Play` and `Cinematics_Cancel`, and `GameLib.UIStartCinematics`, `UIExitCinematics`, `WhiteOutFadeIn` and `WhiteOutFadeOut` (`spec/rules/cinematics.md` §8).
- `cluster`: The unit clusters from 0x0262 and `Unit:GetClusterUnits`.
- `collectibles`: `CollectiblesLib.GetMountList` over the tag-5 spells and the Ability Book, `GetVanityPetList` and `HasPurchasedAllStorePets` over the tag-10 ones, `PetCustomizationLib.CanCustomize`, `GetUnlockedPetFlairByType` and `GetCustomization`, the unlocked pet flair from 0x012E / 0x068D / 0x023B, and the `Game.PetCustomization` and `Game.PetFlair` objects with the 0x07ED flair requests.
- `combat_floater`: The `CombatFloater` library and the floater requests it queues.
- `datacube`: The datacube manager and `DatacubeLib`: the faction views of `Datacube.tbl` / `DatacubeVolume.tbl` and the progress from 0x00E0 / 0x00E1 / 0x00E2 (`spec/rules/lore.md` §3).
- `escape`: The world's Escape (`FUN_1404d8a90`): the focused edit box, escapable windows, the player's cast, the target, then the Options screen (`spec/rules/key-bindings.md` §6.8).
- `floater`: The text floaters being shown (`FloaterLayer`): their life, key frames, motion, collision and place on the
  screen, written into the UI's draw list. The host gives it the world through `FloaterStage`.
- `commodity_order`: The `Game.CommodityOrder` object, its tax and count cap, the owned orders from 0x064C and the 0x0093 cancel request.
- `communicator`: The communicator's messages from 0x0757 and `CommunicatorLib`, with the triggers that offer them by zone, level, reputation and quests.
- `confirm`: The `ActionConfirmButton`'s `SetActionData` and click, so far the `SaveKeyBinding`, `DeleteItem`, `SalvageItem`, `EquipItem`, `LootItem` and `WakeHereService` types.
- `content_finder`: `ContentFinderLib.GetSuggestedContent`'s PvE and PvP suggestions over `MatchingGameMap.tbl` / `MatchingGameType.tbl` and its suggested quest from the episodes, the `Game.MatchMakingEntry` object with `GetInfo`, and `MatchMakingEntry.is`.
- `contracts`: `ContractsLib`'s contract limit from reward property 37, its per-type contract lists and the contract-board check.
- `costume`: `CostumesLib`'s active slot, slot count and maximum, `SetCostumeIndex` with its 0x0256 request and cooldown, and the Holo-Wardrobe's unlocked items from 0x025A / 0x0259 / 0x0258.
- `costume_window`: The `CostumeWindow` methods over `openstar_ui`'s `CostumeData`: which model a window shows, its own items, dyes and attachments, camera, mask, sequence, spin and zoom (`spec/rules/costume-window.md`).
- `movie_window`: The `BinkWindow` methods over `openstar_ui`'s `MovieData`: the movie a window plays, its audio tracks, overlay, mask, looping and holding, and `Play`, `Pause`, `Resume`, `IsPlaying`, `Finish` (`spec/rules/movies.md`).
- `crafting`: `CraftingLib` over the universal schematics' materials, the tradeskill talents with their pick and reset requests (0x084E / 0x0858), the station checks, the professions, schematics and schematic lists, current craft, power cores, circuit board crafting groups and the additive and catalyst lists.
- `credd`: `CREDDExchangeLib.RequestExchangeInfo`'s 0x0269, `GetCREDDHistory`'s 0x03E7 and `CancelOrder`'s 0x0267 requests and the `Game.CREDDExchangeOrder` object.
- `csi`: the client-side interactions (`castMethod` 5) and `CSIsLib`: opening, cancelling, 0x0805 and the events; `csi/game.rs` what each kind does (`spec/rules/client-side-interactions.md`).
- `customer_survey`: The pending customer surveys from 0x033E, `CustomerSurveyLib.GetPending` / `GetPendingCount` and the `Game.CustomerSurvey` object.
- `cvars`: The client's console variables, their types, defaults and settings layers, and the settings `.ini` files' format (the table is generated by `python tools/gen_cvar_defaults.py`).
- `daily_login`: 0x096E's daily login counters `DailyLoginUpdate`, `AccountItemLib.GetDailyLoginRewardsAvailable` / `GetDailyLoginRewards`, `GetLoginDays` and `GetPremiumLockboxKeyInfo`.
- `decor`: The `Game.Decor` object and the decor previews, which find no plot.
- `dialog`: The `DialogSys` library over the NPC and communicator dialog, its quest accept, retry and complete requests, which 0x0358 DialogEnd ends.
- `disposition`: `Unit:GetDispositionTo` from threat, groups and factions and `Unit:IsPvpFlagged`.
- `duel`: The local player's duel, its events and requests.
- `dye`: `GameLib.GetKnownDyes` over the type-1 generic unlocks and `GetDyeCost`.
- `entitlement`: The account's and the character's entitlements from 0x0968 / 0x0973 / 0x0918 and `AccountItemLib.GetEntitlementCount`.
- `friendship`: The character friends, ignores, rivals and friend invites from 0x03BE / 0x03B5 / 0x03C3 / 0x03CB / 0x03CA / 0x03BA / 0x03BB, `FriendshipLib.GetList` / `GetById` / `GetInviteList` / `GetInviteById` / `IsLoaded` / `IsLocked`, the account friends and invites from 0x03A3 / 0x03B0 / 0x039F / 0x03A0 with `GetAccountById` / `GetAccountInviteById`, the `AddByName` / `Remove` / `RespondToInvite` requests, and the note, type, lock, account-invite, display-name, private-note and residence setters.
- `galactic_archive`: The Galactic Archive's articles from 0x0104 / 0x0102, `GalacticArchiveArticle.GetArticles` and the article and entry objects.
- `game_command`: The game commands of `GameLib.GetGameCommand`.
- `game_exit`: The exit manager's logout countdown from 0x0092, `GameLib.GetGameExitInfo`, and `Camp`, `CancelExit`, `ConfirmCamp` and `ExitNow` with 0x00BF / 0x00C0.
- `gc_bar`: The world's 36 built-in shortcuts (`GCBar`) an `ActionBarButton` can show.
- `generic_error`: The `GenericError` event of 0x0106, 0x0110 and 0x056A and of the client's own refusals, with the two code-to-text tables (`Units::generic_error`, `Units::item_error`).
- `generic_unlock`: The generic unlocks from 0x0981..0x0985, `GameLib.GetUnlocksForType` and `GameLib.ConfirmPartialUnlock` with its 0x0400 request.
- `group`: The primary and secondary groups and `GroupLib`'s getters and member tables.
- `guild`: The guild list from 0x0497 / 0x0493 / 0x0495, the pending guild invite from 0x0491, `GuildLib.GetGuilds`, `GetPermissions`, `GetCreateCost`, the `Create` / `Accept` / `Decline` requests and the `Game.Guild` object.
- `hazard`: The active hazards from 0x010A / 0x0109 / 0x010B, `HazardsLib.GetHazardActiveList` and `GetHazardDisplayString`.
- `housing`: `HousingLib`'s edit and control modes (`SetControlMode` included), dye options, `GetResidence`, `RefreshUI`, `RequestVendorList` and `GetPlot` with no plot, `IsHousingWorld`, `IsOnMyResidence`, `IsOnMyCommunity`, 0x010E's owned residence, the random residence and community lists from 0x0527 / 0x0526 with their visits, the neighbor visit, evict and invite-answer requests, the neighbor inviter from 0x0514, the community's rank checks, plot reservation and visit, `RequestTakeMeHome`, the mannequin poses, the decor catalog, the plug vendor list from 0x0508 and `AddItemToCrate`'s 0x04E7.
- `incident_report`: The `Game.IncidentReport` object, the two last targeted players and the natives that prepare a report from a target, a name, a chat line, a friend, group, guild or neighbor invite or a trade.
- `innate`: The class innate abilities, `GameLib.GetClassInnateAbilitySpells` and the current innate index with its 0x016F request.
- `input_dispatch`: The input manager's dispatch from a key or button through the bindings to the input actions going down and up, and the Apollo events the world's listener fires for them.
- `interface`: The hidden-interface flag of ToggleInterface and `GameLib.ShowUI`.
- `item_slot_window`: The `ItemSlotWindow` class over the player's equipped items: its item each frame, natives, clicks, drags and drops, over `bag_window`'s moves (0x0182).
- `item_tooltip`: The items' tooltip data, `GetDetailedInfo`, `GetRuneSlots` and the trade and salvage checks.
- `item`: The `Item` library and `Game.ItemData` class; the local player's items, `Unit:GetInventoryItems` / `GetEquippedItems`, the containers' active slots, `GameLib.GetTotalInventorySlots` and `GameLib.DoAnyItemsBeginQuest`.
- `keybinding`: The input map's key bindings, `GameLib.GetKeyBinding`, the current keyset and the server's keysets from 0x056F laid over the base map, with their 0x0570 / 0x0571 requests, the rebinds saved and sent back as 0x056F, `IsKeyBindable`, `GetInputActionCategories` and `PauseGameActionInput`.
- `leaderboard`: The PvP leaderboards from 0x057A, their 0x0799 requests and `LeaderboardLib.GetLeaderboard` / `GetNextUpdate`.
- `level_up`: The level-up unlocks, `GameLib.GetLevelUpUnlock`, `GameLib.GetPendingLevelUpUnlocks`, the class abilities of `SpellLevel.tbl` among them, and the viewed set.
- `live_event`: `LiveEvent.tbl`, the live events running for the active public events of 0x0700, `LiveEventsLib.GetBonusLiveEventList` with `BonusEventsChanged`, and the `Game.LiveEvent` object.
- `loot`: The loot drops, roll set and master-loot map from 0x07F2 / 0x08A2 / 0x08A3, `GameLib.GetLootRolls`, `GameLib.CanVacuum`, `GameLib.IsNeedRollAllowed`, `GameLib.GetMasterLoot`, the roll choices of `RollOnLoot` / `PassOnLoot`, `AssignMasterLoot`'s 0x00B5, the loot units (their fountain, `burst_loot`, and their end), walking over them (0x014F) and the vacuum (`CanVacuum`, 0x01AD), the roll, loot-taken and bind-check events, and `ChannelUpdate_Loot`.
- `macros`: The player's macros, `MacrosLib.GetMacrosList` / `GetMacro`, `CreateMacro`, `SetMacroData`, `DeleteMacro`, `DoMacro` through the chat commands and `GetMacroIconList` over the `IconSprites` skill folders.
- `mail`: The mail inbox from 0x05A3 / 0x05A7, `MailSystemLib.GetInbox` / `IsThereUnreadMail`, its mark-read, take-all and delete requests (0x0122 / 0x0125 / 0x011E), `GetItemFromInventoryId` and the `Game.MailSystem` object.
- `map_zone`: The map zone under the player, `GameLib.GetCurrentZoneMap`, `GameLib.GetZoneMap`, `GameLib.IsTutorialZone`, `GameLib.IsInLocation` and the zones' explored hexes from 0x01B4 with `GameLib.GetZoneExplorationPercent`.
- `marketplace`: `MarketplaceLib`'s commodity and auctionable browse trees and searches, its auction and order limits, the auction deposit, `GetItemProperties`, and its 0x03ED / 0x03EC / 0x03E6 / 0x07DC requests.
- `matching`: The current match, the matchmaking queues and pending game, `MatchingGameLib`'s getters, `MatchMakingLib.IsQueuedForMatching` and `MatchMakingLib.Queue` / `QueueAsGroup` with their 0x05EF / 0x05F3 / 0x05F8 / 0x05F9 requests over the per-`MatchType` capability table.
- `money`: The `Money` library and `Game.Money` class; the local player's wallet.
- `path_episode`: The local player's path episodes and the missions' updates (0x06BB), `PlayerPathLib.GetCurrentEpisode` / `GetEpisodes` and the `Game.PathEpisode` / `Game.PathMission` objects with a mission's subtype, completed and needed counts and map regions.
- `path`, `settler_hub`: The local player's paths, their level caps and `PathLevel.tbl` / `PathReward.tbl` level rewards, the Scientist's scanbot from 0x0669, its unlocked profiles and the 0x068C scanner name, the Settler hubs' avenue totals from 0x08B7 and the infrastructures from 0x0674, and `PlayerPathLib`.
- `pet`: The player's pets from 0x0068 / 0x077F, the pet bars' shortcuts from 0x016C / 0x016B, `GameLib.GetPlayerPets`, `GetPetDismissCommand` and `SummonVanityPet`.
- `player_info`: The level caps, teleport spells, base faction and class names of `GameLib`.
- `preference`: `GameLib.SetSharedChallengePreference`'s 0x012B request.
- `prerequisite`: `Prerequisite.tbl` and the checker: a rule per condition type, on units, quests, spells, items, challenges, path missions, public events and more (`spec/rules/prerequisites.md` §2 lists those built, those only a server can tell and those not built).
- `primal_matrix`: The Primal Matrix's node store from `PrimalMatrixNode.tbl` / `PrimalMatrixReward.tbl`, 0x06DF's saved ranks and `MatrixWindow`'s `GetStarterNode`, allocation counts and `GetAllRewards`; the nodes and sectors it fills each matrix window with, and the windows' `Revert`, `GetZoom` / `SetZoom` / `ResetZoom`, `GetPan` / `SetPan`, `GetTotalPendingCosts`, `HasPendingChanges`, `SetNodeButtonTemplate`, `GetMousePointToHexCoord`, `GetNodeAtHexCoord`, `HighlightRewardNodes` and `AttachWindowToNode`.
- `privilege`: 0x0971's privilege restrictions and `GameLib.IsPrivilegeRestricted`.
- `public_event`: The joined public events, `PublicEvent.GetActiveEvents`, the public event votes from 0x06F1 / 0x06FE / 0x06FF / 0x06FD with `PublicEvent.GetActiveVote` / `CanVote` / `CastVote`'s 0x06EE, the zone's active events from 0x0700 and `PublicEventsLib.GetActivePublicEventList`.
- `pvp_rating`: The personal PvP ratings from 0x0140 / 0x05ED with `PvpRatingUpdated` and `MatchMakingLib.GetPvpRatingByType` with its `PvPRatingFloor.tbl` floor.
- `quest_direction`: The quest direction manager: where a quest direction points the map and the hint arrow (`spec/rules/quests.md` §11).
- `quest_target`: The units that quests and public events are after: the `TargetGroup.tbl` test, and the activation rows that mark them or let the player talk to them (`spec/rules/quests.md` §2.4, `public-events.md` §5.1).
- `quest_log`: The local player's quest log from 0x035F / 0x035C / 0x0361 / 0x012C with its timers and where each quest leads (`Units::quest_location`), the episodes derived from it, `QuestLib.GetTrackedEpisodes`, `QuestLib.IsInitialized`, the PvP quest count and `QuestLib.AbandonAllPvPQuests` and `Quest:Abandon` with their 0x035A requests, the communicator's callbacks (`Units::quest_callbacks`) with 0x035E, the quest hint arrow, the known quest categories (`QuestLib.GetKnownCategories`, `Game.QuestCategory`) the `Game.Episode` object and its `Game.QuestHub`.
- `quest`: The `Quest` library and its constants, and the `Game.Quest` methods, sharing (0x045F / 0x045E) among them.
- `recall`: The default recall command and the bind point.
- `relationship`: `GameLib.SearchRelationshipStatusByCharacterName` over the friends, neighbors and group.
- `repair`: `GameLib.CanRepairAll` / `GetRepairAllCost` over the items' durability and base value.
- `reputation`: `GameLib.GetReputationLevels`' names and fixed thresholds, the player's reputations from 0x025E / 0x01A5 with their events and `GameLib.GetReputationInfo`.
- `resource_conversion`: The resource conversions of `ResourceConversion.tbl` / `ResourceConversionGroup.tbl` and `MatrixWindow:GetResourceConversions`.
- `reward_property`: 0x092C's reward properties and their modifiers, the static per-tier ones from `RewardPropertyPremiumModifier.tbl`, `GameLib.GetOmnibitsBonusInfo`, `HasXPBonus` and `GetXpBonusData`.
- `reward_rotation`: The reward rotations from 0x07CA and their grants from 0x07C7 / 0x07C8 / 0x07C9 / 0x07CB, `GameLib.GetRewardRotation` / `GetRewardRotations`, and `GameLib.RequestRewardUpdate` with its per-type send limit.
- `reward_track`: The reward tracks from 0x07D3 / 0x07CD / 0x07D5, the active track per type, the track and reward templates, `RewardTrackLib.GetActiveRewardTracks` / `GetActiveRewardTrackByType` and the `Game.RewardTrack` object with `GetAllRewards`, its texts, sprites, parent and children.
- `runecrafting`: The rune schematics, levels, sets and element masks with the runecrafting lists, filters and property ids, and the items' rune slots (layout and socketed runes from 0x056B / 0x056D, kept in `item`) with `GetItemsWithRuneSlots`, `GetValidRuneItems`, `GetEngravingInfo` and `InstallRuneIntoSlot`'s 0x085B.
- `shortcut`: The mount and potion shortcuts.
- `soldier_event`: The Soldier holdouts' statuses from 0x067B / 0x0679 / 0x067C / 0x0678 / 0x067A / 0x0680 / 0x0681, the active set behind a holdout mission's state and the `Game.SoldierEvent` object.
- `sound`: The `Sound` library's play requests, which the window client plays (`crates/client/src/sound.rs`).
- `spell_lib`: The `Spell` library and its enums.
- `spell_threshold`: The player's tap, hold and charge-and-release spell stages, their events and `GameLib.GetSpellThresholdTimePrcntDone`.
- `storefront`: The store-link check, the catalog's header and ready flag from 0x0987..0x098A and the (empty) store banners in `StorefrontLib`.
- `store_ui`: The in-game store's own environment beside the in-game one: its state and requests (`StoreRequest`), which events reach it, its globals and its longer `StorefrontLib` and `AccountItemLib`, asking for the catalog (0x082D) and the purchase history (0x082E).
- `target_marker`: `TargetMarker.tbl`, `GameLib.GetAvailableTargetMarkers`, `GetTargetMarkerIcon` and `ClearAllTargetMarkers` with its 0x0432 requests.
- `targeting`: The player's targeting: `SetTarget`, the unit under the mouse, the input context bits and the targeting input actions (`spec/rules/key-bindings.md` §6.10).
- `taxi`: `TaxiNode.tbl` and `GameLib.GetRapidTransportDestinationsForWorld` with its prices, `GetTaxisForWorld` over the unlocked taxi nodes from 0x0188 / 0x0186 / 0x0187 and `GetNearestRapidTransportNodeForWorldLocation`.
- `tooltip`: The `Tooltip` library's placeholder form natives.
- `tradeskill`: The static tradeskill database, the professions from 0x0856..0x0861, the current craft from 0x0854 / 0x0853 and the supply satchel from 0x025E / 0x0199.
- `trading`: `PathMission` and `P2PTrading` over the player-to-player trade from 0x0193 / 0x018E / 0x0195 / 0x0196 / 0x0198: both sides, commit flags, items and money, and the initiate, accept, add, remove, money and commit requests.
- `hint_arrow`: the arrow that leads to a quest's next place or the nav point, moved on each frame, `HintArrowDistanceUpdate` (`spec/rules/quests.md` §4.3).
- `tutorial`: raising a tutorial (0x0179, `Event_ShowTutorial` and the client's own for quests and calls), `ShowTutorial`, the viewed and pending sets and `Tutorials.xml` (`spec/rules/tutorials.md`); `TutorialLayout.tbl`, `GameLib.GetTutorialLayouts`, `GameLib.GetPendingTutorials`, the tutorials of `Tutorial.tbl` / `TutorialPage.tbl` with `GameLib.GetAllTutorials` / `GetTutorial`, the tutorial visibility flags, the tutorial sound and `TutorialAnchor.tbl` with `GameLib.GetTutorialAnchorInfo`.
- `unit_identity`: A unit's name, race, class and sex.
- `unit_lib`: The `Unit` library and its enums.
- `unit_property`: `Unit:GetUnitProperty` over `UnitProperty2.tbl`.
- `unit_tooltip`: The `Unit` methods the unit tooltip reads, with the instance portals' and harvestables' rows.
- `user_text`: the text types' rules behind `GameLib.GetTextTypeMaxLength`, `GameLib.IsTextValid`, their PreGame twins and the character name checks.
- `vehicle`: Riders, vehicle seats, `GameLib.GetPlayerTaxiUnit` / `GetPlayerMountUnit` / `GetPlayerVehicleUnit` / `GetPlayerGenericVehicleUnit`, `Unit:IsMounted`, `Unit:IsInVehicle`, `GameLib.Disembark` / `CanDisembarkVehicle` (0x01AF), and the use of a thing held back until the player is off its mount.
- `wall_clock`: `GameLib.GetLocalTime` / `GetServerTime` over a host `WallClock` and 0x0117's server time offset and the `Time` object.
- `word_filter`: The profanity list of `WordFilter.tbl` and the search over received chat lines (`spec/rules/word-filter.md`).
- `world_state`: 0x00F1's world settings, 0x0845's time of day (`Units::time_of_day`, `GameLib.GetWorldTimeOfDay`), 0x025E's realm PvP flag (`GameLib.IsPvpServer`), 0x01B2's prime levels (`GameLib.GetPrimeLevelAchieved` / `GetPrimeLevelsAchieved`), the instance portal dialog from 0x0164 with `SetInstanceSettings`, `ResetSingleInstance` and `OnClosedInstanceSettings` (0x0163 / 0x0153 / 0x00D2) and the reset results from 0x0155 / 0x0154, the current world's `GetWorldMaxPrimeLevel` and `GetWorldHeroismMenaceLevel`, the pending-removal warning, the nav point flag and the city directions of `CityDirection.tbl` with `MarkCityDirection`, and `OpenFortunes` with no Fortunes screen.
- `xp`: The player's XP, rest XP and Elder Points and the `GetXp` globals.
- `zone_completion`: The zone completion manager's per-zone counters, `GameLib.GetWorldCompletionPercent` and `GameLib.GetZoneCompletion`.
- `zone`: The player's zone, `GetCurrentZoneName`, `GameLib.GetCurrentZoneId`, `GameLib.GetCurrentZonePvpRules`, `GameLib.GetPvpFlagInfo` and its unflag countdown, `GameLib.TogglePvpFlags`, and `SubZoneChanged`.
