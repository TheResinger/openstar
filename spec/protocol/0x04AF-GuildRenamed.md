---
opcode: 0x04AF
name: GuildRenamed
direction: S2C
client_functions:
  read: FUN_140091ef0
  handler: FUN_14057c6e0 (via FUN_1405845f0, world dispatcher case 0x1403f0017)
status: derived
date: 2026-11-18
---

# 0x04AF GuildRenamed (S2C)

Updates a Guild, Circle, Warparty, Arena Team, or Community's display name (`guild + 0x08`), renames its associated chat channels (`FUN_140404090`), and fires `GuildName(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server broadcast after `Game.Guild:Rename` ([0x04B1](0x04B1-GuildOperation.md) selector `0x22`) or [0x0788 RenameCommunity](0x0788-RenameCommunity.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | str | wstring | `new_name` | new organization display name (`+0x10` -> `guild + 0x08`, `FUN_140336a40`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `wstring` via `FUN_140091ef0`) and `FUN_14057c6e0` (chat channel rename + `GuildName` `"Z"`) are `[code][lua]`-proven.
