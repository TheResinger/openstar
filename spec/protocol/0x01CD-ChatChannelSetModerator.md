---
opcode: 0x01CD
name: ChatChannelSetModerator
direction: C2S
client_functions:
  write: FUN_1400868d0
  size: FUN_140086880
  sender: FUN_140406e70 (/chmoderate), FUN_1406921c0 (ChatChannel:SetModerator)
status: derived
date: 2026-11-18
---

# 0x01CD ChatChannelSetModerator (C2S)

Grants or revokes moderator status on a member of a custom chat channel. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/chmoderate <channel> <player>` (`FUN_140406e70`, `LocalizedText` `0x34b79`) or `ChatChannel:SetModerator(strTarget, bModerator)` (`FUN_1406921c0`). Server updates flags via [0x01B7 ChatChannelMemberFlags](0x01B7-ChatChannelMemberFlags.md) / [0x01B5 ChatChannelAction](0x01B5-ChatChannelAction.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `target_name` | member character name (`+0x10`) |
| 2 | 1 | bool | `moderator` | `1` to grant moderator, `0` to revoke (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ChatChannelId`, `wstring`, `1`-bit `bool` via `FUN_140086880` / `FUN_1400868d0`), `/chmoderate` (`0x34b79`), and `ChatChannel:SetModerator` (`FUN_1406921c0`) are `[code][lua][table]`-proven.
