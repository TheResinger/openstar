---
opcode: 0x01AC
name: ExperienceGained
direction: S2C
client_functions:
  read: FUN_1400819b0
  dispatcher: 0x1403eca0e
  handler: FUN_1403c8760
  uses: FUN_1404283d0
status: verified
date: 2026-11-19
---

# 0x01AC ExperienceGained (S2C)

Adds `total_xp` to the local player's cumulative XP (`world + 0x1678`, `GetXp()`), deducts `rested_xp` from the rested XP pool (`world + 0x1688`), and fires `ExperienceGained` and `UI_XPChanged` `[code]`.

**Where in the flow:** in world — when the local player earns character experience `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `total_xp` | total XP granted by this event, added to `world + 0x1678` (`+0x00`; when both `total_xp == 0` and `rested_xp == 0`, the message is ignored) `[code]` |
| 1 | 32 | u32 | `rested_xp` | rested-bonus portion subtracted from `world + 0x1688` (`+0x04`) `[code]` |
| 2 | 32 | u32 | `bonus_xp` | secondary bonus XP portion shown via type-6 floater `FUN_1404283d0` (`+0x08`) `[code]` |
| 3 | 32 | u32 | `reason` | XP reason code (`+0x0C`, passed as `eReason` and used to select localized reason strings `2..16`) `[code]` |
| 4 | 32 | u32 | `unit_id` | target/source unit ID for the XP floater (`+0x10`, passed as `unitTarget` in `ExperienceGained`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Emits `ExperienceGained(reason, unit, strText, 0, total_xp - bonus_xp - rested_xp)` (`"iUSii"`) for the base XP portion and `ExperienceGained(0x10, unit, strText, 0, rested_xp)` for the rested portion, plus `UI_XPChanged` `[code]`.
- Level-up is driven separately by [0x0938 UnitStatInteger](0x0938-UnitStatInteger.md) stat `10`, not by `0x01AC` `[code]`.

## Evidence

- Registry entry: opcode 428 (`struct_size = 20`, `read = FUN_1400819b0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400819b0`, `FUN_1403ec6a0` at `0x1403eca0e`, `FUN_1403c8760`, `FUN_1404283d0`) matched the 160-bit (`5 x 32`) layout and `ExperienceGained` / `UI_XPChanged` handling field-for-field. Promoted `status` from `derived` to `verified`.
