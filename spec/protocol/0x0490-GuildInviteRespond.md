---
opcode: 0x0490
name: GuildInviteRespond
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_140584ba0 / FUN_14075bcc0 (GuildLib.Accept), FUN_140584bd0 / FUN_14075bcf0 (GuildLib.Decline)
status: derived
date: 2026-11-18
---

# 0x0490 GuildInviteRespond (C2S)

Accepts (`accepted = 1`) or declines (`accepted = 0`) the currently pending Guild, Circle, Warparty, Arena Team, or Community invitation (the one [0x0491](0x0491-GuildInviteNotify.md) keeps at `DAT_140c7de48`; the message carries no id and neither native clears it). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): sent by `GuildLib.Accept()` (`FUN_14075bcc0` -> `FUN_140584ba0`) or `GuildLib.Decline()` (`FUN_14075bcf0` -> `FUN_140584bd0`) after receiving [0x0491 GuildInviteNotify](0x0491-GuildInviteNotify.md). On accept, server responds with [0x0493 GuildJoined](0x0493-GuildJoined.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `accepted` | `1` to accept the pending guild invitation, `0` to decline (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1`-bit `accepted` via `FUN_14007e600` / `FUN_14007e610`) and `GuildLib.Accept` / `Decline` (`FUN_14075bcc0` / `FUN_14075bcf0` via `FUN_1403f4740` selector `11`) are `[code][lua]`-proven.
