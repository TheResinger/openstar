---
opcode: 0x07B4
name: ResetInstancesSlashRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14063cfe0 (/resetinstances)
status: derived
date: 2026-11-18
---

# 0x07B4 ResetInstancesSlashRequest (C2S)

Empty C2S request sent by the `/resetinstances` slash command to reset all of the player's active instances. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+ slash command; affects Level 6+ instances): sent by `/resetinstances` (`LocalizedText` `0x54db3` in `FUN_14063ae00` -> `FUN_14063cfe0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`FUN_140001b70` / `FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits), selector `11` (`FUN_1403f4740`), and `/resetinstances` (`LocalizedText` `0x54db3`) are `[code][table]`-proven.
