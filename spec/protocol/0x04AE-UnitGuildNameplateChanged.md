---
opcode: 0x04AE
name: UnitGuildNameplateChanged
direction: S2C
client_functions:
  read: FUN_140093050
  handler: FUN_14045b940 (world dispatcher case 0x1403effb7 -> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x04AE UnitGuildNameplateChanged (S2C)

Updates a spawned unit's displayed guild tag (`unit + 0x90`, `Unit:GetGuildName`) and `guild_type` (`unit + 0x98`, `Unit:GetGuildType`), then fires `UnitGuildNameplateChanged(unit)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds): broadcast to nearby observers when a player changes nameplate affiliation, joins/leaves a guild, or their guild renames.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world `unit_id` resolved via `FUN_1403d90d0` (`+0x00`) |
| 1 | str | wstring | `guild_name` | displayed guild/circle/warparty name (`+0x08` -> `unit + 0x90`, `FUN_140336a40`; empty string clears tag) |
| 2 | 4 | bits | `guild_type` | `GuildLib.GuildType_*` (`+0x10` -> `unit + 0x98`, `Unit:GetGuildType`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id`, `wstring guild_name`, `4`-bit `guild_type` via `FUN_140093050`), `FUN_14045b940`, and inline `UnitGuildNameplateChanged` (`"U"`, `0x140afb6a0`) at `0x1403effb7` -> `0x1403f1200` are `[code][lua]`-proven.
