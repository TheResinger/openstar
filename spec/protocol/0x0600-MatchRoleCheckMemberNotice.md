---
opcode: 0x0600
name: MatchRoleCheckMemberNotice
direction: S2C
client_functions:
  read: FUN_140086e70
  handler: FUN_1405c0f00 (world dispatcher case 0x1403efada)
status: derived
date: 2026-11-18
---

# 0x0600 MatchRoleCheckMemberNotice (S2C)

Posts a system chat notification showing which Content Finder role(s) (`Tank`, `Healer`, `DPS`, or none) a party member confirmed or declined during a group role check.

**Where in the flow:** in world (Level 6+ Group Content Finder): broadcast to party members when a member answers a role check (`0x05B2 MatchingRoleCheckResponse`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `member` | party member `(realm_id, character_id)` (`+0x00..+0x0f`, looked up in `world + 0x6c50` via `FUN_14079ee60`) |
| 1 | 32 | u32 | `role_mask` | selected role bitmask (`+0x10`: `0` = declined/none `0x4b787`; bit `0` = `Tank`, bit `1` = `Healer`, bit `2` = `DPS`, formatted via `0x4b788` `'$1n has selected: $2n'` and `0x72a62..0x72a68`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` + `u32` via `FUN_140086e70`), role bit combinations (`0x72a62` `'Tank'`, `0x72a63` `'Healer'`, `0x72a64` `'DPS'`, `0x72a65` `'Tank, Healer'`, `0x72a66` `'Tank, DPS'`, `0x72a67` `'Tank, Healer, DPS'`, `0x72a68` `'Healer, DPS'`), and `0x4b787` (`'$1n has not selected a role.'`) / `0x4b788` (`'$1n has selected: $2n'`) chat formatting in `FUN_1405c0f00` are `[code][table]`-proven (consistent with [_CONTENT-FINDER.md](_CONTENT-FINDER.md)).
- `FUN_1405c0f00` **only** formats and posts the chat notification (resolving the member's name from `world + 0x6c50` `primary_group` via `FUN_14079ee60`); it **does not** modify `CGroupMember + 0x08` (`GroupMember.flags`), so group-frame role tags (`bTank`/`bHealer`/`bDPS`) change only via [0x0427](0x0427-GroupJoined.md), [0x0405](0x0405-GroupMemberAdded.md), or [0x0437](0x0437-GroupMemberFlagsChanged.md) `[code]`.
