---
opcode: 0x01D2
name: ChatChannelRequestMembers
direction: C2S
client_functions:
  write: FUN_1400867f0
  size: FUN_140085160
  sender: FUN_1404065f0 (/chlist), FUN_1406928b0 (ChatChannel:RequestMembers)
status: derived
date: 2026-11-18
---

# 0x01D2 ChatChannelRequestMembers (C2S)

Requests the member roster of a custom chat channel. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/chlist <channel>` (`FUN_1404065f0`, `LocalizedText` `0x34b4d`) or `ChatChannel:RequestMembers()` (`FUN_1406928b0`). Server replies with [0x01C0 ChatChannelMemberList](0x01C0-ChatChannelMemberList.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | channel `(type, id)` whose member list is requested (`+0x00..+0x0f`, `FUN_140085170`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (fixed `78`-bit `ChatChannelId` via `FUN_1400867f0 -> FUN_140085170`, `size FUN_140085160`), `/chlist` (`0x34b4d`), and `ChatChannel:RequestMembers` (`FUN_1406928b0`) are `[code][lua][table]`-proven.
