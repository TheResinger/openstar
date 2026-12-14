---
opcode: 0x03CD
name: FortunesFlipCardRequest
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_140729e50 (via FUN_1400161d0 selector 19)
status: derived
date: 2026-11-18
---

# 0x03CD FortunesFlipCardRequest (C2S)

Requests revealing one of the three drawn tarot/fortune cards (`0..2`) in Madam Fay's Fortunes. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes): sent in Fortunes UI state `8` (`FUN_140729e50`) when the player clicks an unflipped card (`0..2`); server replies with [0x03CF FortunesCardFlipUpdate](0x03CF-FortunesCardFlipUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `card_index` | 0-based fortune card index (`+0x00`, `0..2`, verified unflipped at `*(fortunes + 0x38 + card_index * 4) == 0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32` via `FUN_14007d000` / `FUN_14007d010`) and sender `FUN_140729e50` (`0..2` card click in state `8` via `FUN_1400161d0` selector `19`) are `[code]`-proven.
