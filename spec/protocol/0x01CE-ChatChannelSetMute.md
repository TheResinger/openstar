---
opcode: 0x01CE
name: ChatChannelSetMute
direction: C2S
client_functions:
  write: FUN_1400868d0
  size: FUN_140086880
  sender: FUN_140407090 (/chmute), FUN_1404072b0 (/chmutechannel), FUN_140692930 (ChatChannel:SetMute)
status: derived
date: 2026-11-18
---

# 0x01CE ChatChannelSetMute (C2S)

Mutes or unmutes a specific member (or the entire channel when `target_name` is empty) in a custom chat channel. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/chmute <channel> <player>` (`FUN_140407090`, `LocalizedText` `0x34b74`), `/chmutechannel <channel>` (`FUN_1404072b0`, `LocalizedText` `0x35404`, with empty `target_name`), or `ChatChannel:SetMute(strTarget, bMute)` (`FUN_140692930`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `target_name` | member character name, or empty string to toggle channel-wide mute (`FUN_1404072b0`) (`+0x10`) |
| 2 | 1 | bool | `mute` | `1` to mute, `0` to unmute (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ChatChannelId`, `wstring`, `1`-bit `bool` via `FUN_140086880` / `FUN_1400868d0`) and all three senders (`FUN_140407090`, `FUN_1404072b0`, `FUN_140692930`) are `[code][lua][table]`-proven.
