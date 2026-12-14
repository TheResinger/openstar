---
opcode: 0x075C
name: UnitYell
direction: S2C
client_functions:
  read: FUN_140081120 (nested FUN_140080f80)
  handler: FUN_140641d80 (world dispatcher case 0x1403ee6dc)
  uses: FUN_1406416d0, FUN_140003890, FUN_140475ef0, FUN_140472ed0, FUN_1404835c0
status: verified
date: 2026-11-21
---

# 0x075C UnitYell (S2C)

Makes a unit (or fallback `Creature2.tbl` speaker when `unit_id` is not locally spawned) yell a `LocalizedMessage` on `NPCYell` (channel `21`) with speech bubble and voice-over `[code][table]`.

**Where in the flow:** in world: wide-area creature speech `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | LocalizedMessage | `message` | speech line and arguments (`+0x00..+0x17`, `FUN_140080f80`; see [LocalizedMessage](_STRUCTS.md#localizedmessage)) `[code]` |
| 1 | 32 | u32 | `unit_id` | yelling world unit ID (`+0x18`) `[code]` |
| 2 | 18 | bits | `creature_id` | fallback `Creature2.tbl` row ID (`+0x1C`, `FUN_1404835c0` on `DAT_140c65918`) supplying the sender name when `unit_id` is not locally spawned `[code][table]` |
| 3 | 32 | f32 | `bubble_seconds` | speech bubble duration in seconds (`+0x20`, `FUN_14006c1c0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- When `unit_id` is spawned: posts to channel `21` (`NPCYell`) with the unit's name, creates a bubble (`FUN_140475ef0`), and plays VO from the unit (`FUN_140472ed0`). When `unit_id` is unknown: posts to channel `21` using `creature_id`'s localized name and plays VO via `DAT_140c7dc80` `[code]`.

## Evidence

- Registry entry: opcode 1884 (`struct_size = 40`, `read = FUN_140081120`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140081120`, `FUN_140080f80`, `FUN_1403ec6a0` at `0x1403ee6dc`, `FUN_140641d80`, `FUN_1404835c0`, `FUN_1400b69f0`, `FUN_1400bd6c0`) matched all 4 wire fields (`LocalizedMessage + 32 + 18 + 32` bits, including `LocalizedArg.count`) and spawned/unspawned `NPCYell` dispatch field-for-field. Promoted to `status: verified`.
