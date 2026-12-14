---
opcode: 0x0362
name: QuestPeriodicReset
direction: S2C
client_functions:
  read: FUN_140084570
  dispatcher: 0x1403eed43
  handler: FUN_140611e30
  uses: FUN_140489aa0
status: derived
date: 2026-11-19
---

# 0x0362 QuestPeriodicReset (S2C)

Advances the periodic quest reset stamp (`DAT_140c65938`) and clears completed periodic quests for the reset cadences in `periods` `[code]`.

**Where in the flow:** in world — when a daily/weekly/periodic quest reset occurs while the player is online `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `periodic_reset_time` | new period stamp stored at `DAT_140c65938` (`+0x00`; ignored if equal to the existing `DAT_140c65938` value initialized by [0x035F](0x035F-QuestInit.md)) `[code]` |
| 1 | 4 | bits | `periods` | 4-bit reset mask (`+0x08`); bits `0x1, 0x2, 0x4, 0x8` are unpacked as four booleans passed to `FUN_140489aa0` and `QuestPeriodicReset` (exact server cadence per bit in `Quest2.questRepeatPeriodEnum` / `PeriodicQuestSetCategory.tbl` not proven from client alone) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Updates `DAT_140c65938`, resets periodic quest completion counters in `FUN_140489aa0`, and fires Apollo event `QuestPeriodicReset(b1, b2, b4, b8)` (`"bbbb"`) `[code]`.

## Evidence

- Registry entry: opcode 866 (`struct_size = 16`, `read = FUN_140084570`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084570`, `FUN_1403ec6a0` at `0x1403eed43`, `FUN_140611e30`, `FUN_140489aa0`) matched the 68-bit (`64 + 4`) layout and `QuestPeriodicReset` (`"bbbb"`) handling field-for-field. Kept `status: derived` because the exact cadence name of each bit in `periods` remains `[unproven]`.
