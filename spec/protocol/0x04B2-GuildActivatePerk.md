---
opcode: 0x04B2
name: GuildActivatePerk
direction: C2S
client_functions:
  write: FUN_1400915f0
  size: FUN_1400915a0
  sender: FUN_14057fc00 (via Game.Guild:ActivatePerk FUN_14069b590 and slash FUN_1405885b0)
status: derived
date: 2026-11-18
---

# 0x04B2 GuildActivatePerk (C2S)

Requests activating an unlocked `GuildPerk.tbl` buff (`perk_id`, operation `0x1a`) using the shared `0x04B1` GuildOperation wire layout. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Guilds): sent by `Game.Guild:ActivatePerk(idPerk)` (`FUN_14069b590` -> `FUN_14057fc00`) or the guild perk activate slash command (`FUN_1405885b0`). Server broadcasts [0x04B6 GuildPerkActivated](0x04B6-GuildPerkActivated.md) and [0x048D GuildCurrencyAndInfluenceUpdate](0x048D-GuildCurrencyAndInfluenceUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 32 | u32 | `reserved_10` | always `0` in `FUN_14057fc00` (`+0x10`) |
| 2 | 64 | u64 | `perk_id` | `GuildPerk.tbl` row ID to activate (`+0x18`, zero-extended `u32`, `maxid = 38`) |
| 3 | str | wstring | `reserved_20` | always empty string in `FUN_14057fc00` (`+0x20`, `FUN_140336040`) |
| 4 | 6 | bits | `operation` | always `0x1a` (`26`) in `FUN_14057fc00` (`+0x28`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_1400915a0` / `FUN_1400915f0` -> `FUN_140090b40`, shared with [0x04B1](0x04B1-GuildOperation.md) and [0x04B3](0x04B3-GuildRenameBankTab.md)) and `Game.Guild:ActivatePerk` (`FUN_14069b590` -> `FUN_14057fc00`, `operation = 0x1a`) are `[code][lua][table]`-proven.
