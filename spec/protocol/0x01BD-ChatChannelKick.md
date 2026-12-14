---
opcode: 0x01BD
name: ChatChannelKick
direction: C2S
client_functions:
  write: FUN_140086850
  size: FUN_140086800
  sender: FUN_140406ad0 (/chkick), FUN_140692c40 (ChatChannel:Kick)
status: derived
date: 2026-11-18
---

# 0x01BD ChatChannelKick (C2S)

Kicks a named member from a custom chat channel (`ChatChannelId`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/chkick <channel> <player>` (`FUN_140406ad0`, `LocalizedText` `0x34b6b`) or `ChatChannel:Kick(strTarget)` (`FUN_140692c40`). Server broadcasts [0x01B5 ChatChannelAction](0x01B5-ChatChannelAction.md) or replies with [0x01D3 ChatResult](0x01D3-ChatResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `target_name` | character name to kick from the channel (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ChatChannelId` + `wstring` via `FUN_140086800` / `FUN_140086850`), `/chkick` (`0x34b6b`, `FUN_140406ad0`), and `ChatChannel:Kick` (`FUN_140692c40`) are `[code][lua][table]`-proven.
