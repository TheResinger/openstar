---
opcode: 0x0985
name: GenericUnlockResult
direction: S2C
client_functions:
  read: FUN_14007fdc0
  handler: FUN_140452a30 (via FUN_140014f10 -> FUN_140452670, pregame and world)
status: derived
date: 2026-11-18
---

# 0x0985 GenericUnlockResult (S2C)

Reports the 3-bit outcome of consuming or activating a `GenericUnlock` item, displaying a localized message via Apollo event `GenericFloater` when in world.

**Where in the flow:** in world (and accepted in pregame): server response after consuming a multi-unlock / generic unlock item (including [0x0400 ConfirmPartialUnlockRequest](0x0400-ConfirmPartialUnlockRequest.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `result_code` | `0` = `AlreadyAcquired` (`LocalizedText` `0xba77b` `"This unlock has already been acquired."`), `1` = `Granted` (`0xba787` `"Unlock Granted!"`), `2` = `Invalid` (`0xba77c` `"This unlock is invalid."`), `3..7` = no floater |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3` bits), `FUN_140452a30` switch cases `0..2`, and `en-US.bin` strings `0xba77b` / `0xba787` / `0xba77c` are `[code][table]`-proven.
