---
opcode: 0x0481
name: GuildCreate
direction: C2S
client_functions:
  write: FUN_140091630
  size: FUN_140091620
  sender: FUN_140584490 / FUN_140584360 (via GuildLib.Create FUN_14075b6a0)
status: derived
date: 2026-11-18
---

# 0x0481 GuildCreate (C2S)

Requests founding a new Guild, Circle, Warparty, Arena Team, or Housing Community via `GuildLib.Create`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Capital City Registrar / Circles / Communities): sent by `GuildLib.Create(strName, eGuildType, strMaster, strCouncil, strMember, tStandard, bUseAltCost)` (`FUN_14075b6a0` -> `FUN_140584490` for Circles/Arena/Communities with `registrar_unit_id = 0`, or `FUN_140584360` with the interacted Registrar NPC's `unit_id` at `DAT_140c7de30` for Guild/Warparty). Server responds with [0x0493 GuildJoined](0x0493-GuildJoined.md) and [0x04C9 GuildResult](0x04C9-GuildResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `registrar_unit_id` | Registrar NPC world `unit_id` (`+0x00`, from `DAT_140c7de30` in `FUN_140584360`; `0` for `Circle`, `ArenaTeam_*`, and `Community` in `FUN_140584490`) |
| 1 | struct | GuildCharterData | `charter` | organization type, name, initial 3 rank names, `GuildStandard`, and `use_alternate_cost` (`+0x08..+0x67`, `FUN_140090e80`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 registrar_unit_id` + `GuildCharterData` via `FUN_140091620` / `FUN_140091630` -> `FUN_140090e80`) and `GuildLib.Create` (`FUN_14075b6a0` -> `FUN_140584360` / `FUN_140584490`) are `[code][lua]`-proven.
