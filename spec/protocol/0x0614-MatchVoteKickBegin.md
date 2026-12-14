---
opcode: 0x0614
name: MatchVoteKickBegin
direction: S2C
client_functions:
  read: FUN_140099840
  handler: FUN_1405c1cb0 (world dispatcher case 0x1403efb64)
status: derived
date: 2026-11-18
---

# 0x0614 MatchVoteKickBegin (S2C)

Notifies match members that `initiator` started a vote to kick `target`, storing `target` for voting (unless local player is `initiator`), firing `MatchVoteKickBegin(tPlayerInfo)`, and posting `'Vote to kick $1n initiated.'` (`0x6034e`).

**Where in the flow:** in world (Level 6+ matched instance): broadcast after [0x05D1 MatchVoteKickInitiate](0x05D1-MatchVoteKickInitiate.md); other members cast ballots via [0x0617 MatchCastVoteKick](0x0617-MatchCastVoteKick.md) (`MatchMaker.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `initiator` | member `(realm_id, character_id)` who started the vote (`+0x00..+0x0f`; if equal to `playerUnit`, `MatchVoteKickBegin` is suppressed because initiator already voted yes) |
| 1 | struct | ItemCharacterIdentity | `target` | member `(realm_id, character_id)` nominated for removal (`+0x10..+0x1f`, stored at `DAT_140c65b98 + 0x138/+0x140` and passed as format `"y"` to `MatchVoteKickBegin`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `ItemCharacterIdentity` records = `156` bits via `FUN_140099840`), initiator vs target handling in `FUN_1405c1cb0`, `MatchVoteKickBegin` (`"y"`), and `0x6034e` (`'Vote to kick $1n initiated.'`) are `[code][lua][table]`-proven.
