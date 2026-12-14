---
opcode: 0x0422
name: GroupJoinRequest
direction: C2S
client_functions:
  write: FUN_14007e4b0
  size: FUN_14007e420
  sender: FUN_1407427b0 (GroupLib.Join), FUN_14063bdc0 (/join)
status: derived
date: 2026-11-18
---

# 0x0422 GroupJoinRequest (C2S)

Requests joining the group of a named character (optionally specifying their realm). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.Join(strName, strRealm)` (`FUN_1407427b0`) or `/join [name]` (`FUN_14063bdc0`, `LocalizedText` `0x73fce`, defaulting to current player target). Target's group leader receives [0x0424 GroupJoinRequested](0x0424-GroupJoinRequested.md) and requester receives [0x0456 GroupRequestResult](0x0456-GroupRequestResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | target character name (`+0x00`; nothing is sent if empty) |
| 1 | str | wstring | `realm` | target realm name, or empty string (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `wstring`s via `FUN_14007e420` / `FUN_14007e4b0`, shared with `0x0416 GroupInvite`), `GroupLib.Join` (`FUN_1407427b0`), and `/join` (`0x73fce`, `FUN_14063bdc0`) are `[code][lua][table]`-proven.
