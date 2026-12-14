---
opcode: 0x0617
name: MatchCastVoteKick
direction: C2S
client_functions:
  write: FUN_140099030
  size: FUN_14007e6c0
  sender: FUN_140769500 (MatchingGameLib.CastVoteKick)
status: derived
date: 2026-11-18
---

# 0x0617 MatchCastVoteKick (C2S)

Casts a `yes` (`1`) or `no` (`0`) ballot on the active match vote-kick (`DAT_140c65b98 + 0x138/+0x140`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 6+ matched instance): sent by `MatchingGameLib.CastVoteKick(bVote)` (`FUN_140769500`, `MatchMaker.lua`) after [0x0614 MatchVoteKickBegin](0x0614-MatchVoteKickBegin.md). Outcome arrives via [0x061A MatchVoteKickSucceeded](0x061A-MatchVoteKickSucceeded.md), [0x0612 MatchVoteKickFailed](0x0612-MatchVoteKickFailed.md), or [0x060D MatchVoteKickCanceled](0x060D-MatchVoteKickCanceled.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | nominated member `(realm_id, character_id)` (`+0x00..+0x0f`, copied from `DAT_140c65b98 + 0x138/+0x140`) |
| 1 | 1 | bool | `vote_yes` | `1` to kick, `0` against kicking (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` + `1`-bit `bool` = `79` bits via `FUN_14007e6c0` / `FUN_140099030`) and `MatchingGameLib.CastVoteKick` (`FUN_140769500`, `140b76350`) are `[code][lua]`-proven.
