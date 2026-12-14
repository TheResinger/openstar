---
opcode: 0x0693
name: PlayedTimeRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14063d010 (/played)
status: derived
date: 2026-11-18
---

# 0x0693 PlayedTimeRequest (C2S)

Empty C2S query sent by the `/played` slash command. Answered by S2C [0x0694 PlayedTimeResponse](0x0694-PlayedTimeResponse.md). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent when the player types `/played` (`LocalizedText` `0x6a9de` -> `FUN_14063d010`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`FUN_140001b70` / `FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits), selector `11` (`FUN_1403f4740`), and `/played` (`LocalizedText` `0x6a9de`) are `[code][table]`-proven.
