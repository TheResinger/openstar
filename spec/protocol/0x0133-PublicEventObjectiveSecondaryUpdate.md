---
opcode: 0x0133
name: PublicEventObjectiveSecondaryUpdate
direction: S2C
client_functions:
  read: FUN_14007a3a0
  handler: 0x1403ef423 -> vtable+0xf8 (FUN_1405f37e0)
  uses: FUN_1405f1820, FUN_14068de40
status: derived
date: 2026-11-19
---

# 0x0133 PublicEventObjectiveSecondaryUpdate (S2C)

Updates `notification_mode` (`PublicEventObjectiveNotificationMode` `0..5`, stored at `objective + 0x14` via `objective->vtable + 0x1c8 = FUN_1405f1820` and read by `PublicEventObjective:GetNotificationMode` `FUN_14068de40`) on an active `PublicEventObjective.tbl` row and fires `PublicEventObjectiveUpdate`.

**Where in the flow:** in world (Level 1+ Public Events): live objective urgency/notification mode update (`Normal`, `LowTime`, `Warn`, `Serious`, `Critical`, `Achieving`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `objective_id` | `PublicEventObjective.tbl` row ID (`+0x00`, `maxid = 5150`) |
| 1 | 32 | u32 | `notification_mode` | `PublicEventObjectiveNotificationMode` (`0..5`, passed to `objective->vtable + 0x1c8` `FUN_1405f1820` -> `objective + 0x14`, same field as `PublicEventObjectiveEntry.notification_mode`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`15 + 32 = 47` bits), `vtable + 0xf8` (`FUN_1405f37e0` -> `PublicEventObjectiveUpdate`), and `objective->vtable + 0x1c8` (`FUN_1405f1820` writing `objective + 0x14` read by `GetNotificationMode` `FUN_14068de40`) are `[code][table][lua]`-proven.
