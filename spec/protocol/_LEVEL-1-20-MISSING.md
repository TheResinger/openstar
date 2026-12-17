# Level 1-20 Missing Protocol Opcodes (Clean-Room Survey & Encounter Order)

Derived 2026-11-18.

## 1. Scope & Methodology

At the time of this survey, 485 opcodes already had `protocol/0xXXXX-*.md` specifications and **413 opcodes** had no per-opcode spec file. Every one of the 413 missing opcodes was resolved against:
- `WildStar64.exe` message registry `FUN_14006c290` / `FUN_1400a8190` and base transport registration `FUN_140333850`;
- all S2C dispatchers: login `FUN_1400370d0`, realm select `FUN_140045a70`, character select `FUN_140020ea0`, shared pregame/world `FUN_140014f10` -> `FUN_140452670` / `FUN_140003fb0` / `FUN_14044b630`, and the world jump table in `FUN_1403ec6a0`;
- all C2S send wrappers: pregame `FUN_140332580` / `FUN_140332920` (`0x0244`), world `FUN_1403f4900` (`0x038C` selector 3), `FUN_1403f4740` (`0x038C` selector 11), `FUN_140016010` (`0x038C` selector 11), and `FUN_1400161d0` (`0x038C` selector 19);
- client data tables `LevelUpUnlock.tbl`, `LevelUpUnlockType.tbl`, `MatchingGameType.tbl`, `MatchingGameMap.tbl`, and `en-US.bin`.

### Partition Summary (413 unique opcodes)

| Category | Count | Disposition |
|---|---:|---|
| Base transport, unregistered, or zero-dispatcher S2C | 13 | Documented in Section 2 below (`0x0000`-`0x0002` already in `_TRANSPORT-PING.md`; 5 unregistered; 5 unhandled S2C) |
| **Strictly post-Level-20, rated endgame, or PTR-only** | **17** | **Derived** (Section 3 below; `protocol/0x*.md`) |
| **Level 1-20 Batch 1** (Pregame, Login Unlocks, World Entry, Telemetry, L1 Unit/Combat/Loot/Slash/Support) | **62** | **Derived** (`protocol/0x*.md`) |
| **Level 1-20 Batch 2** (L1-5 Quests, Map, Achievements, Lore/Archive, Hazards, Titles, Path, Challenges, Public Events) | **58** | **Derived** (`protocol/0x*.md`) |
| **Level 1-20 Batch 3** (L1-14 Pets, Collectibles/Flair, Costumes/Dyes, Inspect/Repair, Reward Tracks, Fortunes, Runecrafting) | **46** | **Derived** (`protocol/0x*.md`) |
| **Level 1-20 Batch 4** (L1-10 Chat Channels, ICComm, `/who`, Character Friends & Account Friends) | **66** | **Derived** (`protocol/0x*.md`) |
| **Level 1-20 Batch 5** (L2-20 Groups, Master Loot, P2P Trade, Duels, PvP Flag, L6+ Battlegrounds/Matchmaking, L6-20 Instances) | **79** | **Derived** (`protocol/0x*.md`) |
| **Level 1-20 Batch 6** (L12-20 Capital City: Circles, Guilds, Guild Bank, Housing Community, Commodities, Auctions, CREDD) | **72** | **Derived** (`protocol/0x*.md`) |
| **Total** | **413** | Complete disjoint partition verified (`0` unassigned) |

### Level 1-20 Unlock Milestones (`LevelUpUnlock.tbl` & `MatchingGameType.tbl`)

- **Pregame & World Entry (Level 1)**: Realm list (`0x07A4`), pregame keepalive (`0x0241`), realm transfer check (`0x03EE`), Steam session ticket (`0x0823`), generic unlocks (`0x0981`-`0x0985`, `0x0400`), name cache (`0x0597`, `0x0599`), movement send cadence (`0x0070`), keybindings (`0x056F`-`0x0571`), client options (`0x012B`, `0x0248`, `0x0249`), automatic telemetry (`0x023C`-`0x0240`). [code]
- **Tutorial & Arrival Zone (Levels 1-5)**: Core unit appearance/state/audio, class innate (`0x016F`), casts, corpse loot (`0x014E`), revive (`0x015B`, `0x00E4`), level-up ding broadcast (`0x07A5`), slash commands (`/c`, `/suggest`, `/resetinstances`, `/played`, `/roll`), surveys/tickets, quests, story panels, map pings, achievements, Galactic Archive, hazards, titles, Path missions, challenges, public events, chat, friends, party grouping, P2P trade, and duels. [code][table]
- **Level 6**: First PvP Battleground (`MatchingGameType` ID `20` Walatiki Temple, `minLevel = 6`) and first Shiphand/Expedition (`MatchingGameType` ID `58` Infestation, `minLevel = 6`). [table]
- **Level 10**: Training Dungeon (`MatchingGameType` ID `57` Protogames Academy, `minLevel = 10`), Expeditions (`ID 70, 71`), Holo-Wardrobe slots, and Runecrafting introduction. [table]
- **Levels 12-14**: Capital city arrival (Thayd / Illium), Player Housing & Communities, Guilds & Circles, Guild Bank, Commodities Exchange, Item Auction House, and CREDD Exchange. [table]
- **Level 15**: Adventures (`LevelUpUnlock` `GroupFinder_Adventures` = L15; Hycrest / Riot in the Void). [table]
- **Level 20**: Classic Dungeons (`MatchingGameType` ID `7` Stormtalon's Lair & Ruins of Kel Voreth, `minLevel = 20`). [table]

---

## 2. Base Transport, Unregistered, and Unhandled S2C Opcodes (13)

| Opcode | Dir | Client Function | Binary Finding |
|---|---|---|---|
| `0x0000` | both | `FUN_140333850` | Base transport ping/pong/noop; already specified in [_TRANSPORT-PING.md](_TRANSPORT-PING.md) [code] |
| `0x0001` | both | `FUN_140333850` | Base transport ping/pong/noop; already specified in [_TRANSPORT-PING.md](_TRANSPORT-PING.md) [code] |
| `0x0002` | both | `FUN_140333850` | Base transport ping/pong/noop; already specified in [_TRANSPORT-PING.md](_TRANSPORT-PING.md) [code] |
| `0x03B6` | C2S | `(unregistered)` | Not registered in `WildStar64.exe` message registry `FUN_14006c290` / `FUN_1400a8190`; zero code xrefs [code] |
| `0x08D8` | S2C | `(unregistered)` | Not registered in `WildStar64.exe` message registry `FUN_14006c290`; zero code xrefs [code] |
| `0x08D9` | S2C | `(unregistered)` | Not registered in `WildStar64.exe` message registry `FUN_14006c290`; zero code xrefs [code] |
| `0x08DA` | S2C | `(unregistered)` | Not registered in `WildStar64.exe` message registry `FUN_14006c290`; zero code xrefs [code] |
| `0x0957` | C2S | `(unregistered)` | Not registered in `WildStar64.exe` message registry `FUN_14006c290`; zero code xrefs [code] |
| `0x016E` | S2C | `read FUN_14007ab50` | Registered in `FUN_14006c290`, but zero cases in `FUN_1403ec6a0`, `FUN_140014f10`, `FUN_140003fb0`, `FUN_140452670`, `FUN_14044b630`, or pregame handlers (`InsGrep` verified) [code] |
| `0x05B0` | S2C | `read FUN_1400a3c10` | Registered in `FUN_14006c290`, zero dispatchers in `WildStar64.exe` (`InsGrep` verified) [code] |
| `0x07E4` | S2C | `read FUN_1400a2bf0` | Registered in `FUN_14006c290`, zero dispatchers in `WildStar64.exe` (`InsGrep` verified) [code] |
| `0x0845` | S2C | `read FUN_14007d8e0` | Registered in `FUN_14006c290`, zero dispatchers in `WildStar64.exe` (`InsGrep` verified) [code] |
| `0x0881` | S2C | `read FUN_140097f00` | Registered in `FUN_14006c290`, zero dispatchers in `WildStar64.exe` (`InsGrep` verified) [code] |

---

## 3. Post-Level-20, Endgame, and PTR-Only Opcodes (17, derived)

| Opcode | Dir | Client Handler / Sender | Spec & Binary Evidence |
|---|---|---|---|
| `0x00EE` | S2C | `FUN_1403c9180` (`1403eca4f`) | [0x00EE-ElderPointsLimitReached.md](0x00EE-ElderPointsLimitReached.md) — fires `ElderPointsLimitReached` & `CombatLogElderPointsLimitReached`; Level 50 Elder Points cap [code][lua] |
| `0x01A4` | S2C | `FUN_1403c9070` (`1403eca3d`) | [0x01A4-ElderPointsGained.md](0x01A4-ElderPointsGained.md) — updates `world+0x168c`/`+0x1690` & fires `ElderPointsGained`; Level 50 Elder Gems [code][lua] |
| `0x06DF` | S2C | `FUN_1404d6af0` (`1403f0fb0`) | [0x06DF-PrimalMatrixStateUpdate.md](0x06DF-PrimalMatrixStateUpdate.md) — syncs `PrimalMatrixNode.tbl` allocations & `world+0x6e68` AMP power; fires `PrimalMatrixUpdated` [code][table][lua] |
| `0x0951` | S2C | `FUN_14057d0f0` (`1403f0183`) | [0x0951-WarPartyBossTokensUpdate.md](0x0951-WarPartyBossTokensUpdate.md) — replaces Warparty boss token list (`guild+0x288`); fires `WarPartyBossTokensUpdated` [code][table][lua] |
| `0x0954` | S2C | `FUN_14042ff50` (`1403f01e6`) | [0x0954-WarPartyMatchResults.md](0x0954-WarPartyMatchResults.md) — post-match Warplot team summary (`WarPartyTeamMatchResult[2]`); fires `WarPartyMatchResults` [code][lua] |
| `0x0956` | C2S | `FUN_14057ef20` (sel 3) | [0x0956-WarPartyListBossTokensRequest.md](0x0956-WarPartyListBossTokensRequest.md) — `Game.Guild:ListBossTokens` (`WarParty`, answered by `0x0951`) [code][lua] |
| `0x0719` | C2S | `FUN_14063d040` (sel 11) | [0x0719-RaidInfoRequest.md](0x0719-RaidInfoRequest.md) — `/raidinfo` (`LocalizedText` `0x6b2b1`, answered by `0x071A`) [code][table] |
| `0x071A` | S2C | `FUN_1406042b0` (`1403eee79`) | [0x071A-RaidInfoResponse.md](0x071A-RaidInfoResponse.md) — `RaidLockoutEntry[]` raid lockouts; fires `RaidInfoResponse` (`GroupDisplay.lua`) [code][table][lua] |
| `0x0252` | S2C | `FUN_14048a460` (`1403f10f7`) | [0x0252-ContractGoodQualityChanged.md](0x0252-ContractGoodQualityChanged.md) — updates active `Good`-tier PvP/PvE contract IDs (`DAT_140c65930+0x120`); fires `ContractGoodQualityChanged` [code][lua] |
| `0x013C` | S2C | `FUN_1405c0040` (`1403edf73`) | [0x013C-PveRatingUpdate.md](0x013C-PveRatingUpdate.md) — `PveRatingEntry[]` Prime PvE personal bests (`tOwnBestEntry`); fires `PveRatingUpdated` [code][table][lua] |
| `0x0140` | S2C | `FUN_1405c0420` (`1403edf89`) | [0x0140-PvpRatingSnapshot.md](0x0140-PvpRatingSnapshot.md) — `PvpRatingEntry[]` multi-season PvP ratings (`GetPvpRatingByType`); fires `PvpRatingUpdated` [code][table][lua] |
| `0x05ED` | S2C | `FUN_1405c11c0` (`1403efaf8`) | [0x05ED-PvpRatingUpdate.md](0x05ED-PvpRatingUpdate.md) — live active-season PvP rating & W/L/D update; fires `PvpRatingUpdated` [code][table][lua] |
| `0x0579` | S2C | `FUN_1404d3cd0` (`1403f12a4`) | [0x0579-PveLeaderboardData.md](0x0579-PveLeaderboardData.md) — `PveLeaderboardEntry[]` Prime leaderboard snapshot; fires `LeaderboardUpdate` [code][table][lua] |
| `0x057A` | S2C | `FUN_1404d3c50` (`1403f1298`) | [0x057A-PvpLeaderboardData.md](0x057A-PvpLeaderboardData.md) — `PvpLeaderboardEntry[]` PvP leaderboard snapshot; fires `LeaderboardUpdate` [code][table][lua] |
| `0x0799` | C2S | `FUN_1404d3b40` (sel 11) | [0x0799-PvpLeaderboardRequest.md](0x0799-PvpLeaderboardRequest.md) — `LeaderboardLib.GetLeaderboard` PvP query (`0..6`, answered by `0x057A`) [code][lua] |
| `0x079A` | C2S | `FUN_1404d3b40` (sel 11) | [0x079A-PveLeaderboardRequest.md](0x079A-PveLeaderboardRequest.md) — `LeaderboardLib.GetLeaderboard` Prime PvE query (`7..9`, answered by `0x0579`) [code][table][lua] |
| `0x06E8` | C2S | `FUN_140707d80` / `FUN_14063f540` (sel 3) | [0x06E8-InitiatePTRCharacterCopyInWorld.md](0x06E8-InitiatePTRCharacterCopyInWorld.md) — `GameLib.InitiatePTRCharacterCopy` & `/ptrcopy` (`LocalizedText` `0xa71d0`); PTR-only [code][table][lua] |

---

## 4. Level 1-20 Opcodes in Chronological Player-Encounter Order (383)

### 4.1 Batch 1 (62 opcodes, derived)

| # | Opcode | Dir | Stage | Spec & Binary Evidence |
|---:|---|---|---|---|
| 1 | `0x07A4` | C2S | Stage 0: Realm Select | [0x07A4-RealmListRefreshRequest.md](0x07A4-RealmListRefreshRequest.md) — sent in `0x0244` when opening `RealmSelect` (`FUN_140045760`) [code] |
| 2 | `0x0241` | C2S | Stage 0: Pregame Keepalive | [0x0241-PregameKeepAlive.md](0x0241-PregameKeepAlive.md) — periodic 60 s pregame idle/keepalive pulse in `0x0244` (`FUN_140047e50`) [code] |
| 3 | `0x03EE` | C2S | Stage 0: Character Select | [0x03EE-GetRealmTransferDestinationsRequest.md](0x03EE-GetRealmTransferDestinationsRequest.md) — `CharacterScreenLib.GetRealmTransferDestinations` (`FUN_140027c60`) [code][lua] |
| 4 | `0x0823` | C2S | Stage 0/1: Account Auth | [0x0823-SteamAuthSessionTicket.md](0x0823-SteamAuthSessionTicket.md) — Steam `GetAuthSessionTicket` hex payload on `0x0968` (`FUN_140055a40`, sel 19) [code] |
| 5 | `0x0981` | S2C | Stage 1: Login Unlocks | [0x0981-CharacterGenericUnlockList.md](0x0981-CharacterGenericUnlockList.md) — character-scope `GenericUnlockEntry.tbl` ID list (`FUN_140452d90`) [code] |
| 6 | `0x0982` | S2C | Stage 1: Login Unlocks | [0x0982-CharacterGenericUnlockAdded.md](0x0982-CharacterGenericUnlockAdded.md) — single character-scope `GenericUnlockEntry.tbl` unlock (`FUN_140452670`) [code] |
| 7 | `0x0983` | S2C | Stage 1: Login Unlocks | [0x0983-AccountGenericUnlockAdded.md](0x0983-AccountGenericUnlockAdded.md) — incremental account-scope `GenericUnlockEntry.tbl` ID list (`FUN_140453040`) [code] |
| 8 | `0x0984` | S2C | Stage 1: Login Unlocks | [0x0984-AccountGenericUnlockSnapshot.md](0x0984-AccountGenericUnlockSnapshot.md) — full account-scope `GenericUnlockEntry.tbl` snapshot (`FUN_140452e40`) [code] |
| 9 | `0x0985` | S2C | Stage 1: Login Unlocks | [0x0985-GenericUnlockResult.md](0x0985-GenericUnlockResult.md) — 3-bit unlock floater result (`FUN_140452a30`) [code][table] |
| 10 | `0x0400` | C2S | Stage 1: Login Unlocks | [0x0400-ConfirmPartialUnlockRequest.md](0x0400-ConfirmPartialUnlockRequest.md) — `GameLib.ConfirmPartialUnlock` (`ItemLocation`, `FUN_1404528b0`, sel 3) [code][lua] |
| 11 | `0x0597` | C2S | Stage 1: World Entry | [0x0597-CharacterNameLookupRequest.md](0x0597-CharacterNameLookupRequest.md) — character name cache query flushed on `0x00F2` (`FUN_1403f82f0`, sel 11) [code] |
| 12 | `0x0599` | S2C | Stage 1: World Entry | [0x0599-CharacterNameLookupResponse.md](0x0599-CharacterNameLookupResponse.md) — character name lookup result (`FUN_1403f3d30`) [code] |
| 13 | `0x0070` | S2C | Stage 1: World Entry | [0x0070-MovementSendIntervalUpdate.md](0x0070-MovementSendIntervalUpdate.md) — sets C2S movement send cadence `25..1000` ms (`FUN_1403d1e10`) [code] |
| 14 | `0x056F` | both | Stage 1: Keybindings | [0x056F-KeyBindingSetData.md](0x056F-KeyBindingSetData.md) — server-stored account/character keybindings (`FUN_1404d7090` / `FUN_1404db030`) [code] |
| 15 | `0x0570` | C2S | Stage 1: Keybindings | [0x0570-KeyBindingSetRequest.md](0x0570-KeyBindingSetRequest.md) — requests uncached keybinding set (`FUN_1404d7330`, sel 3) [code] |
| 16 | `0x0571` | C2S | Stage 1: Keybindings | [0x0571-SetCurrentInputKeySet.md](0x0571-SetCurrentInputKeySet.md) — `GameLib.SetCurrInputKeySet` (`FUN_1406f5fe0`, sel 3) [code][lua] |
| 17 | `0x012B` | C2S | Stage 1: Client Options | [0x012B-SetPlayerPreferenceOption.md](0x012B-SetPlayerPreferenceOption.md) — player option flags & `SetSharedChallengePreference` (`FUN_1403f7510` / `FUN_1407055b0`, sel 3) [code][lua] |
| 18 | `0x0248` | C2S | Stage 1: Client Options | [0x0248-SetClientOptionFlags.md](0x0248-SetClientOptionFlags.md) — updates `world+0x7ba4` option bitmask (`FUN_1403f7640`, sel 3) [code] |
| 19 | `0x0249` | C2S | Stage 1: Client Options | [0x0249-SetCombatLogDisableFlags.md](0x0249-SetCombatLogDisableFlags.md) — live update of `world+0x7ba8` combat-log filter mask (`FUN_1403f76b0`, sel 3) [code] |
| 20 | `0x023F` | C2S | Stage 1: Auto Telemetry | [0x023F-NetworkBandwidthStats.md](0x023F-NetworkBandwidthStats.md) — automatic 60 s ping & byte-rate telemetry (`FUN_14053a000`, sel 3) [code] |
| 21 | `0x0240` | C2S | Stage 1: Auto Telemetry | [0x0240-ClientFramePerformanceStats.md](0x0240-ClientFramePerformanceStats.md) — periodic client FPS & player position telemetry (`FUN_140539860`, sel 3) [code] |
| 22 | `0x023C` | C2S | Stage 1: Auto Telemetry | [0x023C-ClientEventTelemetry.md](0x023C-ClientEventTelemetry.md) — `world+0x7dc0` client diagnostic sample (`FUN_1405ef190`, sel 3) [code] |
| 23 | `0x023D` | C2S | Stage 1: Auto Telemetry | [0x023D-ClientDiagnosticReport.md](0x023D-ClientDiagnosticReport.md) — diagnostic counters & text report (`FUN_1403fa810`, sel 3) [code] |
| 24 | `0x023E` | C2S | Stage 1: Auto Telemetry | [0x023E-ClientRenderProfilerStats.md](0x023E-ClientRenderProfilerStats.md) — 15 s 8-float profiler sample (`FUN_140539b50`, sel 3) [code] |
| 25 | `0x015B` | S2C | Stage 2: L1 Resurrection | [0x015B-CasterResurrectedPlayer.md](0x015B-CasterResurrectedPlayer.md) — player revive offer; fires `CasterResurrectedPlayer` (`1403ef871`) [code] |
| 26 | `0x0177` | C2S | Stage 2: L1 Unit State | [0x0177-SetWeaponSheathed.md](0x0177-SetWeaponSheathed.md) — sheath/unsheath weapon toggle (`FUN_1404da9d0`, sel 3) [code] |
| 27 | `0x0178` | S2C | Stage 2: L1 Audio/Alert | [0x0178-PlayAlertSound.md](0x0178-PlayAlertSound.md) — plays sound from config `0x4ef` (`FUN_1403c9b30`) [code] |
| 28 | `0x083C` | S2C | Stage 2: L1 Session | [0x083C-WorldSessionResetTrigger.md](0x083C-WorldSessionResetTrigger.md) — empty session/world state reset trigger (`FUN_14043e580`) [code] |
| 29 | `0x0876` | S2C | Stage 2: L1 Unit Audio | [0x0876-PlayUnitVoiceSound.md](0x0876-PlayUnitVoiceSound.md) — plays unit voice/sound on local target (`FUN_1403dc950`) [code] |
| 30 | `0x0885` | S2C | Stage 2: L1 Unit State | [0x0885-PlayerModifierRemove.md](0x0885-PlayerModifierRemove.md) — removes 14-bit key from `world+0x1bb0` (`FUN_1403cb770`) [code] |
| 31 | `0x08D7` | S2C | Stage 2: L1 Unit State | [0x08D7-PlayerModifierSet.md](0x08D7-PlayerModifierSet.md) — sets 14-bit key = `f32` in `world+0x1bb0` (`FUN_1403cb6e0`) [code] |
| 32 | `0x08CF` | S2C | Stage 2: L1 Unit State | [0x08CF-UnitLinkTargetUpdate.md](0x08CF-UnitLinkTargetUpdate.md) — links/unlinks two units (`FUN_1403dc1e0`) [code] |
| 33 | `0x0905` | S2C | Stage 2: L1 Appearance | [0x0905-UnitModelUpdate.md](0x0905-UnitModelUpdate.md) — full unit race/gender/creature/model + `Visual16[]` rebuild (`FUN_1403dbb70`) [code] |
| 34 | `0x091B` | S2C | Stage 2: L1 Progression | [0x091B-UnitExperienceGainList.md](0x091B-UnitExperienceGainList.md) — `StatExperienceEntry[]` gain notifications (`FUN_1403d9950`) [code] |
| 35 | `0x0931` | S2C | Stage 2: L1 Unit State | [0x0931-UnitIdListUpdate.md](0x0931-UnitIdListUpdate.md) — replaces `unit+0xd28` `u32[]` list (`FUN_1403da5c0`) [code] |
| 36 | `0x0933` | S2C | Stage 2: L1 Appearance | [0x0933-UnitVisualSlotsUpdate.md](0x0933-UnitVisualSlotsUpdate.md) — incremental `Visual16[]` equipment/dye update (`FUN_1403da490`) [code] |
| 37 | `0x0934` | S2C | Stage 2: L1 Unit State | [0x0934-UnitAffiliationUpdate.md](0x0934-UnitAffiliationUpdate.md) — updates 14-bit ID at `unit+0x118` (`FUN_14045ab70`) [code] |
| 38 | `0x0936` | S2C | Stage 2: L1 Unit State | [0x0936-UnitGroupChanged.md](0x0936-UnitGroupChanged.md) — sets `unit+0x18a0` and fires `UnitGroupChanged` (`1403ed9d4`) [code] |
| 39 | `0x093B` | S2C | Stage 2: L1 Unit State | [0x093B-UnitAuxiliaryValueUpdate.md](0x093B-UnitAuxiliaryValueUpdate.md) — sets `unit+0x35f8` on remote units (`FUN_1403dc280`) [code] |
| 40 | `0x093C` | S2C | Stage 2: L1 Unit State | [0x093C-UnitPostureStateUpdate.md](0x093C-UnitPostureStateUpdate.md) — updates `unit+0x1b8`/`+0x1cc` posture/emote/flight state (`FUN_14045bf30`) [code] |
| 41 | `0x016F` | C2S | Stage 2: L1 Combat | [0x016F-SetClassInnateAbilityIndex.md](0x016F-SetClassInnateAbilityIndex.md) — `GameLib.SetCurrentClassInnateAbilityIndex` (`FUN_1405e7490`, sel 3) [code][lua] |
| 42 | `0x017A` | C2S | Stage 2: L1 Combat | [0x017A-ActivateToggledSpell.md](0x017A-ActivateToggledSpell.md) — `ActionBar.ActivateSpell` toggle on/off (`FUN_140748190`, sel 3) [code][lua] |
| 43 | `0x0802` | C2S | Stage 2: L1 Combat | [0x0802-CancelBuff.md](0x0802-CancelBuff.md) — `BuffWindow` right-click buff cancel for `spellClass` `14`/`36` (`FUN_1405ba010 -> FUN_14039cda0`, sel 3) [code] |
| 44 | `0x00E4` | C2S | Stage 2: L1 Resurrection | [0x00E4-TargetPlayerResurrectCast.md](0x00E4-TargetPlayerResurrectCast.md) — dead-player target revive cast request (`FUN_140397ce0`, sel 3) [code] |
| 45 | `0x094F` | C2S | Stage 2: L1 Service Token | [0x094F-SpellCastWithServiceToken.md](0x094F-SpellCastWithServiceToken.md) — service-token spell cast confirm (`FUN_1403991b0`, sel 3) [code] |
| 46 | `0x014E` | C2S | Stage 2: L1 Corpse Loot | [0x014E-CorpseLootInteractRequest.md](0x014E-CorpseLootInteractRequest.md) — right-click corpse loot request (`FUN_1403a0f80`, sel 3) [code] |
| 47 | `0x0155` | S2C | Stage 2: Instance Reset | [0x0155-InstanceResetSingleResult.md](0x0155-InstanceResetSingleResult.md) — single-instance reset outcome; fires `OnInstanceResetResult` (`1403ef826`) [code] |
| 48 | `0x07A5` | C2S | Stage 2: L2 Level-Up | [0x07A5-PlayerLevelUpBroadcastRequest.md](0x07A5-PlayerLevelUpBroadcastRequest.md) — sent on `PlayerLevelChange` / `GameLib.ReplayLevelUp` ding completion (`FUN_1403c9df0`, sel 3) [code][lua] |
| 49 | `0x00B8` | C2S | Stage 2: L1 Social Lock | [0x00B8-FriendshipSetLock.md](0x00B8-FriendshipSetLock.md) — `/friendBlock` & `FriendshipLib.SetLock` (`FUN_1405e39e0` / `FUN_14070e010`, sel 3) [code][lua] |
| 50 | `0x03E0` | C2S | Stage 2: L1 Slash Cmd | [0x03E0-ServerConsoleCommand.md](0x03E0-ServerConsoleCommand.md) — `/c` & `/cc` server command string (`FUN_14063fb10`, sel 3) [code] |
| 51 | `0x0833` | C2S | Stage 2: L1 Slash Cmd | [0x0833-SubmitSuggestion.md](0x0833-SubmitSuggestion.md) — `/suggest` feedback string (`FUN_14063b9f0`, sel 3) [code][table] |
| 52 | `0x07B4` | C2S | Stage 2: L1 Slash Cmd | [0x07B4-ResetInstancesSlashRequest.md](0x07B4-ResetInstancesSlashRequest.md) — `/resetinstances` command (`FUN_14063cfe0`, sel 11) [code][table] |
| 53 | `0x0693` | C2S | Stage 2: L1 Slash Cmd | [0x0693-PlayedTimeRequest.md](0x0693-PlayedTimeRequest.md) — `/played` query (`FUN_14063d010`, sel 11) [code][table] |
| 54 | `0x0694` | S2C | Stage 2: L1 Slash Cmd | [0x0694-PlayedTimeResponse.md](0x0694-PlayedTimeResponse.md) — `/played` response; fires `PlayedTime` (`FUN_140409ff0`) [code][table] |
| 55 | `0x071B` | C2S | Stage 2: L1 Slash Cmd | [0x071B-RandomRollRequest.md](0x071B-RandomRollRequest.md) — `/roll` & `/random` request (`FUN_14063f320`, sel 11) [code][table] |
| 56 | `0x071C` | S2C | Stage 2: L1 Slash Cmd | [0x071C-RandomRollResult.md](0x071C-RandomRollResult.md) — `/roll` system chat line (`FUN_14040aa40`) [code][table] |
| 57 | `0x033E` | S2C | Stage 2: L1 Survey | [0x033E-CustomerSurveyRequest.md](0x033E-CustomerSurveyRequest.md) — queues survey & fires `NewCustomerSurveyRequest` (`FUN_1404b40b0`) [code] |
| 58 | `0x033F` | C2S | Stage 2: L1 Survey | [0x033F-CustomerSurveySendResult.md](0x033F-CustomerSurveySendResult.md) — `CustomerSurvey:SendResult` (`FUN_1404b41c0`, sel 3) [code][lua] |
| 59 | `0x0830` | C2S | Stage 2: L1 Support | [0x0830-ReportBug.md](0x0830-ReportBug.md) — `GameLib.ReportBug` (`FUN_140700340`, sel 3) [code][lua] |
| 60 | `0x06D1` | C2S | Stage 2: L1 Support | [0x06D1-SubmitSupportTicket.md](0x06D1-SubmitSupportTicket.md) — Help ticket submit; fires `SupportTicketSubmitted` (`FUN_14051d2e0`, sel 3) [code] |
| 61 | `0x0972` | S2C | Stage 2: L1 Support | [0x0972-AccountSupportTicketResult.md](0x0972-AccountSupportTicketResult.md) — fires `AccountSupportTicketResult` (`FUN_140402ec0`) [code] |
| 62 | `0x0255` | C2S | Stage 2: L1 Holo-Wardrobe | [0x0255-CostumeSaveRequest.md](0x0255-CostumeSaveRequest.md) — `Costume:SaveChanges` / `CostumeSaveResult` (`FUN_14073fe40`, sel 3) [code][lua] |

### 4.2 Batch 2 (58 opcodes, derived)

| # | Opcode | Dir | Stage | Spec & Binary Evidence |
|---:|---|---|---|---|
| 1 | `0x012C` | S2C | Stage 3: L1-5 Quests | [0x012C-QuestObjectiveLocationUpdate.md](0x012C-QuestObjectiveLocationUpdate.md) — overrides an active quest objective's `WorldLocation2.tbl` ID (`FUN_1403b9620`) [code] |
| 2 | `0x0172` | S2C | Stage 3: L1-5 Quests | [0x0172-QuestWorldStateUpdate.md](0x0172-QuestWorldStateUpdate.md) — stores two 8-bit state values at `world+0x6754`/`+0x6758` and refreshes quests & triggers (`FUN_1405f9e30`, `FUN_1405fbb10`) [code] |
| 3 | `0x0754` | C2S | Stage 3: L1-5 Map | [0x0754-GenericMapNodeSelect.md](0x0754-GenericMapNodeSelect.md) — selects a `GenericMapNode.tbl` destination node; fires `GenericMapNodeChosen` (`FUN_14051cec0`, sel 3) [code] |
| 4 | `0x0758` | S2C | Stage 3: L1-5 Map | [0x0758-GenericMapShow.md](0x0758-GenericMapShow.md) — opens a `GenericMap.tbl` modal with `GenericMapNodeEntry[]`; fires `GenericMapShow` (`FUN_1404315c0`) [code][table] |
| 5 | `0x0759` | S2C | Stage 3: L1-5 Story | [0x0759-StoryPanelDialogHide.md](0x0759-StoryPanelDialogHide.md) — empty trigger firing `StoryPanelDialog_Hide` (`1403ee72a`) [code] |
| 6 | `0x0848` | S2C | Stage 3: L1-5 Map | [0x0848-MapTrackedUnitDisable.md](0x0848-MapTrackedUnitDisable.md) — removes tracked map unit from `world+0x7f30` and fires `MapTrackedUnitDisable` (`FUN_1403f4200`) [code] |
| 7 | `0x0849` | S2C | Stage 3: L1-5 Map | [0x0849-MapTrackedUnitUpdate.md](0x0849-MapTrackedUnitUpdate.md) — updates tracked unit position & `TrackingSlot.tbl` ID; fires `MapTrackedUnitUpdate` (`FUN_1403f4170`) [code][table] |
| 8 | `0x0965` | S2C | Stage 3: L1-5 Map | [0x0965-ZoneMapUpdateHexGroup.md](0x0965-ZoneMapUpdateHexGroup.md) — adds/removes dynamic `MapZoneHexGroup.tbl` overlay; fires `ZoneMapUpdateHexGroup` (`FUN_1404b4400`) [code][table] |
| 9 | `0x00AE` | S2C | Stage 3: Achievements | [0x00AE-AchievementSnapshot.md](0x00AE-AchievementSnapshot.md) — silent login snapshot of `AchievementRecord[]` (`FUN_140643f00`) [code][table] |
| 10 | `0x00AF` | S2C | Stage 3: Achievements | [0x00AF-AchievementUpdate.md](0x00AF-AchievementUpdate.md) — live `AchievementRecord[]` grant/progress/revoke; fires `AchievementGranted` / `AchievementUpdated` (`FUN_140611f20`) [code] |
| 11 | `0x00E0` | S2C | Stage 3: Lore & Zone Completion | [0x00E0-ZoneCompletionSnapshot.md](0x00E0-ZoneCompletionSnapshot.md) — full `Datacube.tbl` & `DatacubeVolume.tbl` snapshot (`CDatacubeManager` + `CZoneCompletionManager`); fires `DatacubeUpdated` & `ZoneCompletionUpdated` (`FUN_1404a75d0`) [code][table] |
| 12 | `0x00E1` | S2C | Stage 3: Lore & Zone Completion | [0x00E1-ZoneCompletionUpdate.md](0x00E1-ZoneCompletionUpdate.md) — incremental `Datacube.tbl` update; fires `DatacubeUpdated(id, false)` & `ZoneCompletionUpdated` (`FUN_1404a7b30`) [code][table] |
| 13 | `0x00E2` | S2C | Stage 3: Lore & Zone Completion | [0x00E2-ZoneCompletionJournalUpdate.md](0x00E2-ZoneCompletionJournalUpdate.md) — incremental `DatacubeVolume.tbl` update; fires `DatacubeUpdated(id, true)` & `ZoneCompletionUpdated` (`FUN_1404a7d40`) [code][table] |
| 14 | `0x075F` | S2C | Stage 3: Achievements | [0x075F-RealmFirstAchievementAnnounce.md](0x075F-RealmFirstAchievementAnnounce.md) — realm-first broadcast to chat `0x19` & `RealmFirstAchievementAnnounce` (`FUN_1403f38b0`) [code] |
| 15 | `0x0102` | S2C | Stage 3: Galactic Archive | [0x0102-GalacticArchiveReset.md](0x0102-GalacticArchiveReset.md) — clears unlocked `ArchiveArticle` tree and fires `GalacticArchiveRefresh` (`FUN_14049a790`) [code] |
| 16 | `0x0103` | C2S | Stage 3: Galactic Archive | [0x0103-GalacticArchiveUnlockRequest.md](0x0103-GalacticArchiveUnlockRequest.md) — requests unlocking client-interactable `ArchiveArticle.tbl` (`FUN_14049aa10`, sel 3) [code][table] |
| 17 | `0x0104` | S2C | Stage 3: Galactic Archive | [0x0104-GalacticArchiveArticleUpdate.md](0x0104-GalacticArchiveArticleUpdate.md) — syncs `ArchiveArticle.tbl` unlock & viewed bitmasks; fires `GalacticArchiveArticleAdded` / `EntryAdded` (`FUN_14049a860`) [code][table] |
| 18 | `0x0105` | C2S | Stage 3: Galactic Archive | [0x0105-GalacticArchiveSetViewed.md](0x0105-GalacticArchiveSetViewed.md) — `GalacticArchiveArticle:SetViewed` read-state update (`FUN_14066c1a0`, sel 3) [code][lua] |
| 19 | `0x0109` | S2C | Stage 3: L1-5 Hazards | [0x0109-HazardNotify.md](0x0109-HazardNotify.md) — enables, removes, refreshes, or clears `Hazard.tbl` entries; fires `HazardEnabled` / `HazardRemoved` (`FUN_1404a6560`) [code][table] |
| 20 | `0x010A` | S2C | Stage 3: L1-5 Hazards | [0x010A-HazardStateUpdate.md](0x010A-HazardStateUpdate.md) — updates active `HazardStateEntry[]` meter values in `DAT_140c659a8` (`FUN_1404a63a0`) [code][table] |
| 21 | `0x010B` | S2C | Stage 3: L1-5 Hazards | [0x010B-HazardRegionMarkersUpdate.md](0x010B-HazardRegionMarkersUpdate.md) — replaces hazard boundary/marker point arrays in `DAT_140c659a8` (`FUN_1404a67a0`) [code] |
| 22 | `0x0189` | S2C | Stage 3: Titles | [0x0189-UnitTitleUpdate.md](0x0189-UnitTitleUpdate.md) — updates a unit's displayed `CharacterTitle.tbl` ID; fires `PlayerTitleChange` / `UnitTitleChanged` (`FUN_14045b790`) [code][table] |
| 23 | `0x018A` | S2C | Stage 3: Titles | [0x018A-CharacterTitleChange.md](0x018A-CharacterTitleChange.md) — grants or revokes a `CharacterTitle.tbl` row; fires `PlayerTitleUpdate` & `AlertTitle` (`FUN_1403ca390`) [code][table] |
| 24 | `0x078E` | C2S | Stage 3: Titles | [0x078E-SetCharacterTitle.md](0x078E-SetCharacterTitle.md) — `CharacterTitle.SetTitle` active title selection (`FUN_14072c8c0` -> `FUN_1403ca2f0`, sel 3) [code][lua] |
| 25 | `0x018B` | S2C | Stage 3: Titles | [0x018B-CharacterTitleList.md](0x018B-CharacterTitleList.md) — login snapshot of earned `CharacterTitleEntry[]`; fires `PlayerTitleUpdate` (`FUN_140615f20`) [code][table] |
| 26 | `0x018F` | C2S | Stage 3: L1-5 Trade / State | [0x018F-P2PTradeCancel.md](0x018F-P2PTradeCancel.md) — `P2PTrading.CancelTrade` & auto-cancel active P2P trade (`FUN_14074bb60` / `FUN_1403988d0` / `FUN_1403a6590` / `FUN_1404d8a90`, sel 3) [code][lua] |
| 27 | `0x07E5` | S2C | Stage 3: L1-5 Guidance | [0x07E5-DestinationArrowUpdate.md](0x07E5-DestinationArrowUpdate.md) — spawns 3D directional arrow FX (`Explorer_Arrow_01_BLU.m3` / `Destination_Arrow_01_BLU.m3`) (`FUN_1403aa3a0`) [code] |
| 28 | `0x00A9` | S2C | Stage 3: Challenges | [0x00A9-ChallengeSharedPrompt.md](0x00A9-ChallengeSharedPrompt.md) — prompts player to accept/reject a shared `Challenge.tbl`; fires `ChallengeShared` (`FUN_14048f960`) [code][table] |
| 29 | `0x00AA` | S2C | Stage 3: Challenges | [0x00AA-ChallengeShareTimedOut.md](0x00AA-ChallengeShareTimedOut.md) — notifies shared challenge offer expired; fires `ChallengeShareTimedOut` (`1403ef279`) [code] |
| 30 | `0x00C5` | C2S | Stage 3: Challenges | [0x00C5-ChallengeActionRequest.md](0x00C5-ChallengeActionRequest.md) — `ChallengesLib` activate (`1`), abandon (`2`), accept shared (`14`), or reject shared (`15`) (`FUN_140710c10..140711f10`, sel 3) [code][lua] |
| 31 | `0x00C6` | S2C | Stage 3: Challenges | [0x00C6-ChallengeEventNotify.md](0x00C6-ChallengeEventNotify.md) — challenge lifecycle transition (unlock, activate, tier, complete, fail, cooldown, reset) (`FUN_14048e2b0`) [code][table] |
| 32 | `0x00C7` | S2C | Stage 3: Challenges | [0x00C7-ChallengeStateList.md](0x00C7-ChallengeStateList.md) — login snapshot & live state sync of `ChallengeEntry[]`; fires `ChallengeTimeUpdated` / `ChallengeUpdated` (`FUN_14048ded0`) [code][lua] |
| 33 | `0x00D6` | S2C | Stage 3: Public Events | [0x00D6-PublicEventEnd.md](0x00D6-PublicEventEnd.md) — completes active `PublicEvent.tbl` with final scoreboard & rewards; fires `PublicEventEnd` (`FUN_1405f30a0`) [code][table] |
| 34 | `0x0112` | S2C | Stage 3: Public Events | [0x0112-PublicEventJoin.md](0x0112-PublicEventJoin.md) — activates/joins `PublicEvent.tbl` with objectives & locations; fires `PublicEventStart` (`FUN_1405f2ae0`) [code][table] |
| 35 | `0x0113` | S2C | Stage 3: Public Events | [0x0113-PublicEventLeave.md](0x0113-PublicEventLeave.md) — removes player from active `PublicEvent.tbl`; fires `PublicEventLeave` (`FUN_1405f2e90`) [code][table] |
| 36 | `0x0130` | S2C | Stage 3: Public Events | [0x0130-PublicEventLiveStatsUpdate.md](0x0130-PublicEventLiveStatsUpdate.md) — live team & participant scoreboard update; fires `PublicEventLiveStatsUpdate` (`FUN_1405f3870`) [code] |
| 37 | `0x0131` | S2C | Stage 3: Public Events | [0x0131-PublicEventLocationUpdate.md](0x0131-PublicEventLocationUpdate.md) — adds/removes `WorldLocation2.tbl` on event or objective; fires `PublicEvent*LocationAdded/Removed` (`FUN_1405f5010`) [code][table] |
| 38 | `0x0132` | S2C | Stage 3: Public Events | [0x0132-PublicEventObjectiveSnapshot.md](0x0132-PublicEventObjectiveSnapshot.md) — full snapshot/activation of a `PublicEventObjective.tbl` row; fires `PublicEventObjectiveUpdate` (`FUN_1405f4fc0` -> `FUN_1405f3520`) [code][table] |
| 39 | `0x0133` | S2C | Stage 3: Public Events | [0x0133-PublicEventObjectiveSecondaryUpdate.md](0x0133-PublicEventObjectiveSecondaryUpdate.md) — fast 32-bit update on `PublicEventObjective` (`vtable+0x1c8`); fires `PublicEventObjectiveUpdate` (`FUN_1405f37e0`) [code] |
| 40 | `0x0134` | S2C | Stage 3: Public Events | [0x0134-PublicEventObjectiveStateUpdate.md](0x0134-PublicEventObjectiveStateUpdate.md) — updates `PublicEventObjectiveState` on an active objective; fires `PublicEventObjectiveUpdate` (`FUN_1405f4f70` -> `FUN_1405f3680`) [code] |
| 41 | `0x0135` | S2C | Stage 3: Public Events | [0x0135-PublicEventAuxValueUpdate.md](0x0135-PublicEventAuxValueUpdate.md) — sets `event + 0xe8` (`u32`) on an active `PublicEvent` (`FUN_1405f3740`) [code] |
| 42 | `0x0136` | S2C | Stage 3: Public Events | [0x0136-PublicEventTimerUpdate.md](0x0136-PublicEventTimerUpdate.md) — updates `PublicEvent` pause flag & elapsed ms; fires `PublicEventUpdate` (`FUN_1405f3750`) [code] |
| 43 | `0x0137` | S2C | Stage 3: Public Events | [0x0137-PublicEventSelfStatsUpdate.md](0x0137-PublicEventSelfStatsUpdate.md) — replaces local player's `PublicEventStatSet` (`event+0xec`); fires `PublicEventStatsUpdate` (`FUN_1405f3b60`) [code] |
| 44 | `0x0138` | S2C | Stage 3: Public Events | [0x0138-PublicEventObjectiveRegionUpdate.md](0x0138-PublicEventObjectiveRegionUpdate.md) — adds/removes `PublicEventRegionPair` on an objective; fires `PublicEventObjectiveLocationAdded/Removed` (`FUN_1405f50f0`) [code][table] |
| 45 | `0x013A` | S2C | Stage 3: Public Events | [0x013A-PublicEventTeamChange.md](0x013A-PublicEventTeamChange.md) — updates local player's `PublicEventTeam.tbl` (`event+0xb8`) (`FUN_1405f3c50`) [code][table] |
| 46 | `0x013B` | S2C | Stage 3: Public Events | [0x013B-PublicEventSingleStatUpdate.md](0x013B-PublicEventSingleStatUpdate.md) — updates one personal stat slot (`FUN_1405f8a80`); fires `PublicEventStatsUpdate` (`FUN_1405f3bd0`) [code] |
| 47 | `0x06EE` | C2S | Stage 3: Public Events | [0x06EE-PublicEventCastVote.md](0x06EE-PublicEventCastVote.md) — `PublicEventsLib.CastVote` choice submission (`FUN_140689480` -> `FUN_1405f4d60`, sel 3) [code][lua] |
| 48 | `0x06F1` | S2C | Stage 3: Public Events | [0x06F1-PublicEventVoteStart.md](0x06F1-PublicEventVoteStart.md) — initiates a fresh `PublicEventVote.tbl` poll; fires `PublicEventInitiateVote` (`FUN_1405f5170`) [code][table] |
| 49 | `0x06F5` | S2C | Stage 3: Public Events | [0x06F5-PublicEventBombDropped.md](0x06F5-PublicEventBombDropped.md) — fires `PublicEventBombDropped(id, flag)` (`1403ef5f6`) [code] |
| 50 | `0x06F6` | S2C | Stage 3: Public Events | [0x06F6-PublicEventBombStatus.md](0x06F6-PublicEventBombStatus.md) — fires `PublicEventBombStatus(status, unit, eventId)` (`1403ef5da`) [code] |
| 51 | `0x06F9` | S2C | Stage 3: Public Events | [0x06F9-PublicEventObjectiveStartNotify.md](0x06F9-PublicEventObjectiveStartNotify.md) — fires `PublicEventObjectiveStartMessage(objective)` (`FUN_1405f5610`) [code][table] |
| 52 | `0x06FA` | C2S | Stage 3: Public Events | [0x06FA-PublicEventRequestScoreboard.md](0x06FA-PublicEventRequestScoreboard.md) — `PublicEvent:RequestScoreboard(bEnable)` live stats subscription (`FUN_140689580`, sel 3) [code][lua] |
| 53 | `0x06FD` | S2C | Stage 3: Public Events | [0x06FD-PublicEventVoteEnd.md](0x06FD-PublicEventVoteEnd.md) — concludes `PublicEventVote.tbl` poll; fires `PublicEventVoteEnded(winner)` (`FUN_1405f53f0`) [code][table] |
| 54 | `0x06FE` | S2C | Stage 3: Public Events | [0x06FE-PublicEventVoteSync.md](0x06FE-PublicEventVoteSync.md) — syncs an in-progress `PublicEventVote.tbl` poll with tallies & elapsed ms; fires `PublicEventInitiateVote` (`FUN_1405f54c0`) [code][table] |
| 55 | `0x06FF` | S2C | Stage 3: Public Events | [0x06FF-PublicEventVoteTallied.md](0x06FF-PublicEventVoteTallied.md) — increments option tally on active vote; fires `PublicEventVoteTallied(choice)` (`FUN_1405f5300`) [code] |
| 56 | `0x0700` | S2C | Stage 3: Public Events | [0x0700-ActivePublicEventState.md](0x0700-ActivePublicEventState.md) — adds/removes zone-wide active `PublicEvent.tbl` in `GetActivePublicEventList`; fires `PublicEventStart` / `PublicEventCleared` (`FUN_140496b10`) [code][lua] |
| 57 | `0x08BB` | S2C | Stage 3: Public Events | [0x08BB-PublicEventUnitSnapshot.md](0x08BB-PublicEventUnitSnapshot.md) — attaches initial `PublicEvent` / `PublicEventObjective` refs to a unit; fires `PublicEventUnitUpdate` (`FUN_14047e7e0` / `FUN_14047e920`) [code] |
| 58 | `0x08BC` | S2C | Stage 3: Public Events | [0x08BC-PublicEventUnitDelta.md](0x08BC-PublicEventUnitDelta.md) — adds/removes single `PublicEvent` or `PublicEventObjective` ref on a unit; fires `PublicEventUnitUpdate` (`FUN_14047e7e0..14047e9c0`) [code] |

### 4.3 Batch 3 (46 opcodes, derived)

| # | Opcode | Dir | Stage | Spec & Binary Evidence |
|---:|---|---|---|---|
| 1 | `0x0068` | S2C | Stage 4: L1-14 Pets | [0x0068-PetSpawned.md](0x0068-PetSpawned.md) — registers spawned pet & stances in `world+0x6fa0`; fires `PetSpawned` (`FUN_1403c08d0`) [code][lua] |
| 2 | `0x077F` | S2C | Stage 4: L1-14 Pets | [0x077F-PetDespawned.md](0x077F-PetDespawned.md) — removes despawned pet from `world+0x6fa0`; fires `PetDespawned` (`FUN_1403c09b0`) [code] |
| 3 | `0x068E` | C2S | Stage 4: L1-14 Pets | [0x068E-PetSetStance.md](0x068E-PetSetStance.md) — `Pet_SetStance` controlled pet stance change (`FUN_14050a270`, sel 3) [code][lua] |
| 4 | `0x068F` | S2C | Stage 4: L1-14 Pets | [0x068F-PetStanceChanged.md](0x068F-PetStanceChanged.md) — updates pet stance in `world+0x6fa0`; fires `PetStanceChanged` (`FUN_1403c0a80`) [code] |
| 5 | `0x01AE` | S2C | Stage 4: Collectibles | [0x01AE-VanityPetUnlocked.md](0x01AE-VanityPetUnlocked.md) — system chat `0xb78d0` & `VanityPetUnlocked` (`Spell4.tbl`, `FUN_1403a9510`) [code] |
| 6 | `0x082F` | C2S | Stage 4: Collectibles | [0x082F-SummonVanityPet.md](0x082F-SummonVanityPet.md) — `GameLib.SummonVanityPet` (`Spell4Base.tbl`, `FUN_140705f90`, sel 3) [code][lua] |
| 7 | `0x012E` | S2C | Stage 4: Pet Flair | [0x012E-PetCustomizationSnapshot.md](0x012E-PetCustomizationSnapshot.md) — 512-bit `PetFlair.tbl` unlock bitmap & `PetCustomizationRecord[]` (`FUN_1403a8920`) [code][table] |
| 8 | `0x012F` | S2C | Stage 4: Pet Flair | [0x012F-PetCustomizationUpdate.md](0x012F-PetCustomizationUpdate.md) — updates `PetCustomizationRecord`; fires `PetCustomizationUpdated` (`FUN_1403a8d60`) [code][table] |
| 9 | `0x023B` | S2C | Stage 4: Pet Flair | [0x023B-PetFlairCleared.md](0x023B-PetFlairCleared.md) — clears unlocked flairs (`world+0x7e68`/`+0x7ea8`); fires `PetFlairCleared` (`FUN_1403a96e0`) [code] |
| 10 | `0x059F` | C2S | Stage 4: Eldan Forge | [0x059F-EldanForgeRequest.md](0x059F-EldanForgeRequest.md) — submits `ItemLocation[4]` to Eldan Forge; fires `EldanForgeRequested` (`FUN_1403c1580`, sel 3) [code] |
| 11 | `0x068B` | S2C | Stage 4: Pet Flair | [0x068B-PetCustomizationFailed.md](0x068B-PetCustomizationFailed.md) — fires `PetCustomizationFailed(result, tInfo)` (`FUN_14042a1a0`) [code][table][lua] |
| 12 | `0x068D` | S2C | Stage 4: Pet Flair | [0x068D-PetFlairUnlocked.md](0x068D-PetFlairUnlocked.md) — unlocks `PetFlair.tbl` row; fires `PetFlairUnlocked` (`FUN_1403a8e10`) [code][table] |
| 13 | `0x07ED` | C2S | Stage 4: Pet Flair | [0x07ED-PetSetFlairInSlot.md](0x07ED-PetSetFlairInSlot.md) — `PetCustomization:SetFlairInSlot` / `ClearFlairInSlot` (`FUN_1403a9940`, sel 3) [code][table][lua] |
| 14 | `0x01B4` | S2C | Stage 4: Zone Map | [0x01B4-MapZoneExploreBitmap.md](0x01B4-MapZoneExploreBitmap.md) — syncs `MapZone.tbl` fog-of-war hex exploration bitmap (`FUN_1407131b0`) [code][table] |
| 15 | `0x00D8` | S2C | Stage 4: Holo-Wardrobe | [0x00D8-CostumeUpdate.md](0x00D8-CostumeUpdate.md) — updates single `CostumeRecord` in `world+0x578` or `world+0x8d8` (`FUN_1403cc360`) [code] |
| 16 | `0x00D9` | S2C | Stage 4: Holo-Wardrobe | [0x00D9-CostumeList.md](0x00D9-CostumeList.md) — login snapshot of `CostumeRecord[]` (`FUN_1403cc270`) [code] |
| 17 | `0x0144` | C2S | Stage 4: Customization | [0x0144-CommitCharacterCustomization.md](0x0144-CommitCharacterCustomization.md) — commits Chop-Shop / Holo-Wardrobe sliders & bones (`FUN_1404fd1c0`, sel 3) [code][table] |
| 18 | `0x0256` | C2S | Stage 4: Holo-Wardrobe | [0x0256-SetActiveCostumeIndex.md](0x0256-SetActiveCostumeIndex.md) — `CostumesLib.SetCostumeIndex` (`-1..11`, `FUN_1403b8dc0`, sel 3) [code][lua] |
| 19 | `0x0257` | S2C | Stage 4: Holo-Wardrobe | [0x0257-CostumeSaveResult.md](0x0257-CostumeSaveResult.md) — fires `CostumeSaveResult(scope, index, result)` (`1403eddd2`) [code] |
| 20 | `0x0258` | S2C | Stage 4: Holo-Wardrobe | [0x0258-CostumeItemUnlockBatchResult.md](0x0258-CostumeItemUnlockBatchResult.md) — batch unlock/forget outcome in `world+0x568` (`FUN_1403cc000`) [code] |
| 21 | `0x0259` | S2C | Stage 4: Holo-Wardrobe | [0x0259-CostumeItemUnlockSingleResult.md](0x0259-CostumeItemUnlockSingleResult.md) — single-item unlock/forget outcome in `world+0x568` (`FUN_1403cbdf0`) [code] |
| 22 | `0x025A` | S2C | Stage 4: Holo-Wardrobe | [0x025A-CostumeUnlockedItemsSnapshot.md](0x025A-CostumeUnlockedItemsSnapshot.md) — login snapshot of unlocked `Item2.tbl` IDs (`FUN_1403cbd10`) [code] |
| 23 | `0x038B` | C2S | Stage 4: Holo-Wardrobe | [0x038B-CostumeForgetUnlockedItem.md](0x038B-CostumeForgetUnlockedItem.md) — forgets unlocked Holo-Wardrobe `Item2.tbl` ID (`FUN_1403b90b0`, sel 3) [code] |
| 24 | `0x090F` | C2S | Stage 4: Holo-Wardrobe | [0x090F-CostumeUnlockItemFromInventory.md](0x090F-CostumeUnlockItemFromInventory.md) — unlocks Holo-Wardrobe item by `ItemLocation` (`FUN_1403b8f00`, sel 3) [code] |
| 25 | `0x0552` | C2S | Stage 4: Gear Inspect | [0x0552-InspectUnitRequest.md](0x0552-InspectUnitRequest.md) — `Unit:Inspect` & `/inspect` request (`FUN_140661cd0` / `FUN_14063f2b0`, sel 3) [code][lua] |
| 26 | `0x0553` | S2C | Stage 4: Gear Inspect | [0x0553-InspectUnitResponse.md](0x0553-InspectUnitResponse.md) — `ItemRecord[]` inspect payload & avg ilvl; fires `Inspect` (`FUN_1403deff0`) [code][table] |
| 27 | `0x0555` | S2C | Stage 4: Instance State | [0x0555-InstanceSetBusy.md](0x0555-InstanceSetBusy.md) — sets `world+0x1b84` & fires `InstanceSetBusy` (`1403f1065`) [code] |
| 28 | `0x07CC` | C2S | Stage 4: Reward Rotations | [0x07CC-RequestRewardRotationUpdate.md](0x07CC-RequestRewardRotationUpdate.md) — `GameLib.RequestRewardUpdate` (`FUN_140636ba0`, sel 11) [code][table][lua] |
| 29 | `0x07CD` | S2C | Stage 4: Reward Tracks | [0x07CD-RewardTrackEntryUpdate.md](0x07CD-RewardTrackEntryUpdate.md) — live `RewardTrackEntry` add/replace; fires `RewardTrackActive` (`FUN_1404d16d0`) [code][table] |
| 30 | `0x07CE` | C2S | Stage 4: Reward Tracks | [0x07CE-ClaimRewardTrackPoint.md](0x07CE-ClaimRewardTrackPoint.md) — `RewardTrack:ClaimRewardPoint` (`FUN_1404d1490`, sel 3) [code][table][lua] |
| 31 | `0x07CF` | C2S | Stage 4: Reward Tracks | [0x07CF-ChooseActiveRewardTrack.md](0x07CF-ChooseActiveRewardTrack.md) — `RewardTrackLib.ChooseRewardTrack` (`FUN_1404d1e40`, sel 3) [code][table][lua] |
| 32 | `0x07D3` | S2C | Stage 4: Reward Tracks | [0x07D3-RewardTracksSnapshot.md](0x07D3-RewardTracksSnapshot.md) — login snapshot of `RewardTrackEntry[]`; fires `RewardTracksLoaded` (`FUN_1404d1640`) [code][table] |
| 33 | `0x07D5` | S2C | Stage 4: Reward Tracks | [0x07D5-RewardTrackProgressUpdate.md](0x07D5-RewardTrackProgressUpdate.md) — updates track points & claimed mask; fires `RewardTrackUpdated` (`FUN_1404d18e0`) [code][table] |
| 34 | `0x0793` | C2S | Stage 4: Fortunes | [0x0793-OpenFortunesWorldNotify.md](0x0793-OpenFortunesWorldNotify.md) — world-channel `OpenFortunes` notify (`FUN_1404d6290`, sel 3) [code][lua] |
| 35 | `0x03CD` | C2S | Stage 4: Fortunes | [0x03CD-FortunesFlipCardRequest.md](0x03CD-FortunesFlipCardRequest.md) — clicks card `0..2` in Madam Fay's Fortunes (`FUN_140729e50`, sel 19) [code] |
| 36 | `0x03CF` | S2C | Stage 4: Fortunes | [0x03CF-FortunesCardFlipUpdate.md](0x03CF-FortunesCardFlipUpdate.md) — reveals Fortunes cards & fires `CardFlipped` (`FUN_1407290a0`) [code][lua] |
| 37 | `0x03D0` | S2C | Stage 4: Fortunes | [0x03D0-FortunesErrorOrStatus.md](0x03D0-FortunesErrorOrStatus.md) — Fortunes status/reset transition (`FUN_1407291f0`) [code] |
| 38 | `0x03D1` | S2C | Stage 4: Fortunes | [0x03D1-FortunesSessionAndDrawResult.md](0x03D1-FortunesSessionAndDrawResult.md) — Fortunes session state & 3-card `AccountItem.tbl` draw (`FUN_140728dc0`) [code][table] |
| 39 | `0x03D2` | S2C | Stage 4: Fortunes | [0x03D2-FortunesLootPoolSnapshot.md](0x03D2-FortunesLootPoolSnapshot.md) — `GetFortunesLootList` prize & probability table (`FUN_1407292a0`) [code][lua] |
| 40 | `0x03D3` | C2S | Stage 4: Fortunes | [0x03D3-FortunesOpenSessionRequest.md](0x03D3-FortunesOpenSessionRequest.md) — account-channel `OpenFortunes` session request (`FUN_1404d6290`, sel 19) [code][lua] |
| 41 | `0x03D4` | C2S | Stage 4: Fortunes | [0x03D4-FortunesSpendCoinRequest.md](0x03D4-FortunesSpendCoinRequest.md) — spends Fortune Coin to start 3-card draw (`FUN_14072a600`, sel 19) [code] |
| 42 | `0x0859` | C2S | Stage 4: L10+ Runes | [0x0859-RuneSlotAddRequest.md](0x0859-RuneSlotAddRequest.md) — unlocks extra rune slot; fires `RuneSlotAdded` (`FUN_14051ed80`, sel 3) [code] |
| 43 | `0x085A` | C2S | Stage 4: L10+ Runes | [0x085A-RuneSlotClearRequest.md](0x085A-RuneSlotClearRequest.md) — clears/extracts rune from slot; fires `RuneSlotCleared` (`FUN_14051e580`, sel 3) [code] |
| 44 | `0x085B` | C2S | Stage 4: L10+ Runes | [0x085B-InstallRuneIntoSlotRequest.md](0x085B-InstallRuneIntoSlotRequest.md) — `CraftingLib.InstallRuneIntoSlot` (`FUN_14059d250`, sel 3) [code][lua] |
| 45 | `0x085C` | C2S | Stage 4: L10+ Runes | [0x085C-RuneSlotRerollRequest.md](0x085C-RuneSlotRerollRequest.md) — rerolls empty rune slot element; fires `RuneSlotRerolled` (`FUN_14051dc00`, sel 3) [code] |
| 46 | `0x06C5` | C2S | Stage 4: Moderation | [0x06C5-ReportPlayerSpamOrAbuse.md](0x06C5-ReportPlayerSpamOrAbuse.md) — submits player incident report; fires `ReportPlayerComplete` (`FUN_14073e640`, sel 3) [code] |

### 4.4 Batch 4 (66 opcodes, derived)

| # | Opcode | Dir | Stage | Spec & Binary Evidence |
|---:|---|---|---|---|
| 1 | `0x01BA` | C2S | Stage 5: L1-10 Chat Channels | [0x01BA-ChatChannelJoinRequest.md](0x01BA-ChatChannelJoinRequest.md) — `/chjoin` & `ChatSystemLib.JoinChannel` (`FUN_140406040` / `FUN_140730c30`, sel 11) [code][lua][table] |
| 2 | `0x01BD` | C2S | Stage 5: L1-10 Chat Channels | [0x01BD-ChatChannelKick.md](0x01BD-ChatChannelKick.md) — `/chkick` & `ChatChannel:Kick` (`FUN_140406ad0` / `FUN_140692c40`, sel 11) [code][lua][table] |
| 3 | `0x01BE` | C2S | Stage 5: L1-10 Chat Channels | [0x01BE-ChatChannelLeave.md](0x01BE-ChatChannelLeave.md) — `/chleave` & `ChatChannel:Leave` (`FUN_140406390` / `FUN_140692bc0`, sel 11) [code][lua][table] |
| 4 | `0x01CD` | C2S | Stage 5: L1-10 Chat Channels | [0x01CD-ChatChannelSetModerator.md](0x01CD-ChatChannelSetModerator.md) — `/chmoderate` & `ChatChannel:SetModerator` (`FUN_140406e70` / `FUN_1406921c0`, sel 11) [code][lua][table] |
| 5 | `0x01CE` | C2S | Stage 5: L1-10 Chat Channels | [0x01CE-ChatChannelSetMute.md](0x01CE-ChatChannelSetMute.md) — `/chmute`, `/chmutechannel` & `ChatChannel:SetMute` (`FUN_140407090` / `FUN_1404072b0` / `FUN_140692930`, sel 11) [code][lua][table] |
| 6 | `0x01CF` | C2S | Stage 5: L1-10 Chat Channels | [0x01CF-ChatChannelPassOwner.md](0x01CF-ChatChannelPassOwner.md) — `/chowner` & `ChatChannel:PassOwner` (`FUN_140406ca0` / `FUN_140692a60`, sel 11) [code][lua][table] |
| 7 | `0x01D0` | C2S | Stage 5: L1-10 Chat Channels | [0x01D0-ChatChannelSetPassword.md](0x01D0-ChatChannelSetPassword.md) — `/chpassword` & `ChatChannel:SetPassword` (`FUN_140406850` / `FUN_140692d20`, sel 11) [code][lua][table] |
| 8 | `0x01D2` | C2S | Stage 5: L1-10 Chat Channels | [0x01D2-ChatChannelRequestMembers.md](0x01D2-ChatChannelRequestMembers.md) — `/chlist` & `ChatChannel:RequestMembers` (`FUN_1404065f0` / `FUN_1406928b0`, sel 11) [code][lua][table] |
| 9 | `0x0198` | S2C | Stage 5: L2+ P2P Trade | [0x0198-P2PTradeMoneyChange.md](0x0198-P2PTradeMoneyChange.md) — updates offered trade cash in `*(world+0x6718)+0x28/+0x30` & fires `P2PTradeChange` (`1403ecad4`) [code][lua] |
| 10 | `0x0546` | C2S | Stage 5: ICComm Addon Channels | [0x0546-ICCommJoinChannelRequest.md](0x0546-ICCommJoinChannelRequest.md) — `ICCommLib.JoinChannel` addon channel join (`FUN_140764050` -> `FUN_140631010`, sel 11) [code][lua] |
| 11 | `0x0547` | S2C | Stage 5: ICComm Addon Channels | [0x0547-ICCommJoinResult.md](0x0547-ICCommJoinResult.md) — `ICComm` join status/failure; invokes `SetJoinResultFunction` (`FUN_140630cd0`) [code][lua] |
| 12 | `0x0548` | S2C | Stage 5: ICComm Addon Channels | [0x0548-ICCommChannelJoined.md](0x0548-ICCommChannelJoined.md) — assigns `channel_id`, marks `ICComm` ready & invokes `SetJoinResultFunction(5)` (`FUN_140630930`) [code][lua] |
| 13 | `0x0549` | C2S | Stage 5: ICComm Addon Channels | [0x0549-ICCommLeaveChannel.md](0x0549-ICCommLeaveChannel.md) — leaves `ICComm` channel on GC/teardown or unknown `channel_id` (`FUN_140630340`, sel 11) [code] |
| 14 | `0x054A` | S2C | Stage 5: ICComm Addon Channels | [0x054A-ICCommChannelLeft.md](0x054A-ICCommChannelLeft.md) — removes `ICComm` `channel_id` & invokes `SetJoinResultFunction(6)` (`FUN_140630b70`) [code][lua] |
| 15 | `0x054B` | C2S | Stage 5: ICComm Addon Channels | [0x054B-ICCommSendMessage.md](0x054B-ICCommSendMessage.md) — `ICComm:SendMessage` / `SendPrivateMessage` (`FUN_140630580`, sel 11) [code][lua] |
| 16 | `0x054C` | S2C | Stage 5: ICComm Addon Channels | [0x054C-ICCommSendMessageResult.md](0x054C-ICCommSendMessageResult.md) — acknowledges `0x054B`; invokes `SetSendMessageResultFunction` (`FUN_140630e50`) [code][lua] |
| 17 | `0x054D` | S2C | Stage 5: ICComm Addon Channels | [0x054D-ICCommThrottledNotify.md](0x054D-ICCommThrottledNotify.md) — `ICComm` throttle notice (`"LSi"` on `iccomm+0x20`, `FUN_140630f30`) [code] |
| 18 | `0x054E` | S2C | Stage 5: ICComm Addon Channels | [0x054E-ICCommChannelMessage.md](0x054E-ICCommChannelMessage.md) — delivers `ICComm` addon message; invokes `SetReceivedMessageFunction` (`FUN_140630850`) [code][lua] |
| 19 | `0x0959` | C2S | Stage 5: L1-10 /who Search | [0x0959-WhoRequest.md](0x0959-WhoRequest.md) — `/who` player query (`WhoFilter[]` + OR split indices, `FUN_140409b60`, sel 11) [code][table] |
| 20 | `0x095A` | S2C | Stage 5: L1-10 /who Search | [0x095A-WhoResponse.md](0x095A-WhoResponse.md) — `/who` results; fires `WhoResponse(arResults, eWhoResult, strSearch)` (`FUN_14042e720`) [code][lua][table] |
| 21 | `0x0397` | C2S | Stage 5: Account Friends | [0x0397-FriendshipAccountAddByEmail.md](0x0397-FriendshipAccountAddByEmail.md) — `FriendshipLib.AccountAddByEmail` (`FUN_1405ded30`, sel 19) [code][lua] |
| 22 | `0x0398` | C2S | Stage 5: Account Friends | [0x0398-FriendshipAccountAddByUpgrade.md](0x0398-FriendshipAccountAddByUpgrade.md) — `FriendshipLib.AccountAddByUpgrade` (`FUN_1405dee20`, sel 11) [code][lua] |
| 23 | `0x0399` | S2C | Stage 5: Account Friends | [0x0399-FriendshipAccountCharacterOnlineUpdate.md](0x0399-FriendshipAccountCharacterOnlineUpdate.md) — updates account friend presence & online `AccountFriendCharacter[]`; fires `FriendshipAccountDataUpdate` (`FUN_1405e1080`) [code][lua] |
| 24 | `0x039A` | S2C | Stage 5: Account Friends | [0x039A-FriendshipAccountCharacterOffline.md](0x039A-FriendshipAccountCharacterOffline.md) — removes offline character from account friend; fires `FriendshipAccountDataUpdate` (`FUN_1405e1140`) [code][lua] |
| 25 | `0x039B` | C2S | Stage 5: Account Friends | [0x039B-FriendshipSetPublicDisplayName.md](0x039B-FriendshipSetPublicDisplayName.md) — `FriendshipLib.SetPublicDisplayName` (`FUN_1405df280`, sel 19) [code][lua] |
| 26 | `0x039C` | S2C | Stage 5: Account Friends | [0x039C-FriendshipAccountDisplayNameUpdate.md](0x039C-FriendshipAccountDisplayNameUpdate.md) — updates self or friend account display name (`FUN_1405e13a0`) [code][lua] |
| 27 | `0x039D` | C2S | Stage 5: Account Friends | [0x039D-FriendshipAccountSetPrivateData.md](0x039D-FriendshipAccountSetPrivateData.md) — `FriendshipLib.SetFriendPrivateData` (`FUN_1405df990`, sel 19) [code][lua] |
| 28 | `0x039E` | C2S | Stage 5: Account Friends | [0x039E-FriendshipSetIgnoreStrangerInvites.md](0x039E-FriendshipSetIgnoreStrangerInvites.md) — `FriendshipLib.SetPersonalIgnoreStrangersState` (`FUN_14070e5d0`, sel 19) [code][lua] |
| 29 | `0x039F` | S2C | Stage 5: Account Friends | [0x039F-FriendshipAccountInvitesSnapshot.md](0x039F-FriendshipAccountInvitesSnapshot.md) — incoming `AccountFriendInvite[]`; fires `FriendshipAccountInvitesRecieved` (`FUN_1405e1c10`) [code][lua] |
| 30 | `0x03A0` | S2C | Stage 5: Account Friends | [0x03A0-FriendshipAccountInviteRemoved.md](0x03A0-FriendshipAccountInviteRemoved.md) — removes account invite; fires `FriendshipAccountInviteRemoved` (`FUN_1405e1f20`) [code][lua] |
| 31 | `0x03A1` | C2S | Stage 5: Account Friends | [0x03A1-FriendshipAccountInviteRespond.md](0x03A1-FriendshipAccountInviteRespond.md) — `AccountInviteRespond`, `/friendAccountInviteAccept` & `/friendAccountInviteDecline` (`FUN_1405df0e0`, sel 19) [code][lua][table] |
| 32 | `0x03A2` | C2S | Stage 5: Account Friends | [0x03A2-FriendshipAccountInviteMarkSeen.md](0x03A2-FriendshipAccountInviteMarkSeen.md) — `FriendshipLib.AccountInviteMarkSeen` (`FUN_1405df020`, sel 19) [code][lua] |
| 33 | `0x03A3` | S2C | Stage 5: Account Friends | [0x03A3-FriendshipAccountFriendsSnapshot.md](0x03A3-FriendshipAccountFriendsSnapshot.md) — account friends snapshot/add (`AccountFriendEntry[]`); fires `FriendshipAccountFriendsRecieved` (`FUN_1405e0bd0`) [code][lua] |
| 34 | `0x03A4` | S2C | Stage 5: Account Friends | [0x03A4-FriendshipAccountLocationUpdate.md](0x03A4-FriendshipAccountLocationUpdate.md) — updates account-friend character zones; fires `FriendshipAccountDataUpdate` (`FUN_1405e1b40`) [code][lua] |
| 35 | `0x03A5` | S2C | Stage 5: Account Friends | [0x03A5-FriendshipAccountPersonalFlagsUpdate.md](0x03A5-FriendshipAccountPersonalFlagsUpdate.md) — updates `bIgnoreStrangerInvites` (`flags & 2`) & fires `FriendshipAccountPersonalStatusUpdate` (`1403f0ac5`) [code][lua] |
| 36 | `0x03A6` | S2C | Stage 5: Account Friends | [0x03A6-FriendshipAccountPersonalStatusSnapshot.md](0x03A6-FriendshipAccountPersonalStatusSnapshot.md) — personal account status snapshot (`GetPersonalStatus`); fires `FriendshipAccountPersonalStatusUpdate` (`FUN_1405e16c0`) [code][lua] |
| 37 | `0x03A7` | C2S | Stage 5: Account Friends | [0x03A7-FriendshipSetAccountPresenceState.md](0x03A7-FriendshipSetAccountPresenceState.md) — `FriendshipLib.SetPersonalPresenceState`, `/afk` & `/dnd` (`FUN_1405df720`, sel 19) [code][lua] |
| 38 | `0x03AA` | S2C | Stage 5: Account Friends | [0x03AA-FriendshipAccountPresenceUpdate.md](0x03AA-FriendshipAccountPresenceUpdate.md) — updates self or account-friend `presence_state` (`FUN_1405e1540`) [code][lua] |
| 39 | `0x03AC` | C2S | Stage 5: Account Friends | [0x03AC-FriendshipSetPublicNote.md](0x03AC-FriendshipSetPublicNote.md) — `FriendshipLib.SetPublicNote` (`FUN_1405df1b0`, sel 19) [code][lua] |
| 40 | `0x03AD` | S2C | Stage 5: Account Friends | [0x03AD-FriendshipAccountPublicNoteUpdate.md](0x03AD-FriendshipAccountPublicNoteUpdate.md) — updates self or account-friend `public_note` (`FUN_1405e1200`) [code][lua] |
| 41 | `0x03AE` | S2C | Stage 5: Account Friends | [0x03AE-FriendshipAccountPrivateNoteUpdate.md](0x03AE-FriendshipAccountPrivateNoteUpdate.md) — updates account-friend `private_note`; fires `FriendshipAccountDataUpdate` (`FUN_1405e1940`) [code][lua] |
| 42 | `0x03AF` | C2S | Stage 5: Account Friends | [0x03AF-FriendshipAccountRemove.md](0x03AF-FriendshipAccountRemove.md) — `FriendshipLib.AccountRemove` & `/unfriendAccount` (`FUN_1405def50` / `FUN_1405e3db0`, sel 19) [code][lua][table] |
| 43 | `0x03B0` | S2C | Stage 5: Account Friends | [0x03B0-FriendshipAccountRemoved.md](0x03B0-FriendshipAccountRemoved.md) — removes account friend; fires `FriendshipAccountFriendRemoved` (`FUN_1405e0f80`) [code][lua] |
| 44 | `0x03B1` | S2C | Stage 5: Account Friends | [0x03B1-FriendshipAccountLastOnlineUpdate.md](0x03B1-FriendshipAccountLastOnlineUpdate.md) — updates account-friend `last_online_days`; fires `FriendshipAccountDataUpdate` (`FUN_1405e1860`) [code][lua] |
| 45 | `0x03B2` | S2C | Stage 5: Account Friends | [0x03B2-FriendshipAccountCharacterLevelUpdate.md](0x03B2-FriendshipAccountCharacterLevelUpdate.md) — updates online account-friend character level; fires `FriendshipAccountCharacterLevelUpdate` (`FUN_1405e1a00`) [code][lua] |
| 46 | `0x03B3` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03B3-FriendshipAddByIdentity.md](0x03B3-FriendshipAddByIdentity.md) — `AddByUnit`/`AddByGroupIndex`/`AddBySuggested`/`SetType` & target `/friend`/`/ignore`/`/rival` (`FUN_1405de590`, sel 11) [code][lua][table] |
| 47 | `0x03B4` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03B4-FriendshipAddByName.md](0x03B4-FriendshipAddByName.md) — `FriendshipLib.AddByName` & `/friend`/`/ignore`/`/rival <name>` (`FUN_1405de4d0`, sel 11) [code][lua][table] |
| 48 | `0x03B5` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03B5-FriendshipAdded.md](0x03B5-FriendshipAdded.md) — adds `CharacterFriendEntry`; fires `FriendshipAdd` (`FUN_1405dfe00`) [code][lua] |
| 49 | `0x03B7` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03B7-FriendshipSetAutoResponseMessages.md](0x03B7-FriendshipSetAutoResponseMessages.md) — `SetAutoResponseMessages`, `/afk` & `/dnd` auto-reply strings (`FUN_1405de2e0` / `FUN_1405df560`, sel 11) [code][lua][table] |
| 50 | `0x03BA` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03BA-FriendshipInvitesSnapshot.md](0x03BA-FriendshipInvitesSnapshot.md) — incoming `CharacterFriendInvite[]`; fires `FriendshipInvitesRecieved` (`FUN_1405e05d0`) [code][lua] |
| 51 | `0x03BB` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03BB-FriendshipInviteRemoved.md](0x03BB-FriendshipInviteRemoved.md) — removes character invite; fires `FriendshipInviteRemoved` (`FUN_1405e08f0`) [code][lua] |
| 52 | `0x03BC` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03BC-FriendshipInviteRespond.md](0x03BC-FriendshipInviteRespond.md) — `FriendshipLib.RespondToInvite` & `/friendAccept*`/`/friendDecline*` (`FUN_1405de7a0`, sel 11) [code][lua][table] |
| 53 | `0x03BD` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03BD-FriendshipInvitesMarkSeen.md](0x03BD-FriendshipInvitesMarkSeen.md) — flushes `FriendshipLib.InviteMarkSeen` UUID batch (`FUN_1405df820`, sel 11) [code][lua] |
| 54 | `0x03BE` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03BE-FriendshipSnapshot.md](0x03BE-FriendshipSnapshot.md) — login snapshot of `CharacterFriendEntry[]`; fires `FriendshipLoaded` (`FUN_1405dfab0`) [code][lua] |
| 55 | `0x03BF` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03BF-FriendshipGetLocationsRequest.md](0x03BF-FriendshipGetLocationsRequest.md) — `FriendshipLib.GetLocations` zone poll (`FUN_1405de9c0`, sel 11) [code][lua] |
| 56 | `0x03C0` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03C0-FriendshipLocationsResponse.md](0x03C0-FriendshipLocationsResponse.md) — updates friend zones & fires `FriendshipLocation` (`FUN_1405e09e0`) [code][lua] |
| 57 | `0x03C1` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03C1-FriendshipRemoveByIdentity.md](0x03C1-FriendshipRemoveByIdentity.md) — `FriendshipLib.Remove` & target `/unfriend`/`/unignore`/`/unrival` (`FUN_14070da00` / `FUN_1405e3190`, sel 11) [code][lua][table] |
| 58 | `0x03C2` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03C2-FriendshipRemoveByName.md](0x03C2-FriendshipRemoveByName.md) — named `/unfriend`, `/unignore` & `/unrival` (`FUN_1405e3190`, sel 11) [code][table] |
| 59 | `0x03C3` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03C3-FriendshipRemoved.md](0x03C3-FriendshipRemoved.md) — removes character social entry; fires `FriendshipRemove` & `FriendshipPostRemove` (`FUN_1405e04b0`) [code][lua] |
| 60 | `0x03C4` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03C4-FriendshipResult.md](0x03C4-FriendshipResult.md) — social result/error code; fires `FriendshipResult(strName, eResult)` (`1403f098f`) [code][lua] |
| 61 | `0x03C6` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03C6-FriendshipCharacterLevelUpdate.md](0x03C6-FriendshipCharacterLevelUpdate.md) — updates character friend level; fires `FriendshipUpdate` (`FUN_1405e02a0`) [code][lua] |
| 62 | `0x03C7` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03C7-FriendshipSetNoteByIdentity.md](0x03C7-FriendshipSetNoteByIdentity.md) — `FriendshipLib.SetNote` (`FUN_1405de700`, sel 11) [code][lua] |
| 63 | `0x03C8` | C2S | Stage 5: Character Friends / Ignore / Rivals | [0x03C8-FriendshipSetNoteByName.md](0x03C8-FriendshipSetNoteByName.md) — `/friendNote` (`FUN_1405e3940` -> `FUN_1405de650`, sel 11) [code][table] |
| 64 | `0x03C9` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03C9-FriendshipNoteUpdated.md](0x03C9-FriendshipNoteUpdated.md) — updates character friend `note`; fires `FriendshipUpdate` (`FUN_1405e0360`) [code][lua] |
| 65 | `0x03CA` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03CA-FriendshipOnlineStatusUpdate.md](0x03CA-FriendshipOnlineStatusUpdate.md) — updates character friend online/last-online state; fires `FriendshipUpdate` & `FriendshipUpdateOnline` (`FUN_1405e01d0`) [code][lua] |
| 66 | `0x03CB` | S2C | Stage 5: Character Friends / Ignore / Rivals | [0x03CB-FriendshipTypeUpdated.md](0x03CB-FriendshipTypeUpdated.md) — updates `friendship_type` (`0/1/3/4`); fires `FriendshipUpdate` (`FUN_1405e0080`) [code][lua] |

### 4.5 Batch 5 (79 opcodes, derived)

| # | Opcode | Dir | Stage | Spec & Binary Evidence |
|---:|---|---|---|---|
| 1 | `0x00B5` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x00B5-LootMasterAssign.md](0x00B5-LootMasterAssign.md) — `GameLib.AssignMasterLoot` (`FUN_140700b30`, sel 3) [code][lua] |
| 2 | `0x0100` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x0100-CountdownTimer.md](0x0100-CountdownTimer.md) — starts/cancels `10000` ms countdown (`GameFormula` `183`); fires `CountdownTick` (`FUN_1403cb990`) [code][lua][table] |
| 3 | `0x0406` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x0406-GroupSetFlags.md](0x0406-GroupSetFlags.md) — `ConvertToRaid`, `/pchangeToRaid`, `SetJoinRequestMethod`, `SetReferralMethod` (`FUN_140743d70` / `FUN_140601c10`, sel 11) [code][lua][table] |
| 4 | `0x0408` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x0408-GroupSetMemberFlags.md](0x0408-GroupSetMemberFlags.md) — `GroupLib.SetReady`, `/psetready`, role & permission setters (`FUN_140601d20` / `FUN_1407432c0`, sel 11) [code][lua][table] |
| 5 | `0x0410` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x0410-GroupFlagsChanged.md](0x0410-GroupFlagsChanged.md) — updates `group + 0x08` flags; fires `Group_FlagsChanged` (`FUN_140602ca0`) [code][lua] |
| 6 | `0x041D` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x041D-GroupInviteResult.md](0x041D-GroupInviteResult.md) — fires `Group_Invite_Result(strName, eResult)` (`FUN_140602180`) [code][lua] |
| 7 | `0x0422` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x0422-GroupJoinRequest.md](0x0422-GroupJoinRequest.md) — `GroupLib.Join` & `/join` (`FUN_1407427b0` / `FUN_14063bdc0`, sel 3) [code][lua][table] |
| 8 | `0x0424` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x0424-GroupJoinRequested.md](0x0424-GroupJoinRequested.md) — stores pending join request & fires `Group_JoinRequest(strName)` (`0x1403f051e`) [code][lua] |
| 9 | `0x0428` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x0428-GroupKick.md](0x0428-GroupKick.md) — `GroupLib.Kick` (`FUN_140742b40` -> `FUN_140601ad0`, sel 11) [code][lua] |
| 10 | `0x042B` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x042B-GroupLeave.md](0x042B-GroupLeave.md) — `LeaveGroup`/`/leave` (`0`) & `DisbandGroup`/`/disband` (`1`) (`FUN_140743070` / `FUN_140742af0`, sel 11) [code][lua][table] |
| 11 | `0x042E` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x042E-GroupSetLootRules.md](0x042E-GroupSetLootRules.md) — `GroupLib.SetLootRules` (`FUN_140743ff0`, sel 11) [code][lua] |
| 12 | `0x0432` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x0432-GroupSetTargetMarker.md](0x0432-GroupSetTargetMarker.md) — `Unit:SetTargetMarker`, `Unit:ClearTargetMarker`, `ClearAllTargetMarkers` (`FUN_1406020b0` / `FUN_140661770`, sel 3) [code][lua][table] |
| 13 | `0x0446` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x0446-GroupPromote.md](0x0446-GroupPromote.md) — `GroupLib.Promote` (`FUN_140742bd0` -> `FUN_140601b80`, sel 11) [code][lua] |
| 14 | `0x044A` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x044A-GroupReadyCheckStart.md](0x044A-GroupReadyCheckStart.md) — `GroupLib.ReadyCheck` (`FUN_140743c20` -> `FUN_140602020`, sel 11) [code][lua] |
| 15 | `0x044F` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x044F-GroupReferral.md](0x044F-GroupReferral.md) — stores pending referral & fires `Group_Referral(nMemberIdx, strName)` (`FUN_1406022c0`) [code][lua] |
| 16 | `0x0453` | C2S | Stage 6: L2-20 Groups & Master Loot | [0x0453-GroupRequestResponse.md](0x0453-GroupRequestResponse.md) — `GroupLib.AcceptRequest` & `DenyRequest` (`FUN_140742e10` / `FUN_140742ea0`, sel 3) [code][lua] |
| 17 | `0x0456` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x0456-GroupRequestResult.md](0x0456-GroupRequestResult.md) — fires `Group_Request_Result(strName, eResult, bIsJoin)` (`FUN_140602240`) [code][lua] |
| 18 | `0x045B` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x045B-GroupTargetMarkerSet.md](0x045B-GroupTargetMarkerSet.md) — updates group target marker (`TargetMarker.tbl` `1..8`); fires `Group_SetMark` (`FUN_1406014b0`) [code][lua][table] |
| 19 | `0x0462` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x0462-GroupMaxSizeChanged.md](0x0462-GroupMaxSizeChanged.md) — resizes group capacity `group + 0x50` (`GroupLib.GetGroupMaxSize`, `FUN_140602c30`) [code][lua] |
| 20 | `0x089F` | S2C | Stage 6: L2-20 Groups & Master Loot | [0x089F-LootItemLootable.md](0x089F-LootItemLootable.md) — sets drop `can_loot = 1` in `world + 0x7d90` (`FUN_1403db4a0`) [code] |
| 21 | `0x018C` | C2S | Stage 6: L1-15 P2P Trade | [0x018C-P2PTradeAcceptInvite.md](0x018C-P2PTradeAcceptInvite.md) — `P2PTrading.AcceptInvite` (`FUN_14074ae30`, sel 3) [code][lua] |
| 22 | `0x018D` | C2S | Stage 6: L1-15 P2P Trade | [0x018D-P2PTradeAddItem.md](0x018D-P2PTradeAddItem.md) — `P2PTrading.AddItem` (`FUN_14074af70` -> `FUN_1403a6b50`, sel 3) [code][lua] |
| 23 | `0x018E` | S2C | Stage 6: L1-15 P2P Trade | [0x018E-P2PTradeItemAdded.md](0x018E-P2PTradeItemAdded.md) — appends `516`-bit trade item to `trade + 0x18`, clears commits, fires `P2PTradeChange` (`0x1403eca70`) [code][lua][table] |
| 24 | `0x0190` | C2S | Stage 6: L1-15 P2P Trade | [0x0190-P2PTradeCommitToggle.md](0x0190-P2PTradeCommitToggle.md) — `CommitTrade` confirm button & `P2PTrading.UnCommit` (`FUN_1403a6e00` / `FUN_14074b160`, sel 3) [code][lua] |
| 25 | `0x0191` | C2S | Stage 6: L1-15 P2P Trade | [0x0191-P2PTradeDeclineInvite.md](0x0191-P2PTradeDeclineInvite.md) — `P2PTrading.DeclineInvite` (`FUN_14074aed0`, sel 3) [code][lua] |
| 26 | `0x0192` | C2S | Stage 6: L1-15 P2P Trade | [0x0192-P2PTradeInitiate.md](0x0192-P2PTradeInitiate.md) — `P2PTrading.InitiateTrade` (`FUN_14074ad70` -> `FUN_1403a6a40`, sel 3) [code][lua][table] |
| 27 | `0x0193` | S2C | Stage 6: L1-15 P2P Trade | [0x0193-P2PTradeInvite.md](0x0193-P2PTradeInvite.md) — allocates `world + 0x6718` & fires `P2PTradeInvite(unitInviter)` (`FUN_1403a6e60`) [code][lua] |
| 28 | `0x0194` | C2S | Stage 6: L1-15 P2P Trade | [0x0194-P2PTradeRemoveItem.md](0x0194-P2PTradeRemoveItem.md) — `P2PTrading.RemoveItem` (`FUN_14074b020` -> `FUN_1403a6c50`, sel 3) [code][lua] |
| 29 | `0x0195` | S2C | Stage 6: L1-15 P2P Trade | [0x0195-P2PTradeItemRemoved.md](0x0195-P2PTradeItemRemoved.md) — removes `item_unique_id` from `trade + 0x18`, clears commits, fires `P2PTradeChange` (`FUN_1403a6f10`) [code][lua] |
| 30 | `0x0196` | S2C | Stage 6: L1-15 P2P Trade | [0x0196-P2PTradeResult.md](0x0196-P2PTradeResult.md) — updates commit/active flags, fires `P2PTradeResult` (& `P2PCancelTrade` if `cancel_trade`) (`FUN_1403a6fa0`) [code][lua][table] |
| 31 | `0x0197` | C2S | Stage 6: L1-15 P2P Trade | [0x0197-P2PTradeSetMoney.md](0x0197-P2PTradeSetMoney.md) — `P2PTrading.SetMoney` (`FUN_14074b0c0` -> `FUN_1403a6ce0`, sel 3) [code][lua] |
| 32 | `0x00E8` | C2S | Stage 6: L1-20 Duels & PvP Flagging | [0x00E8-DuelAccept.md](0x00E8-DuelAccept.md) — `GameLib.AcceptDuel` (`FUN_140701150`, sel 3) [code][lua] |
| 33 | `0x00E9` | C2S | Stage 6: L1-20 Duels & PvP Flagging | [0x00E9-DuelDecline.md](0x00E9-DuelDecline.md) — `GameLib.DeclineDuel` (`FUN_140701180`, sel 3) [code][lua] |
| 34 | `0x00EA` | C2S | Stage 6: L1-20 Duels & PvP Flagging | [0x00EA-DuelForfeit.md](0x00EA-DuelForfeit.md) — `GameLib.ForfeitDuel` & `/forfeit`/`/surrender`/`/yield` (`FUN_1407011b0` / `FUN_14063e610`, sel 3) [code][lua][table] |
| 35 | `0x00EB` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x00EB-DuelErrorNotify.md](0x00EB-DuelErrorNotify.md) — posts localized duel error `0..17` to chat channel `10` (`FUN_1403cbb60`) [code][table] |
| 36 | `0x00EC` | C2S | Stage 6: L1-20 Duels & PvP Flagging | [0x00EC-DuelInitiate.md](0x00EC-DuelInitiate.md) — `GameLib.InitiateDuel` & `/duel` (`FUN_140701120` / `FUN_14063e5e0`, sel 3) [code][lua][table] |
| 37 | `0x0114` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x0114-DuelLeftArea.md](0x0114-DuelLeftArea.md) — fires `DuelLeftArea(10.0)` (`GameFormula` `953`, `FUN_14042cfb0`) [code][lua][table] |
| 38 | `0x0170` | C2S | Stage 6: L1-20 Duels & PvP Flagging | [0x0170-SetIgnoreDuelRequests.md](0x0170-SetIgnoreDuelRequests.md) — `GameLib.SetIgnoreDuelRequests` (`FUN_140701290`, sel 3) [code][lua] |
| 39 | `0x0893` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x0893-DuelAccepted.md](0x0893-DuelAccepted.md) — sets accepter `Pending` (`2`) & fires `DuelAccepted(5.0)` (`GameFormula` `896`, `0x1403ed338`) [code][lua][table] |
| 40 | `0x0894` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x0894-DuelFinished.md](0x0894-DuelFinished.md) — clears duel state, fires `DuelStateChanged`, posts victory/forfeit/decline/cancel chat (`FUN_1403de240`) [code][lua][table] |
| 41 | `0x0895` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x0895-DuelBegin.md](0x0895-DuelBegin.md) — sets `CodeEnumDuelState.Dueling` (`3`) & fires `DuelStateChanged` (`0x1403ed37b`) [code][lua] |
| 42 | `0x0896` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x0896-DuelRequest.md](0x0896-DuelRequest.md) — sets `Pending`/`WaitingToAccept` (`world + 0x6ee4`), fires `DuelStateChanged`, posts challenge chat (`FUN_1403ddec0`) [code][lua][table] |
| 43 | `0x0173` | C2S | Stage 6: L1-20 Duels & PvP Flagging | [0x0173-TogglePvpFlags.md](0x0173-TogglePvpFlags.md) — `GameLib.TogglePvpFlags` & `/pvp` (`FUN_140701090` / `FUN_1403b5ef0`, sel 3) [code][lua] |
| 44 | `0x08BD` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x08BD-UnitPvpFlagsUpdate.md](0x08BD-UnitPvpFlagsUpdate.md) — updates `unit + 0x15a8` PvP flags; fires `UnitPvpFlagsChanged(unit)` (`FUN_1403ddc60`) [code][lua] |
| 45 | `0x05B8` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05B8-MatchingEligibilityUpdate.md](0x05B8-MatchingEligibilityUpdate.md) — updates `DAT_140c65b98 + 0xa0` & `member + 0x98`; fires `MatchingEligibilityChanged` (`FUN_1405c41c0`) [code][lua] |
| 46 | `0x05D1` | C2S | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05D1-MatchVoteKickInitiate.md](0x05D1-MatchVoteKickInitiate.md) — `MatchingGameLib.InitiateVoteToKick` & `/votekick` (`FUN_1405c13d0`, sel 3) [code][lua][table] |
| 47 | `0x05D3` | C2S | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05D3-MatchVoteSurrenderInitiate.md](0x05D3-MatchVoteSurrenderInitiate.md) — `MatchingGameLib.InitiateVoteToSurrender` (`FUN_1405c1480`, sel 3) [code][lua] |
| 48 | `0x05D9` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05D9-MatchingPenaltyUpdate.md](0x05D9-MatchingPenaltyUpdate.md) — updates `16 x u32` deserter/decline penalties (`DAT_140c65b98 + 0x60`); fires `MatchingPenaltyUpdated` (`FUN_1405c0ad0`) [code][lua] |
| 49 | `0x05E5` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05E5-PvpDeathmatchPoolUpdate.md](0x05E5-PvpDeathmatchPoolUpdate.md) — updates `tLivesRemaining[1..2]`; fires `PVPDeathmatchPoolUpdated` (`0x1403efa1f`) [code][lua][table] |
| 50 | `0x05E6` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05E6-MatchingPvpInactivityAlert.md](0x05E6-MatchingPvpInactivityAlert.md) — fires `MatchingPvpInactivityAlert(nRemainingTimeMs)` (`0x1403ef8ac`) [code][lua] |
| 51 | `0x05E7` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05E7-PvpKillNotification.md](0x05E7-PvpKillNotification.md) — resolves killer/victim names & fires `PvpKillNotification` (`FUN_1405c26a0`) [code][lua][table] |
| 52 | `0x05E8` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05E8-PvpMatchStateInit.md](0x05E8-PvpMatchStateInit.md) — sets `eMyTeam`, `eState`, `elapsed_ms`; fires `PVPMatchStateUpdated` (`FUN_1405c18d0`) [code][lua][table] |
| 53 | `0x05E9` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05E9-PvpMatchFinished.md](0x05E9-PvpMatchFinished.md) — sets `Finished` (`3`) & team deltas; fires `PVPMatchFinished` (`FUN_1405c1a30`) [code][lua][table] |
| 54 | `0x05EA` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05EA-PvpMatchStateUpdate.md](0x05EA-PvpMatchStateUpdate.md) — updates `PVPGameState` & timer; fires `PVPMatchStateUpdated` (`FUN_1405c18d0`) [code][lua][table] |
| 55 | `0x05EE` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x05EE-PvpMatchTeamInfo.md](0x05EE-PvpMatchTeamInfo.md) — populates `tTeams[1..2]` names & `nRating`; fires `PVPMatchTeamInfoUpdated` (`FUN_1405c1950`) [code][lua] |
| 56 | `0x0600` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0600-MatchRoleCheckMemberNotice.md](0x0600-MatchRoleCheckMemberNotice.md) — posts `'$1n has selected: $2n'` / `'$1n has not selected a role.'` role-check chat (`FUN_1405c0f00`) [code][table] |
| 57 | `0x060A` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x060A-MatchQueueDebugDump.md](0x060A-MatchQueueDebugDump.md) — prints queued-player dump for `map_id` to chat channel `3` (`FUN_1405c3f50`) [code] |
| 58 | `0x060D` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x060D-MatchVoteKickCanceled.md](0x060D-MatchVoteKickCanceled.md) — clears vote-kick state, fires `MatchVoteKickEnd`, posts `'Vote kick canceled.'` (`FUN_1405c1ea0`) [code][lua][table] |
| 59 | `0x0612` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0612-MatchVoteKickFailed.md](0x0612-MatchVoteKickFailed.md) — clears vote-kick state, fires `MatchVoteKickEnd`, posts `'Vote kick failed.'` (`FUN_1405c1f00`) [code][lua][table] |
| 60 | `0x0614` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0614-MatchVoteKickBegin.md](0x0614-MatchVoteKickBegin.md) — stores vote-kick target, fires `MatchVoteKickBegin`, posts `'Vote to kick $1n initiated.'` (`FUN_1405c1cb0`) [code][lua][table] |
| 61 | `0x0616` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0616-MatchVoteKickResult.md](0x0616-MatchVoteKickResult.md) — posts vote-kick error or cooldown (`0x634f9`/`0x66d3a`) to system chat (`FUN_1405c1ab0`) [code][table] |
| 62 | `0x0617` | C2S | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0617-MatchCastVoteKick.md](0x0617-MatchCastVoteKick.md) — `MatchingGameLib.CastVoteKick` (`FUN_140769500`, sel 3) [code][lua] |
| 63 | `0x061A` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x061A-MatchVoteKickSucceeded.md](0x061A-MatchVoteKickSucceeded.md) — clears vote-kick state, fires `MatchVoteKickEnd`, posts `'Vote kick succeeded.'` (`FUN_1405c1f60`) [code][lua][table] |
| 64 | `0x061F` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x061F-MatchVoteSurrenderEnd.md](0x061F-MatchVoteSurrenderEnd.md) — clears surrender vote, fires `MatchVoteSurrenderEnd`, posts `'Vote surrender/disband failed.'` (`FUN_1405c2310`) [code][lua][table] |
| 65 | `0x0621` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0621-MatchVoteSurrenderBegin.md](0x0621-MatchVoteSurrenderBegin.md) — sets surrender vote active, fires `MatchVoteSurrenderBegin`, posts chat notice (`FUN_1405c21d0`) [code][lua][table] |
| 66 | `0x0623` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0623-MatchVoteSurrenderResult.md](0x0623-MatchVoteSurrenderResult.md) — caches surrender cooldown & posts error/cooldown to system chat (`FUN_1405c1fc0`) [code][table] |
| 67 | `0x0624` | C2S | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0624-MatchCastVoteSurrender.md](0x0624-MatchCastVoteSurrender.md) — `MatchingGameLib.CastVoteSurrender` (`FUN_1407695b0`, sel 3) [code][lua] |
| 68 | `0x0628` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0628-MatchingAverageWaitTimeUpdate.md](0x0628-MatchingAverageWaitTimeUpdate.md) — updates `DAT_140c65b98 + 0x20` wait time; fires `MatchingAverageWaitTimeUpdated` (`FUN_1405c0e00`) [code][lua] |
| 69 | `0x0958` | S2C | Stage 6: L6+ Battlegrounds & Matchmaking | [0x0958-WarplotBattleStateUpdate.md](0x0958-WarplotBattleStateUpdate.md) — updates Warplot plug health/tiers (`GetWarplotBattleState`); fires `WarplotBattleStateChanged` (`FUN_1405c16d0`) [code][lua] |
| 70 | `0x00C1` | S2C | Stage 6: L1-20 Duels & World Events | [0x00C1-DuelCancelWarning.md](0x00C1-DuelCancelWarning.md) — fires `DuelCancelWarning()` (`0x1403ed2f3`, `Duel.lua`) [code][lua] |
| 71 | `0x00D3` | S2C | Stage 6: L6-20 Instances & World Events | [0x00D3-HideInstanceGameModeDialog.md](0x00D3-HideInstanceGameModeDialog.md) — fires `HideInstanceGameModeDialog(false)` (`0x1403ef82c`, `InstanceSettings.lua`) [code][lua] |
| 72 | `0x00FE` | S2C | Stage 6: L1-20 Duels & World Events | [0x00FE-CharacterFlagsUpdate.md](0x00FE-CharacterFlagsUpdate.md) — updates `world + 0x6328` (`0x08` = `IsIgnoringDuelRequests`); fires `CharacterFlagsUpdated` (`0x1403ef871`) [code][lua] |
| 73 | `0x013D` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x013D-PvpFlagCooldownClear.md](0x013D-PvpFlagCooldownClear.md) — clears `world + 0x6de8` PvP unflag timer; fires `UnitPvpFlagsChanged(playerUnit)` (`0x1403efcae`) [code][lua] |
| 74 | `0x013E` | S2C | Stage 6: L1-20 Duels & PvP Flagging | [0x013E-PvpFlagCooldownSet.md](0x013E-PvpFlagCooldownSet.md) — sets `world + 0x6de8` (`GetPvpFlagInfo().nCooldown`); fires `UnitPvpFlagsChanged(playerUnit)` (`0x1403efc72`) [code][lua] |
| 75 | `0x014D` | S2C | Stage 6: L6-20 Instances & World Events | [0x014D-RepairItemCompleted.md](0x014D-RepairItemCompleted.md) — fires `RepairItemCompleted()` (`0x1403ed28c`) [code] |
| 76 | `0x0153` | C2S | Stage 6: L6-20 Instances & World Events | [0x0153-ResetSingleInstance.md](0x0153-ResetSingleInstance.md) — `GameLib.ResetSingleInstance` (`FUN_1407017d0`, sel 3) [code][lua] |
| 77 | `0x0154` | S2C | Stage 6: L6-20 Instances & World Events | [0x0154-InstanceResetError.md](0x0154-InstanceResetError.md) — fires `OnInstanceResetResult(false)` (`0x1403ef802`, `InstanceSettings.lua`) [code][lua] |
| 78 | `0x0158` | S2C | Stage 6: L6-20 Instances & World Events | [0x0158-ShowInstanceRestrictedDialog.md](0x0158-ShowInstanceRestrictedDialog.md) — fires `ShowInstanceRestrictedDialog()` (`0x1403ef850`, `InstanceSettings.lua`) [code][lua] |
| 79 | `0x0737` | S2C | Stage 6: L6-20 Instances & World Events | [0x0737-GenericMapNodeState.md](0x0737-GenericMapNodeState.md) — fires `GenericMapNodeEnabled` / `GenericMapNodeDisabled` (`GenericMapNode.tbl`, `0x1403ee75a`) [code][table] |

### 4.6 Batch 6 (72 opcodes, derived)

| # | Opcode | Dir | Stage | Spec & Binary Evidence |
|---:|---|---|---|---|
| 1 | `0x010C` | C2S | Stage 7: L12-20 Holomark & Guild Bank | [0x010C-ShowGuildHolomark.md](0x010C-ShowGuildHolomark.md) — `GameLib.ShowGuildHolomark` (`FUN_1403cc480`, sel 3, `Character.lua`) [code][lua] |
| 2 | `0x046F` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x046F-GuildBankItemAdded.md](0x046F-GuildBankItemAdded.md) — inserts `ItemRecord` in guild/warparty bank tab; fires `GuildBankItem` (`FUN_14057d190`) [code][lua] |
| 3 | `0x0470` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x0470-GuildBankItemRemoved.md](0x0470-GuildBankItemRemoved.md) — removes `item_guid` from guild bank; fires `GuildBankItem(..., true)` (`FUN_14057d370`) [code][lua] |
| 4 | `0x0471` | C2S | Stage 7: L12-20 Holomark & Guild Bank | [0x0471-GuildBankMoveItem.md](0x0471-GuildBankMoveItem.md) — bank-to-bank item move/split via `EndBankItemTransfer` (`FUN_14057f0b0`, sel 3) [code][lua] |
| 5 | `0x0473` | C2S | Stage 7: L12-20 Holomark & Guild Bank | [0x0473-GuildBankTransferItem.md](0x0473-GuildBankTransferItem.md) — deposit/withdraw item between inventory & guild bank (`FUN_14057f0b0`, sel 3) [code][lua] |
| 6 | `0x0476` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x0476-GuildBankItemStackUpdate.md](0x0476-GuildBankItemStackUpdate.md) — updates existing bank item `stack_count`; fires `GuildBankItem` (`FUN_14057d530`) [code][lua] |
| 7 | `0x0477` | C2S | Stage 7: L12-20 Holomark & Guild Bank | [0x0477-GuildBankOpenTab.md](0x0477-GuildBankOpenTab.md) — `Game.Guild:OpenBankTab` uncached tab request (`FUN_14057ee50`, sel 3) [code][lua] |
| 8 | `0x0478` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x0478-GuildBankTabCountUpdate.md](0x0478-GuildBankTabCountUpdate.md) — resizes unlocked bank tabs (`<= 10`, `128` slots); fires `GuildBankTabCount` (`FUN_14057d6e0`) [code][lua][table] |
| 9 | `0x0479` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x0479-GuildBankTabNamesUpdate.md](0x0479-GuildBankTabNamesUpdate.md) — updates `wstring[10]` bank tab names; fires `GuildBankTabRename` (`FUN_14057d5b0`) [code][lua] |
| 10 | `0x047A` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x047A-GuildBankTabSnapshot.md](0x047A-GuildBankTabSnapshot.md) — loads `ItemRecord[]` for bank tab; fires `GuildBankTab` (`FUN_14057cdc0`) [code][lua] |
| 11 | `0x0480` | S2C | Stage 7: L12-20 Circles & Guilds | [0x0480-GuildClassificationUpdate.md](0x0480-GuildClassificationUpdate.md) — updates `guild + 0x368` (`GetGuildClassification`); fires `GuildClassification` (`FUN_1405828a0`) [code][lua] |
| 12 | `0x0481` | C2S | Stage 7: L12-20 Circles & Guilds | [0x0481-GuildCreate.md](0x0481-GuildCreate.md) — `GuildLib.Create` Guild/Circle/Warparty/Community founding (`FUN_140584360` / `FUN_140584490`, sel 3) [code][lua] |
| 13 | `0x0487` | S2C | Stage 7: L12-20 Circles & Guilds | [0x0487-GuildEventLogAdded.md](0x0487-GuildEventLogAdded.md) — inserts `GuildEventLogEntry` in `guild + 0x338`; fires `GuildEventLogChange` (`FUN_14057e3c0`) [code][lua] |
| 14 | `0x0489` | S2C | Stage 7: L12-20 Circles & Guilds | [0x0489-GuildEventLogList.md](0x0489-GuildEventLogList.md) — delivers `GuildEventLogEntry[]`; fires `GuildEventLogChange` or `GuildBankLog` (`FUN_14057dbd0`) [code][lua] |
| 15 | `0x048A` | S2C | Stage 7: L12-20 Circles & Guilds | [0x048A-GuildEventLogRemoved.md](0x048A-GuildEventLogRemoved.md) — removes `event_id` from `guild + 0x338`; fires `GuildEventLogChange` (`FUN_140582790`) [code][lua] |
| 16 | `0x048B` | S2C | Stage 7: L12-20 Circles & Guilds | [0x048B-GuildFlagsUpdate.md](0x048B-GuildFlagsUpdate.md) — updates `guild + 0x14` (`GetFlags`); fires `GuildFlags` (`FUN_1405825e0`) [code][lua] |
| 17 | `0x048D` | S2C | Stage 7: L12-20 Circles & Guilds | [0x048D-GuildCurrencyAndInfluenceUpdate.md](0x048D-GuildCurrencyAndInfluenceUpdate.md) — updates influence, bank money & War Coins; fires `GuildInfluenceAndMoney` / `GuildWarCoinsChanged` (`FUN_14057cce0`) [code][lua] |
| 18 | `0x048F` | S2C | Stage 7: L12-20 Circles & Guilds | [0x048F-GuildInfoMessageUpdate.md](0x048F-GuildInfoMessageUpdate.md) — updates `guild + 0x228` (`GetInfoMessage`); fires `GuildInfoMessage` (`FUN_14057dae0`) [code][lua] |
| 19 | `0x0490` | C2S | Stage 7: L12-20 Circles & Guilds | [0x0490-GuildInviteRespond.md](0x0490-GuildInviteRespond.md) — `GuildLib.Accept` / `Decline` pending invite (`FUN_14075bcc0` / `FUN_14075bcf0`, sel 11) [code][lua] |
| 20 | `0x0491` | S2C | Stage 7: L12-20 Circles & Guilds | [0x0491-GuildInviteNotify.md](0x0491-GuildInviteNotify.md) — keeps the pending invite (guild id `DAT_140c7de48`) & fires `GuildInvite(strGuildName, strInvitorName, eGuildType, tFlags)` (`FUN_140583a20`) [code][lua] |
| 21 | `0x0493` | S2C | Stage 7: L12-20 Circles & Guilds | [0x0493-GuildJoined.md](0x0493-GuildJoined.md) — adds `CGuild` (`GuildInfo` + `self_member` + `withdraw_limits`); fires `GuildChange` (`FUN_140584190`) [code][lua] |
| 22 | `0x0495` | S2C | Stage 7: L12-20 Circles & Guilds | [0x0495-GuildLeft.md](0x0495-GuildLeft.md) — removes `CGuild` from `DAT_140c7de18`, leaves chat channels, fires `GuildChange` (`FUN_140584b00`) [code][lua] |
| 23 | `0x0497` | S2C | Stage 7: L12-20 Circles & Guilds | [0x0497-GuildSnapshot.md](0x0497-GuildSnapshot.md) — login snapshot of all `CGuild` memberships (`GuildLib.GetGuilds`); fires `GuildChange` (`FUN_140583ca0`) [code][lua] |
| 24 | `0x049F` | S2C | Stage 7: L12-20 Circles & Guilds | [0x049F-GuildRecruitmentAvailabilityUpdate.md](0x049F-GuildRecruitmentAvailabilityUpdate.md) — updates `guild + 0x37c` (`GetMyRecruitmentAvailability` = `flags & 2`) (`0x1403f045b`) [code][lua] |
| 25 | `0x04A0` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04A0-GuildRosterBatch.md](0x04A0-GuildRosterBatch.md) — upserts `GuildMemberEntry[]` chunk; fires `GuildRoster` when `is_final_batch = 1` (`FUN_14057c650`) [code][lua] |
| 26 | `0x04A1` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x04A1-GuildBankWithdrawUpdate.md](0x04A1-GuildBankWithdrawUpdate.md) — updates daily bank withdraw counters (`GuildBankWithdrawLimits`); fires `GuildBankWithdraw` (`FUN_14057d880`) [code][lua] |
| 27 | `0x04A2` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04A2-GuildMemberRemoved.md](0x04A2-GuildMemberRemoved.md) — removes member from roster & updates counts; fires `GuildMemberChange` (`FUN_140582630`) [code][lua] |
| 28 | `0x04A3` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04A3-GuildMemberUpdated.md](0x04A3-GuildMemberUpdated.md) — upserts `GuildMemberEntry` & member counts; fires `GuildMemberChange` (`FUN_14057cc70`) [code][lua] |
| 29 | `0x04A5` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04A5-GuildMessageOfTheDayUpdate.md](0x04A5-GuildMessageOfTheDayUpdate.md) — updates `guild + 0x220` (`GetMessageOfTheDay`); fires `GuildMessageOfTheDay` (`FUN_14057d9f0`) [code][lua] |
| 30 | `0x04A6` | C2S | Stage 7: L12-20 Circles & Guilds | [0x04A6-GuildModifyStandard.md](0x04A6-GuildModifyStandard.md) — `Game.Guild:Modify(tStandard)` holomark update (`FUN_14057e670`, sel 3) [code][lua] |
| 31 | `0x04A8` | C2S | Stage 7: L12-20 Holomark & Guild Bank | [0x04A8-GuildBankTransferMoney.md](0x04A8-GuildBankTransferMoney.md) — `DepositMoney` (`< 0`) & `WithdrawMoney` (`> 0`) (`FUN_14057fb20`, sel 3) [code][lua] |
| 32 | `0x04AC` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04AC-GuildNameplateChange.md](0x04AC-GuildNameplateChange.md) — sets active nameplate guild (`guild + 0x300`); fires `GuildNameplateChange` (`FUN_1405842c0`) [code][lua] |
| 33 | `0x04AE` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04AE-UnitGuildNameplateChanged.md](0x04AE-UnitGuildNameplateChanged.md) — updates `unit + 0x90`/`+0x98` guild tag & type; fires `UnitGuildNameplateChanged` (`FUN_14045b940`) [code][lua] |
| 34 | `0x04AF` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04AF-GuildRenamed.md](0x04AF-GuildRenamed.md) — updates `guild + 0x08` name & chat channels; fires `GuildName` (`FUN_14057c6e0`) [code][lua] |
| 35 | `0x04B2` | C2S | Stage 7: L12-20 Circles & Guilds | [0x04B2-GuildActivatePerk.md](0x04B2-GuildActivatePerk.md) — `Game.Guild:ActivatePerk` (`FUN_14057fc00`, op `0x1a`, sel 3) [code][lua][table] |
| 36 | `0x04B3` | C2S | Stage 7: L12-20 Holomark & Guild Bank | [0x04B3-GuildRenameBankTab.md](0x04B3-GuildRenameBankTab.md) — `Game.Guild:RenameBankTab` (`FUN_14057f920`, op `0x16`, sel 3) [code][lua] |
| 37 | `0x04B6` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04B6-GuildPerkActivated.md](0x04B6-GuildPerkActivated.md) — records active `GuildPerk.tbl` deadline in `guild + 0x240`; fires `GuildPerkActivated` (`FUN_14057d970`) [code][lua][table] |
| 38 | `0x04BA` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04BA-GuildPerkDeactivated.md](0x04BA-GuildPerkDeactivated.md) — removes `perk_id` from `guild + 0x240`; fires `GuildPerkDeactivated` (`FUN_140582720`) [code][lua][table] |
| 39 | `0x04BD` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04BD-GuildPerkUnlocked.md](0x04BD-GuildPerkUnlocked.md) — sets `perk_id` bit in `guild + 0x210` bitmap; fires `GuildPerkUnlocked` (`FUN_14057d900`) [code][lua][table] |
| 40 | `0x04C1` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04C1-GuildPvpStatsUpdate.md](0x04C1-GuildPvpStatsUpdate.md) — updates `guild + 0x1fc..+0x208` (`GetPvpRatings`); fires `GuildPvp` (`FUN_1405826b0`) [code][lua] |
| 41 | `0x04C3` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04C3-GuildQueueStateChanged.md](0x04C3-GuildQueueStateChanged.md) — updates `guild + 0x230` (`GetQueueState`), posts queue chat, fires `GuildQueueStateChanged` (`FUN_14057c970`) [code][lua][table] |
| 42 | `0x04C5` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04C5-GuildRanksUpdate.md](0x04C5-GuildRanksUpdate.md) — replaces `GuildRankData[10]` (`GetRanks`); fires `GuildRankChange` (`FUN_14057c830`) [code][lua] |
| 43 | `0x04C9` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04C9-GuildResult.md](0x04C9-GuildResult.md) — fires `GuildResult(guild, strName, nRank, eResult)` (`FUN_140582560`) [code][lua] |
| 44 | `0x04CA` | S2C | Stage 7: L12-20 Holomark & Guild Bank | [0x04CA-GuildBankResult.md](0x04CA-GuildBankResult.md) — secondary `GuildResult(guild, strName, nRank, eResult)` channel (`FUN_140582560`) [code][lua] |
| 45 | `0x04CF` | C2S | Stage 7: L12-20 Circles & Guilds | [0x04CF-GuildSetStandard.md](0x04CF-GuildSetStandard.md) — `Game.Guild:SetStandard(tStandard)` (`FUN_140698880`, sel 3) [code][lua] |
| 46 | `0x04D0` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04D0-GuildStandardChanged.md](0x04D0-GuildStandardChanged.md) — updates `guild + 0x1a8` (`GetStandard`); fires `GuildStandard` (`FUN_140590a90`) [code][lua] |
| 47 | `0x04D4` | S2C | Stage 7: L12-20 Circles & Guilds | [0x04D4-UnitGuildMembershipsUpdate.md](0x04D4-UnitGuildMembershipsUpdate.md) — replaces `unit + 0xa0` (`IsUnitMember`) `u64[]` list; fires `UnitMemberOfGuildChange` (`FUN_140584240`) [code][lua] |
| 48 | `0x024D` | S2C | Stage 7: L14+ Housing Community | [0x024D-CommunityRenameResult.md](0x024D-CommunityRenameResult.md) — server reply to `0x0788 RenameCommunity`; fires `CommunityRenameResult` (`FUN_1404bbfc0`) [code][lua] |
| 49 | `0x0093` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0093-CancelCommodityOrder.md](0x0093-CancelCommodityOrder.md) — `CommodityOrder:Cancel` (`FUN_1406a1270`, sel 3) [code][lua] |
| 50 | `0x0094` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0094-CancelItemAuction.md](0x0094-CancelItemAuction.md) — `ItemAuction:Cancel` (`FUN_1406a20c0`, sel 3) [code][lua] |
| 51 | `0x024A` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x024A-CommodityOrderFilledPartial.md](0x024A-CommodityOrderFilledPartial.md) — fires `CommodityAuctionFilledPartial(order, nFilledCount)` (`0x1403f0c74`) [code][lua] |
| 52 | `0x024B` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x024B-CommodityOrderRemoved.md](0x024B-CommodityOrderRemoved.md) — fires `CommodityAuctionRemoved(eAuctionEventType, orderRemoved)` (`0x1403f0c43`) [code][lua] |
| 53 | `0x024C` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x024C-CommodityInfoResults.md](0x024C-CommodityInfoResults.md) — order-book stats (`{1, 10, 50}` price tiers) & orders; fires `CommodityInfoResults` (`FUN_14042a7b0`) [code][lua] |
| 54 | `0x0269` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0269-RequestCREDDExchangeInfo.md](0x0269-RequestCREDDExchangeInfo.md) — `CREDDExchangeLib.RequestExchangeInfo` (`FUN_1407123c0`, sel 3) [code][lua] |
| 55 | `0x03E6` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x03E6-RequestCommodityInfo.md](0x03E6-RequestCommodityInfo.md) — `MarketplaceLib.RequestCommodityInfo(nItemId)` (`FUN_14075f0d0`, sel 3) [code][lua] |
| 56 | `0x03EC` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x03EC-RequestOwnedCommodityOrders.md](0x03EC-RequestOwnedCommodityOrders.md) — `MarketplaceLib.RequestOwnedCommodityOrders` (`FUN_14075f110`, sel 3) [code][lua] |
| 57 | `0x03ED` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x03ED-RequestOwnedItemAuctions.md](0x03ED-RequestOwnedItemAuctions.md) — `MarketplaceLib.RequestOwnedItemAuctions` (`FUN_1407607f0`, sel 3) [code][lua] |
| 58 | `0x055E` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x055E-PlaceItemAuctionBid.md](0x055E-PlaceItemAuctionBid.md) — `ActionConfirmButton` bid/buyout on `ItemAuction` (`FUN_1406a0740`, sel 3) [code][lua] |
| 59 | `0x055F` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x055F-ItemAuctionBidPosted.md](0x055F-ItemAuctionBidPosted.md) — fires `ItemAuctionBidPosted(aucCurr)` (`0x1403f0d09`) [code][lua] |
| 60 | `0x0560` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0560-ItemAuctionBidResult.md](0x0560-ItemAuctionBidResult.md) — fires `ItemAuctionBidResult(eAuctionPostResult, aucCurr)` (`0x1403f0d55`) [code][lua] |
| 61 | `0x0561` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0561-ItemAuctionExpired.md](0x0561-ItemAuctionExpired.md) — fires `ItemAuctionExpired(aucCurr)` (`0x1403f0cf3`) [code][lua] |
| 62 | `0x0562` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0562-ItemAuctionOutbid.md](0x0562-ItemAuctionOutbid.md) — fires `ItemAuctionOutbid(aucCurr)` (`0x1403f0cc7`) [code][lua] |
| 63 | `0x0563` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0563-ItemAuctionSearchResults.md](0x0563-ItemAuctionSearchResults.md) — page of `ItemAuctionRecord[]`; fires `ItemAuctionSearchResults(nPage, nTotalResults, arAuctions)` (`FUN_14042b880`) [code][lua] |
| 64 | `0x0564` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0564-ItemAuctionWon.md](0x0564-ItemAuctionWon.md) — fires `ItemAuctionWon(aucCurr)` (`0x1403f0cdd`) [code][lua] |
| 65 | `0x0565` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x0565-ItemAuctionCancelResult.md](0x0565-ItemAuctionCancelResult.md) — fires `ItemCancelResult(eAuctionPostResult, aucCurr)` (`0x1403f0d1f`) [code][lua] |
| 66 | `0x064C` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x064C-OwnedCommodityOrders.md](0x064C-OwnedCommodityOrders.md) — delivers owned `CommodityOrderRecord[]`; fires `OwnedCommodityOrders` (`FUN_14042b610`) [code][lua][table] |
| 67 | `0x064D` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x064D-OwnedItemAuctions.md](0x064D-OwnedItemAuctions.md) — delivers owned/bid `ItemAuctionRecord[]`; fires `OwnedItemAuctions` (`FUN_14042b770`) [code][lua] |
| 68 | `0x06DA` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x06DA-PostCommodityOrder.md](0x06DA-PostCommodityOrder.md) — `ActionConfirmButton` submit `CommodityOrderRecord` (`FUN_1406a0570`, sel 3) [code][lua] |
| 69 | `0x06DB` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x06DB-PostCommodityOrderResult.md](0x06DB-PostCommodityOrderResult.md) — fires `PostCommodityOrderResult(eAuctionPostResult, orderSource, nActualCost)` (`FUN_14042b720`) [code][lua] |
| 70 | `0x06DC` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x06DC-PostItemAuction.md](0x06DC-PostItemAuction.md) — `ActionConfirmButton` list item on Auction House (`FUN_140519a00`, sel 3) [code][lua] |
| 71 | `0x06DD` | S2C | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x06DD-PostItemAuctionResult.md](0x06DD-PostItemAuctionResult.md) — fires `PostItemAuctionResult(eAuctionPostResult, aucCurr)` (`0x1403f0d36`) [code][lua] |
| 72 | `0x07DC` | C2S | Stage 7: L12-20 Commodities, Auctions & CREDD | [0x07DC-RequestItemAuctions.md](0x07DC-RequestItemAuctions.md) — `MarketplaceLib.RequestItemAuctionsByFamily/Category/Type/Items` (`FUN_14075fd90`, sel 3) [code][lua] |
