---
opcode: 0x03CF
name: FortunesCardFlipUpdate
direction: S2C
client_functions:
  read: FUN_1400a0bf0
  handler: 0x1403f0d86 -> vtable 0x140b690f0+0x58 (FUN_1404d60f0) -> FUN_1407290a0
status: derived
date: 2026-11-18
---

# 0x03CF FortunesCardFlipUpdate (S2C)

Updates the flipped/revealed state of the three cards in an active Madam Fay's Fortunes draw, playing the card-reveal animations and firing window event `CardFlipped(card_index + 1)`.

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes): server reply to [0x03CD FortunesFlipCardRequest](0x03CD-FortunesFlipCardRequest.md) (or auto-flip completion) in Fortunes state `8`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `valid` | must be `1` for `FUN_1407290a0` to process the update (`+0x00`; ignored when `0`) |
| 1 | 3 | bits | `status` | 3-bit flip mode (`+0x04`): `3` = flip cards newly marked `1` in `card0..2_flipped`, `0` = force-flip all remaining unflipped cards |
| 2 | 1 | bool | `card0_flipped` | `1` if card `0` is flipped (`+0x08`) |
| 3 | 1 | bool | `card1_flipped` | `1` if card `1` is flipped (`+0x0c`) |
| 4 | 1 | bool | `card2_flipped` | `1` if card `2` is flipped (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1 + 3 + 1 + 1 + 1 = 7` bits via `FUN_1400a0bf0`, reading 1 bit + 3 bits + loop of 3 single bits into `+0x08..+0x10`) and `FUN_1407290a0` handling `status == 3` vs `status == 0` and firing `CardFlipped(i + 1)` are `[code][lua]`-proven.
