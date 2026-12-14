---
opcode: 0x04CF
name: GuildSetStandard
direction: C2S
client_functions:
  write: FUN_140091700
  size: FUN_1400916f0
  sender: FUN_140698880 (Game.Guild:SetStandard)
status: derived
date: 2026-11-18
---

# 0x04CF GuildSetStandard (C2S)

Sets a guild's 3-layer `GuildStandard` banner/holomark via `Game.Guild:SetStandard(tStandard)`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Guilds / Holomark Designer): sent by `Game.Guild:SetStandard(tStandard)` (`FUN_140698880`; shares codec `FUN_1400916f0` / `FUN_140091700` with [0x04A6 GuildModifyStandard](0x04A6-GuildModifyStandard.md)). Server broadcasts [0x04D0 GuildStandardChanged](0x04D0-GuildStandardChanged.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | struct | GuildStandard | `standard` | requested 3-layer banner/holomark (`+0x10..+0x3f`, `3 x FUN_140090230`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `GuildStandard`, fixed `246` bits = `0xf6` via `FUN_1400916f0` / `FUN_140091700`) and `Game.Guild:SetStandard` (`FUN_140698880`) are `[code][lua]`-proven.
