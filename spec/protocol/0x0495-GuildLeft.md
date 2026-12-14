---
opcode: 0x0495
name: GuildLeft
direction: S2C
client_functions:
  read: FUN_1400852f0
  handler: FUN_140584b00 (world dispatcher case 0x1403f0125 -> FUN_1400ea3e0)
  uses: FUN_14057b140 (CGuild dtor / ChatLeave)
status: derived
date: 2026-11-18
---

# 0x0495 GuildLeft (S2C)

Removes the local player from the specified Guild, Circle, Warparty, Arena Team, or Community (`DAT_140c7de18`), leaves its chat channels, and fires `GuildChange()`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): sent by the server when the player leaves (`0x04B1` selector `0x0a`), is kicked (`0x04B1` selector `0x09`), or the organization is disbanded (`0x04B1` selector `0x01`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | `(realm_id, guild_id)` to remove from `DAT_140c7de18` (`+0x00..+0x0f`, `FUN_1400852f0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` via `FUN_1400852f0`), `FUN_140584b00` -> `FUN_14057b140` teardown, and inline `GuildChange()` (`0x140afe558`) emission at `0x1403f0125` are `[code][lua]`-proven.
