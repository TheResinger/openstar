---
opcode: 0x0624
name: MatchCastVoteSurrender
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_1407695b0 (MatchingGameLib.CastVoteSurrender)
status: derived
date: 2026-11-18
---

# 0x0624 MatchCastVoteSurrender (C2S)

Casts a `yes` (`1`) or `no` (`0`) ballot on an active match surrender/disband vote (`DAT_140c65b98 + 0x148`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 6+ matched instance): sent by `MatchingGameLib.CastVoteSurrender(bVote)` (`FUN_1407695b0`, `MatchMaker.lua`) after [0x0621 MatchVoteSurrenderBegin](0x0621-MatchVoteSurrenderBegin.md). Outcome arrives via [0x05E9 PvpMatchFinished](0x05E9-PvpMatchFinished.md) (`Forfeit = 1`) / `0x05BE MatchFinished`, or [0x061F MatchVoteSurrenderEnd](0x061F-MatchVoteSurrenderEnd.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `vote_yes` | `1` to surrender/disband, `0` to continue playing (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1`-bit `bool` via `FUN_14007e600` / `FUN_14007e610`) and `MatchingGameLib.CastVoteSurrender` (`FUN_1407695b0`, `140b76360`) are `[code][lua]`-proven.
