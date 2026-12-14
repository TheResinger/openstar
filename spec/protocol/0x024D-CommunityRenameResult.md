---
opcode: 0x024D
name: CommunityRenameResult
direction: S2C
client_functions:
  read: FUN_14009f030
  handler: FUN_1404bbfc0 (world dispatcher case 0x1403effa8)
status: derived
date: 2026-11-18
---

# 0x024D CommunityRenameResult (S2C)

Delivers the server result of [0x0788 RenameCommunity](0x0788-RenameCommunity.md), firing `CommunityRenameResult(eResult)` for recognized result codes (`{0, 1, 14, 47, 56, 65}`).

**Where in the flow:** in world (Level 14+ Housing Community): server reply to [0x0788 RenameCommunity](0x0788-RenameCommunity.md) (`HousingRemodel.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `community` | target `(realm_id, guild_id)` of the type-7 Community (`+0x00..+0x0f`; unread by `FUN_1404bbfc0`) |
| 1 | 7 | bits | `result_code` | 7-bit rename outcome code (`+0x10`; `FUN_1404bbfc0` fires `CommunityRenameResult` when `result_code` is `0`, `1`, `14`, `47`, `56`, or `65`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `7`-bit `result_code` via `FUN_14009f030`) and `FUN_1404bbfc0` (`CommunityRenameResult` `"i"` filter `{0, 1, 14, 47, 56, 65}`) are `[code][lua]`-proven.
- `community` (`+0x00..+0x0f`) is unread by `FUN_1404bbfc0`.
