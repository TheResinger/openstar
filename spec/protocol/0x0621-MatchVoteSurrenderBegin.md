---
opcode: 0x0621
name: MatchVoteSurrenderBegin
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_1405c21d0 (world dispatcher case 0x1403efbec)
status: derived
date: 2026-11-18
---

# 0x0621 MatchVoteSurrenderBegin (S2C)

Empty S2C notice starting a match surrender/disband vote, setting `DAT_140c65b98 + 0x148 = 1`, firing `MatchVoteSurrenderBegin()`, and posting `'Vote to surrender initiated.'` (`0x6be7b`) or `'Vote to disband initiated.'` (`0x79241`).

**Where in the flow:** in world (Level 6+ Battleground / Dungeon / Adventure / Expedition): broadcast after [0x05D3 MatchVoteSurrenderInitiate](0x05D3-MatchVoteSurrenderInitiate.md); members vote via [0x0624 MatchCastVoteSurrender](0x0624-MatchCastVoteSurrender.md) (`MatchMaker.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits via `FUN_14007d8e0`), `MatchVoteSurrenderBegin` event, and PvP (`0x6be7b`) vs PvE (`0x79241`) strings in `FUN_1405c21d0` are `[code][lua][table]`-proven.
