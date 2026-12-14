---
opcode: 0x04BD
name: GuildPerkUnlocked
direction: S2C
client_functions:
  read: FUN_140092830
  handler: FUN_14057d900 (via FUN_1405845f0, world dispatcher case 0x1403f030e)
status: derived
date: 2026-11-18
---

# 0x04BD GuildPerkUnlocked (S2C)

Sets bit `perk_id` (`0..127`) in the guild's unlocked perks bitmap (`guild + 0x210..+0x21f`) and fires `GuildPerkUnlocked(guild, idPerk)`.

**Where in the flow:** in world (Level 12+ Guilds): server broadcast when a guild unlocks a `GuildPerk.tbl` row via `Game.Guild:PurchasePerk` or guild achievement.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 14 | bits | `perk_id` | unlocked `GuildPerk.tbl` row ID (`+0x10`, `0..127`, `maxid = 38`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `14`-bit `perk_id` via `FUN_140092830`) and `FUN_14057d900` (`guild + 0x210` 128-bit bitmap set + `GuildPerkUnlocked` `"Zi"`) are `[code][lua][table]`-proven.
