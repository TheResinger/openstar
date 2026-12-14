---
opcode: 0x019B
name: AssignLocalPlayer
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: FUN_1403b5ad0
  uses: FUN_1403d90d0, FUN_1403c9f30, FUN_1405e7330, FUN_1405a6580, FUN_1403baf90, FUN_1403badb0
status: derived
date: 2026-11-20
---

# 0x019B AssignLocalPlayer (S2C)

Binds an existing unit (`FUN_1403d90d0`) as the local player (`world + 0x78` and controlled unit `world + 0x6490`), zeroes the below-world report latch (`world + 0x1b80 = 0`), **overwrites the 3D terrain chunk-streaming focal point (`world + 0x7260..+0x7268`) with `player + 0x11e0..+0x11e8`** (`0x1403b5c05`), seeds camera yaw (`*(world + 0x71a0) + 0x34`) from `player + 0x12c0`, copies `player + 0x110` (`initial_faction_id`) into `world + 0x1bf0`, **rebuilds the class innate stance manager at `world + 0x6D90` via `FUN_1403c9f30(world, player->class_id)` -> `FUN_1405e7330` (initializing `stanceMgr + 0x30 = 4`, the unselected sentinel — the SOLE initializer of `world + 0x6D90` in `WildStar64.exe`)**, binds primary/unarmed attack spells (`FUN_1405a6580`), emits Apollo `PlayerChanged`, and auto-activates `tier = 1` across all 4 specs for any eligible `world + 0xAA8` entries (`FUN_1403baf90 -> FUN_1403badb0`) `[code][table]`. The assignment requires `world + 0x78 == NULL`, must find `unit_id` in the world index, and requires `player + 0x110 != NULL` `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Key passed to the world unit lookup (`FUN_1403d90d0`, `+0x00`) |
| 1 | 32 | u32 | `unknown_4` | Read from the wire (`+0x04`); unused by `FUN_1403b5ad0` |

The required order is **register local unit ([0x0262](0x0262-RegisterWorldUnit.md)) → 0x019B → [0x019F StanceChanged](0x019F-StanceChanged.md) & [0x0636](0x0636-SetControlledUnit.md)** — plus [0x025E](0x025E-CharacterInitialize.md) **at initial character login only** (never on in-world [0x00AD](0x00AD-WorldEntryPrepare.md) transfers, where [0x01A0](0x01A0-AbilityBook.md) + [0x0111](0x0111-ItemAdd.md) `location = 4` replace `0x025E`; see [ui-lifecycle.md](../rules/ui-lifecycle.md)) `[code][lua]`. Because `FUN_1403c9f30` destroys any previous `*(world + 0x6D90)` and resets `*(stanceMgr + 0x30) = 4`, sending `0x019F` *before* `0x019B` is either dropped (`world + 0x6D90 == NULL`) or overwritten by `0x019B` `[code]`.

> **Critical Map-Transfer Streaming Rule (`world + 0x7260`):** Because `FUN_1403b5ad0` unconditionally overwrites `world + 0x7260..+0x7268` (previously seeded from [0x00AD WorldEntryPrepare](0x00AD-WorldEntryPrepare.md)) with `player + 0x11e0..+0x11e8` (and `FUN_1403e8000`'s terrain raycast snap runs only offline when `world + 0x7928 == 0`), the local player's preceding `0x0262.entries_98` **must** include `SetPosition(dest_pos, blend = 0)` matching `0x00AD`. Otherwise `world + 0x7260` jumps to `{0, 0, 0}` or stale pre-teleport coordinates outside `World.chunkBounds00..03`, causing `CScene::IsTerrainReady` (`FUN_140368740`) to return `1` on an empty chunk list and dismiss the loading screen onto a grey void; see [map-transfers.md](../rules/map-transfers.md#22-mechanism-2-primary-0x00ad-trap-0x019b-assignlocalplayer-overwrites-world--0x7260-chunk-streaming-focal-point--fun_140368740-vacuously-reports-terrain-ready-codetable) `[code][table]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071981`, `FUN_14007a040`, `FUN_1403b5ad0`) matched the existing specification field-for-field. Left `status: derived` because `unknown_4` (`+0x04`) is unread in the client binary.
