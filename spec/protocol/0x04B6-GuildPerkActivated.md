---
opcode: 0x04B6
name: GuildPerkActivated
direction: S2C
client_functions:
  read: FUN_1400928a0
  handler: FUN_14057d970 (via FUN_1405845f0, world dispatcher case 0x1403f0332)
status: derived
date: 2026-11-18
---

# 0x04B6 GuildPerkActivated (S2C)

Marks a `GuildPerk.tbl` row active with its remaining duration in `guild + 0x240` and fires `GuildPerkActivated(guild, idPerk)`.

**Where in the flow:** in world (Level 12+ Guilds): server broadcast after [0x04B2 GuildActivatePerk](0x04B2-GuildActivatePerk.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 14 | bits | `perk_id` | `GuildPerk.tbl` row ID (`+0x10`, `maxid = 38`) |
| 2 | 32 | f32 | `remaining_days` | remaining active duration in days (`+0x14`, `FUN_14006c1c0`; converted via `FUN_1401e82f0` to a `FILETIME` deadline in `guild + 0x240`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `14`-bit `perk_id`, `f32 remaining_days` via `FUN_1400928a0`) and `FUN_14057d970` (`GuildPerkActivated` `"Zi"`) are `[code][lua][table]`-proven.
