---
opcode: 0x01D0
name: ChatChannelSetPassword
direction: C2S
client_functions:
  write: FUN_140086850
  size: FUN_140086800
  sender: FUN_140406850 (/chpassword), FUN_140692d20 (ChatChannel:SetPassword)
status: derived
date: 2026-11-18
---

# 0x01D0 ChatChannelSetPassword (C2S)

Sets or clears the password on a custom chat channel. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/chpassword <channel> [password]` (`FUN_140406850`, `LocalizedText` `0x34b57`) or `ChatChannel:SetPassword(strPassword)` (`FUN_140692d20`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `password` | new channel password, or empty string to clear (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ChatChannelId` + `wstring` via `FUN_140086800` / `FUN_140086850`), `/chpassword` (`0x34b57`), and `ChatChannel:SetPassword` (`FUN_140692d20`) are `[code][lua][table]`-proven.
