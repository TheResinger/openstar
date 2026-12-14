---
opcode: 0x04D4
name: UnitGuildMembershipsUpdate
direction: S2C
client_functions:
  read: FUN_1400930d0
  handler: FUN_140584240 (world dispatcher case 0x1403f0150)
status: derived
date: 2026-11-18
---

# 0x04D4 UnitGuildMembershipsUpdate (S2C)

Replaces a spawned unit's `u64[]` guild membership list (`unit + 0xa0`, queried by `Game.Guild:IsUnitMember`) and fires `UnitMemberOfGuildChange(unit)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): sent for nearby units on spawn or whenever their guild/circle/warparty/community memberships change.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world `unit_id` resolved via `FUN_1403d90d0` (`+0x00`) |
| 1 | 8 | u8 | `count` | number of 64-bit guild IDs following (`+0x04`, `FUN_14006be30`) |
| 2 | count x struct | GuildIdEntry[count] | `guilds` | `count` 64-bit guild IDs (`*(+0x08)`, read as `count * 8` raw bytes via `FUN_140337160` -> `unit + 0xa0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id`, `u8 count`, `count * 8` raw bytes = `u64[count]` via `FUN_1400930d0`) and `FUN_140584240` (`unit + 0xa0` + `UnitMemberOfGuildChange` `"U"`) are `[code][lua]`-proven.
