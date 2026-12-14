---
opcode: 0x0406
name: GroupSetFlags
direction: C2S
client_functions:
  write: FUN_140082d90
  size: FUN_14007d0b0
  sender: FUN_140743d70 (ConvertToRaid), FUN_14063ce40 (/pchangeToRaid), FUN_140601c10 (SetJoinRequestMethod), FUN_140601c90 (SetReferralMethod)
status: derived
date: 2026-11-18
---

# 0x0406 GroupSetFlags (C2S)

Requests updating the full 32-bit group flags word (`Raid = 0x02`, join-request method bits `0x10/0x20`, referral method bits `0x40/0x80`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.ConvertToRaid()` (`FUN_140743d70`), `/pchangeToRaid` (`FUN_14063ce40`, `LocalizedText` `0x31345`), `GroupLib.SetJoinRequestMethod` (`FUN_140601c10`), or `GroupLib.SetReferralMethod` (`FUN_140601c90`). Server broadcasts [0x0410 GroupFlagsChanged](0x0410-GroupFlagsChanged.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | 32 | u32 | `flags` | requested full group flag bitmask (`+0x08`: `0x02` Raid; `0x10` Open / `0x00` Neutral / `0x20` Closed join requests; `0x40` Open / `0x00` Neutral / `0x80` Closed referrals) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 group_id` + `u32 flags`, `96` bits via `FUN_14007d0b0` / `FUN_140082d90`), bit encodings in `FUN_140601c10` / `FUN_140601c90` / `FUN_140743d70`, and `/pchangeToRaid` (`0x31345`) are `[code][lua][table]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
