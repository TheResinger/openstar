---
opcode: 0x03B7
name: FriendshipSetAutoResponseMessages
direction: C2S
client_functions:
  write: FUN_14007e4b0
  size: FUN_14007e420
  sender: FUN_1405de2e0 / FUN_1405df560 <- SetAutoResponseMessages, SetAwayFromKeyboardMessage, SetDoNotDisturbMessage, /afk, /dnd
status: derived
date: 2026-11-18
---

# 0x03B7 FriendshipSetAutoResponseMessages (C2S)

Synchronizes the local player's AFK (`away_message`) and DND (`busy_message`) auto-response strings with the server. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `FriendshipLib.SetAutoResponseMessages`, `SetAwayFromKeyboardMessage`, `SetDoNotDisturbMessage`, `SetPersonalPresenceState`, `/afk [msg]` (`FUN_1405e3dd0`), or `/dnd [msg]` (`FUN_1405e3ed0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `away_message` | AFK auto-response text (`+0x00`, stored at `world + 0x6ae8`) |
| 1 | str | wstring | `busy_message` | DND / Busy auto-response text (`+0x08`, stored at `world + 0x6af0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `wstring`s via `FUN_14007e420` / `FUN_14007e4b0`) and senders `FUN_1405de2e0` / `FUN_1405df560` (`FUN_1403f4740` selector `11`) are `[code][lua][table]`-proven.
