---
opcode: 0x061F
name: MatchVoteSurrenderEnd
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_1405c2310 (world dispatcher case 0x1403efc06)
status: derived
date: 2026-11-18
---

# 0x061F MatchVoteSurrenderEnd (S2C)

Empty S2C notice that an active match surrender/disband vote failed, clearing `DAT_140c65b98 + 0x148`, firing `MatchVoteSurrenderEnd()`, and posting `'Vote surrender failed.'` (`0x6bd48`) or `'Vote to disband failed.'` (`0x79242`).

**Where in the flow:** in world (Level 6+ Battleground / Dungeon / Adventure / Expedition): ends a vote started by [0x0621 MatchVoteSurrenderBegin](0x0621-MatchVoteSurrenderBegin.md) (`MatchMaker.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits via `FUN_14007d8e0`), `MatchVoteSurrenderEnd` event, and PvP (`0x6bd48`) vs PvE (`0x79242`) strings in `FUN_1405c2310` are `[code][lua][table]`-proven.
