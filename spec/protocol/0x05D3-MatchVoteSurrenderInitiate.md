---
opcode: 0x05D3
name: MatchVoteSurrenderInitiate
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14076a7a0 (MatchingGameLib.InitiateVoteToSurrender) -> FUN_1405c1480
status: derived
date: 2026-11-18
---

# 0x05D3 MatchVoteSurrenderInitiate (C2S)

Empty C2S request initiating a match surrender (or PvE match disband) vote. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 6+ Battleground / Dungeon / Adventure / Expedition — `MatchType` mask `0x116`: `1` Dungeon, `2` Adventure, `4` Warplot, `8` OpenArena): sent by `MatchingGameLib.InitiateVoteToSurrender()` (`FUN_14076a7a0 -> FUN_1405c1480`). Server broadcasts [0x0621 MatchVoteSurrenderBegin](0x0621-MatchVoteSurrenderBegin.md) or replies with [0x0623 MatchVoteSurrenderResult](0x0623-MatchVoteSurrenderResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and `MatchingGameLib.InitiateVoteToSurrender` (`FUN_14076a7a0 -> FUN_1405c1480`, checking active vote `+0x40 == 0`, `MatchType` bitmask `0x116`, and local cooldown timer `+0x24/+0x28`) are `[code][lua]`-proven.
