---
opcode: 0x01BE
name: ChatChannelLeave
direction: C2S
client_functions:
  write: FUN_1400867f0
  size: FUN_140085160
  sender: FUN_140406390 (/chleave), FUN_140692bc0 (ChatChannel:Leave)
status: derived
date: 2026-11-18
---

# 0x01BE ChatChannelLeave (C2S)

Requests leaving a joined chat channel (`ChatChannelId`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/chleave <channel>` (`FUN_140406390`, `LocalizedText` `0x34b4c`) or `ChatChannel:Leave()` (`FUN_140692bc0`). Server confirms removal with [0x01BF ChatChannelLeft](0x01BF-ChatChannelLeft.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | channel `(type, id)` to leave (`+0x00..+0x0f`, `FUN_140085170`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (fixed `78`-bit `ChatChannelId` via thunk `FUN_1400867f0 -> FUN_140085170`, `size FUN_140085160`), `/chleave` (`0x34b4c`), and `ChatChannel:Leave` (`FUN_140692bc0`) are `[code][lua][table]`-proven.
