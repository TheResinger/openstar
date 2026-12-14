---
opcode: 0x048A
name: GuildEventLogRemoved
direction: S2C
client_functions:
  read: FUN_140092600
  handler: FUN_140582790 (world dispatcher case 0x1403f03fb)
status: derived
date: 2026-11-18
---

# 0x048A GuildEventLogRemoved (S2C)

Removes an event log entry by `event_id` from `guild + 0x338` and fires `GuildEventLogChange(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds): server push evicting an expired or superseded entry from the cached guild event log.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 64 | u64 | `event_id` | 64-bit `GuildEventLogEntry.event_id` to remove from `guild + 0x338` (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `u64 event_id` via `FUN_140092600`) and `FUN_140582790` (`GuildEventLogChange` `"Z"`) are `[code][lua]`-proven.
