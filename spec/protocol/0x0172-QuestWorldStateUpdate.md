---
opcode: 0x0172
name: QuestWorldStateUpdate
direction: S2C
client_functions:
  read: FUN_14008e670
  handler: 0x1403ef0e3 (inline in FUN_1403ec6a0)
  uses: FUN_1403e1400, FUN_1405f9e30, FUN_1405fbb10, 0x14049e610, FUN_1404a2100
status: derived
date: 2026-11-19
---

# 0x0172 QuestWorldStateUpdate (S2C)

Sets the controlled player's two 8-bit **plane bitmasks** on the client world object (`world + 0x6754` occupied plane mask and `world + 0x6758` visible plane mask), fires `ClientEvent` `eventTypeEnum == 9` (`DAT_140c65ba8 + 0x180`, e.g. *SpellSlinger Void Plane Sky*), and refreshes all active quests (`FUN_1405fbb10`). See [../rules/phasing.md](../rules/phasing.md) (`§3`) `[code][table]`.

*(Historical filename `QuestWorldStateUpdate` preserved for link stability; `0x0172` is the 8-bit plane-mask counterpart of [0x0171 PlayerPhaseMasks](0x0171-PlayerPhaseMasks.md) `[code][table]`.)*

**Where in the flow:** in world (Level 1+): sent when the player enters or leaves a secondary plane such as Spellslinger *Void Slip* (`SpellEffectType 133` `ChangePlane`, plane mask `0x04` -> `{4, 4}`, reverting to `{0, 0}` on exit) `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `occupied_plane_mask` | 8-bit bitmask of planes (`0..7`) the controlled player occupies; stored at `world + 0x6754` (`+0x00`, `FUN_14006c090(..., 8)`) `[code][table]` |
| 1 | 8 | u8 | `visible_plane_mask` | 8-bit bitmask of planes (`0..7`) visible to the controlled player; stored at `world + 0x6758` (`+0x04`, `FUN_14006c090(..., 8)`, tested by `0x14049e610`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u8` = 8-bit unsigned integer (total payload: 16 bits / 2 bytes after the `0x038C` inner header).

## Behaviour

- **Default state (`FUN_1403e1400`):** `CWorld` construction initializes both `*(u32*)(world + 0x6754) = 0` (`0x1403e2c8c` high dword) and `*(u32*)(world + 0x6758) = 0` (`0x1403e2c93`) `[code]`.
- **World dispatch handler (`0x1403ef0e3..0x1403ef124` in `FUN_1403ec6a0`):**
  1. Writes `*(u32*)(world + 0x6754) = msg->occupied_plane_mask` and `*(u32*)(world + 0x6758) = msg->visible_plane_mask` `[code]`.
  2. Calls `FUN_1405f9e30(DAT_140c65ba8, DAT_140c65ba8 + 0x180, 0)` (`ClientEvent.eventTypeEnum == 9`, Plane Change), which evaluates **`ClientEvent` `#137` (`WorldSky 394` exterior, `actionType = 0`) and `#183` (`WorldSky 394` interior+exterior, `actionType = 5`)** (*SpellSlinger Void Plane Sky*) and auto-reverts via `FUN_1405fa640` when returning to `{0, 0}` `[code][table]`.
  3. Calls `FUN_1405fbb10(*DAT_140c65b80)` to refresh active quest indicators `[code]`.
- **`PrerequisiteType 232` (`"Plane requirement not met"`, `0x14049e610` at `vtable + 0x288` in `FUN_1404a2100`):**
  - Executes **`TEST dword ptr [world + 0x6758], value`** (`0x14049e61c`), testing `visible_plane_mask` as a **direct bitmask** (unlike `PrerequisiteType 24/25`, which uses `BT` bit index on `world + 0x6750`): `comparison == 1` returns `(mask & value) != 0`; `comparison == 2` returns `(mask & value) == 0` `[code][table]`.
  - Used across `10` `Prerequisite.tbl` rows (`val = 1, 2, 4`), gating `ClientEvent` `#137`/`#183` (`Prereq #28187`, `cmp = 1, val = 4`), `Creature2.prerequisiteIdAnimState = 29468` (`cmp = 2, val = 4`), and `Spell4.prerequisiteIdCasterCast = 16018` (`cmp = 2, val = 4`, blocking non-Void casts during *Void Slip* `Spell 58428` / `58437..58444`) `[table]`.

## Confidence and open questions

- **High confidence (`[code][table]`):** `{8, 8}` wire layout, `{0, 0}` world initialization, `0x1403ef0e3` handler, `0x14049e610` (`PrerequisiteType 232` `'Plane requirement not met'`) `TEST` on `world + 0x6758`, `ClientEvent` `#137`/`#183` (`et == 9`), and `SpellEffectType 133` (`ChangePlane`).
- **Unproven (`[unproven]`):** Server-side consumers of `world + 0x6754` (`occupied_plane_mask`, unread on the client; `[candidate]` server AOI / combat plane occupancy matching `SpellEffectType 133` `dataBits00`).
