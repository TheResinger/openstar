---
opcode: 0x05D1
name: MatchVoteKickInitiate
direction: C2S
client_functions:
  write: FUN_1400867f0
  size: FUN_140085160
  sender: FUN_14076a6e0 (MatchingGameLib.InitiateVoteToKick), FUN_14063d070 (/votekick) -> FUN_1405c13d0
status: derived
date: 2026-11-18
---

# 0x05D1 MatchVoteKickInitiate (C2S)

Requests initiating a match/instance vote-kick against a party/raid member (`ItemCharacterIdentity`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 6+ matched instance, requires group flag `0x08` matchmade group and no active vote kick): sent by `MatchingGameLib.InitiateVoteToKick(nMemberIdx)` (`FUN_14076a6e0`) or `/votekick [name]` (`FUN_14063d070`, `LocalizedText` `0x5fe97`) via `FUN_1405c13d0`. Server broadcasts [0x0614 MatchVoteKickBegin](0x0614-MatchVoteKickBegin.md) or replies with [0x0616 MatchVoteKickResult](0x0616-MatchVoteKickResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | member `(realm_id, character_id)` to vote-kick (`+0x00..+0x0f`, `FUN_140085170`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`78`-bit `ItemCharacterIdentity` via `FUN_140085160` / `FUN_1400867f0 -> FUN_140085170`), self-kick guard (`0x634f2` `'You cannot vote to kick yourself.'`), `MatchingGameLib.InitiateVoteToKick`, and `/votekick` (`0x5fe97`) are `[code][lua][table]`-proven.
