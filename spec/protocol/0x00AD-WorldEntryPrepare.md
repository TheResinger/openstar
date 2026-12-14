---
opcode: 0x00AD
name: WorldEntryPrepare
direction: S2C
client_functions:
  read: FUN_14007e9e0 (nested FUN_1400ab810)
  dispatcher: 0x1403eee2c (in-world)
  handlers: FUN_140022480 (character_select state 4 -> 5), FUN_1403b6de0 (in-world world change)
  uses: FUN_1403e70d0, FUN_1403d9590, FUN_140033e00, FUN_1400360f0, FUN_1404a5f90, FUN_1405fe120, FUN_140575c50, FUN_1403e5ae0, FUN_1403baba0, FUN_1403bf780, FUN_1403b7f50, FUN_1403c2230, FUN_1403ba4a0, FUN_14053b3c0
status: derived
date: 2026-11-20
---

# 0x00AD WorldEntryPrepare (S2C)

Starts loading a world map at the supplied coordinates — either entering the world from character select (`FUN_140022480`) or changing worlds/instances while already in `world` (`FUN_1403b6de0`) `[code]`.

**Where in the flow:** `character_select -> world` (answer to [0x07DD CharacterSelect](0x07DD-CharacterSelect.md)) AND `world -> world` (in-world transfer / instance transition) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `unknown_0` | `World.tbl` world ID (`+0x00`), passed as the world key to `FUN_1403e70d0` `[code][table]` |
| 1 | 5 x 32 | f32[5] | `unknown_4` | five `f32` values read via `FUN_1400ab810` (`+0x04..+0x14`); `[0..2]` are `(x, y, z)` world coordinates passed to `FUN_1403e70d0`, while `[3..4]` (`+0x10`, `+0x14`) are unread by both handlers `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- **Character-select handler (`FUN_140022480`, state `4` only):** copies the 6 dwords to `character_select + 0x1C8..+0x1DC`, constructs the world client (`FUN_140033e00` / `FUN_140034330` -> `FUN_1403e7ea0` -> `FUN_1403e70d0` on the existing realm connection), and advances state `4 -> 5` `[code]`.
- **In-world handler (`FUN_1403b6de0`, world dispatcher `0x1403eee2c`):** reuses the existing `CWorld` (`DAT_140c65898`, preserving `CUIManager` `world + 0x7340`, all 6 HUD strata, loaded Lua addons, `CDatacubeManager` `DAT_140c659b0`, `CZoneCompletionManager` `DAT_140c65a20`, `world + 0x1bf0` player faction pointer, `CMatchingManager`, `CGroupManager`, `CCharacterNameCache`, inventory, quests, and LAS `world + 0x6dec` — so [0x00E0 ZoneCompletionSnapshot](0x00E0-ZoneCompletionSnapshot.md) need not be resent; `FUN_14053b3c0` clears only `world + 0x7550` subzone names) while tearing down world-scoped **and spell/ability** state:
  - Destroys every registered `CUnit` in `world + 0x6f30` via `FUN_1403d9590` and zeroes `world + 0x78` (`local_player`) and `world + 0x6490` (`controlled_unit`) `[code]`.
  - **Wipes client spell/ability containers:** `FUN_1403e5ae0` (`world + 0x7D10` cached `CSpell` instances), **`FUN_1403baba0` (`world + 0xAA8` `AbilityBook` RB-tree)**, `FUN_1403bf780` (`world + 0x1588` spell thresholds), **`FUN_1403b7f50` (`world + 0xA90` `location == 4` active ability list)**, `FUN_1403c2230` (`world + 0x10E8` floating bars), and `FUN_1403ba4a0` (`world + 0x1480` [0x0176](0x0176-ContextSpellShortcut.md) context shortcuts) `[code]`. **After [0x019B](0x019B-AssignLocalPlayer.md)** on the new map, the server **must** re-populate `world + 0xAA8` via [0x01A0 AbilityBook](0x01A0-AbilityBook.md), `world + 0xA90` via [0x0111 ItemAdd](0x0111-ItemAdd.md) (`location = 4, reason = 49` for LAS/mount abilities **and** unlocked class active innate `Spell4Base` IDs), and active stance via [0x019F StanceChanged](0x019F-StanceChanged.md) — and **must NEVER re-send [0x025E CharacterInitialize](0x025E-CharacterInitialize.md)** (which fires `"CharacterCreated"` into surviving `ClassResources.lua` with `self.xmlDoc == nil`, crashing `:646`; see [ui-lifecycle.md](../rules/ui-lifecycle.md)) `[code][table][lua]`.
  - Clears `CLootManager` (`FUN_1405fe120`), `CPublicEventClientManager` (`FUN_140575c50`), and `CHazardManager` (`FUN_1404a5f90(DAT_140c659a8)`), and resets `world + 0x6420 = 0` (`0x00F1` gate), `world + 0x6424 = 2` (`world_difficulty = None`), and `world + 0x7150 = 0` (`zone_id`) `[code]`.
  - Calls `FUN_1403e70d0(world, unknown_0, &unknown_4[0..2])`, which releases the old `CScene` (`world + 0x7248`) and physics controllers (`world + 0x6fc0..+0x6fe0`), creates a new `CScene` for `World.tbl[unknown_0]` (`FUN_140351a20` / `FUN_140353720`), seeds the 3D terrain chunk-streaming center `world + 0x7260..+0x7268` with `unknown_4[0..2]`, and clears `world + 0x7b48 = 0` `[code][table]`.
  - When `*(int *)(world + 0x28) != 4`, allocates and pushes a `0x500`-byte `CLoadScreen` (`FUN_140033e00` / `FUN_1400360f0` -> `FUN_140048100`), then emits Apollo events `PendingWorldRemovalCancel`, `P2PCancelTrade(1)`, and `ChangeWorld` (which invokes `Hazards:ClearInterface()` in `hazards.lua`, clearing any active underwater Breath or Hazard bars) `[code][lua]`.
- **Coordinate-matching requirement with `0x0262` and `0x019B`:** although `FUN_1403e70d0` seeds `world + 0x7260` from `unknown_4[0..2]`, [0x019B AssignLocalPlayer](0x019B-AssignLocalPlayer.md) (`FUN_1403b5ad0`) **overwrites `world + 0x7260` with `player + 0x11e0`**. Always send the exact same destination `(x, y, z)` in `0x00AD` and in the local player's post-`0x00AD` [0x0262](0x0262-RegisterWorldUnit.md) `SetPosition(..., blend = 0)` (with `SetMode(0)` and `SetState(0x101)` on dry land) so `world + 0x7260` stays inside `World.chunkBounds00..03` and does not open onto an unstreamed grey void; see [map-transfers.md](../rules/map-transfers.md) `[code][table]`.
- Once client assets finish loading (and [0x00F1 WorldSettings](0x00F1-WorldSettings.md) has set `world + 0x6420 = 1`), the client replies with [0x00F2 WorldLoaded](0x00F2-WorldLoaded.md) `[code]`.

## Evidence

- Registry entry: opcode 173 (`struct_size = 24`, `read = FUN_14007e9e0`), from `FUN_14006c290` at `0x14006c8f3` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c8f3`, `FUN_14007e9e0`, `FUN_1400ab810`, `FUN_140022480`, `FUN_1403ec6a0` at `0x1403eee2c`, `FUN_1403b6de0`) matched the 175-bit (`15 + 5 * 32`) layout field-for-field and added the previously omitted in-world handler `FUN_1403b6de0` (`ChangeWorld` / `PendingWorldRemovalCancel` / `P2PCancelTrade(1)`). Kept `status: derived` because the in-world handler was added in place and `unknown_4[3..4]` remain unread `[unproven]`.
