---
opcode: 0x056C
name: ItemMultipliers
direction: S2C
client_functions:
  read: FUN_1400a3d50
  handler: FUN_1403b8540 (world dispatcher case 0x1403eef84)
  uses: FUN_14056aa20, FUN_14056a430
status: derived
date: 2026-11-19
---

# 0x056C ItemMultipliers (S2C)

Replaces an item's `unknown_8` (`item + 0x70`), `unknown_28` (`item + 0xB0`), `unknown_70` (`item + 0x90`), and `multipliers` (`item + 0x98..+0xAC`), rebuilds per-instance stats, and fires `ItemModified(item)` `[code]`.

**Where in the flow:** in world: an item's crafted/custom stat multipliers are updated in place `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, looked up via `FUN_1403acbb0`) `[code]` |
| 1 | 64 | u64 | `unknown_8` | 64-bit word stored at `item + 0x70` (`+0x08`, `ItemRecord.unknown_8`) `[code][unproven]` |
| 2 | 64 | u64 | `unknown_10` | packed per-instance stat/special roll stored at `item + 0xB0` (`+0x10`, `ItemRecord.unknown_28`) `[code][unproven]` |
| 3 | 18 | bits | `unknown_18` | 18-bit ID stored at `item + 0x90` (`+0x18`, `ItemRecord.unknown_70`; `[inferred]` crafted `TradeSkillSchematic2.tbl` ID) `[code][unproven]` |
| 4 | 3 | bits | `multiplier_count` | number of `multipliers` (`+0x1C`, `FUN_14006be30`, `0..5` -> `item + 0x94`) `[code]` |
| 5 | multiplier_count x 32 | f32[multiplier_count] | `multipliers` | raw `multiplier_count x 4` bytes (`*(+0x20)`, `FUN_140337160`) stored as `f32` at `item + 0x98..+0xAC`; remaining slots up to 5 default to `1.0f` `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b8540` calls `FUN_14056aa20` / `FUN_14056a430` and fires `ItemModified(item)` (`"O"`) when the rebuild succeeds (clearing `item + 0x70` and `item + 0xB0` on failure) `[code]`.

## Evidence

- Registry entry: opcode 1388 (`struct_size = 40`, `read = FUN_1400a3d50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a3d50`, `FUN_1403ec6a0` at `0x1403eef84`, `FUN_1403b8540`, `FUN_14056aa20`) matched all 6 wire fields field-for-field. Kept `status: derived` because `unknown_8`, `unknown_10`, and `unknown_18` retain `[unproven]` semantics.
