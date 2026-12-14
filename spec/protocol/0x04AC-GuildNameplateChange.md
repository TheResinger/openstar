---
opcode: 0x04AC
name: GuildNameplateChange
direction: S2C
client_functions:
  read: FUN_1400852f0
  handler: FUN_1405842c0 (world dispatcher case 0x1403f0141)
status: derived
date: 2026-11-18
---

# 0x04AC GuildNameplateChange (S2C)

Selects which of the local player's organizations (`guild + 0x300`, `Game.Guild:IsNameplate`) is shown on their nameplate (`guild_id = 0` clears all) and fires `GuildNameplateChange(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds): server response to `Game.Guild:SetAsNameplate` ([0x04B1](0x04B1-GuildOperation.md) selector `0x10`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | active nameplate `(realm_id, guild_id)` (`+0x00..+0x0f`; `guild_id = 0` clears nameplate affiliation across all `CGuild` entries) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` via `FUN_1400852f0`) and `FUN_1405842c0` (`guild + 0x300 = (guild->id == msg.guild_id)` + `GuildNameplateChange` `"Z"`) are `[code][lua]`-proven.
