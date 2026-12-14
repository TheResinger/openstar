---
opcode: 0x00C6
name: ChallengeEventNotify
direction: S2C
client_functions:
  read: FUN_14008ecb0
  handler: FUN_14048e2b0 (world dispatcher case 0x1403ef25b)
status: derived
date: 2026-11-19
---

# 0x00C6 ChallengeEventNotify (S2C)

Notifies the client of a challenge lifecycle transition or failure reason in `DAT_140c65948`, firing the corresponding `Challenge*` Apollo events and sounds followed by `ChallengeUpdated`.

**Where in the flow:** in world (Level 1+): server notification for challenge unlock, start, tier-up, completion, abandon, or failure.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `challenge_id` | `Challenge.tbl` row ID (`+0x00`; ignored when `event_type == 13` full reset) |
| 1 | 5 | bits | `event_type` | 5-bit signed/byte code (`+0x04`, `FUN_14006be30`): `0` = `ChallengeUnlocked` (`GF 331` `7000` ms, tutorial `0x44`), `1` = `ChallengeActivate`, `3` = `ChallengeAbandon`, `4` = `ChallengeFailTime` (`GF 334` `5000` ms; formats `'Time Expired: $^$1n Achieved'` `0x2fd92` + `ChallengeCompletedSound` when `current_tier > 0`), `5` = `ChallengeFailArea` (`GF 334` `5000` ms, `0x24cba` or `0x238e0`), `6` = `ChallengeFailGeneric` (`GF 334` `5000` ms), `7` = `ChallengeAreaRestriction` (`GF 333` `10000` ms, world indicator `GF 435` `30000` ms), `8` = `ChallengeCompleted` (`GF 335` `8000` ms, tutorial `0x46`), `9` = `ChallengeTierAchieved`, `10` = `ChallengeTypeAlreadyActive`, `11` = `ChallengeCooldownActive` (`GF 338` `5000` ms, `0x24361`), `12` = `ChallengeLeftArea` (`0x2437b`), `13` (`0x0d`) = reset all challenges (`FUN_14048d060`), `16` (`0x10`) = clear single challenge (`FUN_14048d120`), `17` (`0x11`) = ended because player joined a raid group (`0xa2dde`/`0xa2de1` -> `ChallengeFailTime`, `GF 334` `5000` ms) |
| 2 | 32 | u32 | `value` | 0-based `ChallengeTier` (`0..2`, passed as `value + 1` = `1..3` to Lua) in `event_type` `8` and `9`; optional `LocalizedText.tbl` reason override ID in `event_type == 6`; blocking active `challenge_id` in `event_type == 10` (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 5 + 32 = 51` bits) and every switch arm (`0, 1, 3..13, 16, 17`) in `FUN_14048e2b0` are `[code]`-proven.
