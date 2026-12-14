---
opcode: 0x0487
name: GuildEventLogAdded
direction: S2C
client_functions:
  read: FUN_140092bb0
  handler: FUN_14057e3c0 (via FUN_1405845f0, world dispatcher case 0x1403f03d7)
status: derived
date: 2026-11-18
---

# 0x0487 GuildEventLogAdded (S2C)

Inserts or updates a single `GuildEventLogEntry` in `guild + 0x338`, resolves uncached character names (`FUN_1403f82f0`), and fires `GuildEventLogChange(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds): live server push when a guild roster, rank, perk, or bank event occurs.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | struct | GuildEventLogEntry | `entry` | new event log record (`+0x10..+0x47`, `FUN_140091140`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `GuildEventLogEntry` via `FUN_140092bb0`) and `FUN_14057e3c0` (`GuildEventLogChange` `"Z"`) are `[code][lua]`-proven.
