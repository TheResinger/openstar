---
opcode: 0x047A
name: GuildBankTabSnapshot
direction: S2C
client_functions:
  read: FUN_140092470
  handler: FUN_14057cdc0 (via FUN_1405845f0, world dispatcher case 0x1403f015f)
status: derived
date: 2026-11-18
---

# 0x047A GuildBankTabSnapshot (S2C)

Populates all items (`ItemRecord[]`) in a requested Guild (`100..109`) or Warparty (`200..209`) bank tab, marks the tab loaded (`*tab = 1`), and fires `GuildBankTab(guild, nTab)`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): server response to [0x0477 GuildBankOpenTab](0x0477-GuildBankOpenTab.md) (`GuildBank.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 9 | bits | `tab_location` | 9-bit container ID (`+0x10`: `100 + tab_zero_based` Guild, `200 + tab_zero_based` Warparty) |
| 2 | 32 | u32 | `item_count` | number of `ItemRecord` entries in `items` (`+0x14`) |
| 3 | item_count x struct | ItemRecord[item_count] | `items` | populated bank slot items (`*(+0x18)`, `FUN_14008c0d0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `9`-bit `tab_location`, `u32 item_count`, `ItemRecord[item_count]` via `FUN_140092470`) and `FUN_14057cdc0` (`GuildBankTab` `"Zi"`, or `GuildResult` error `0x40` if tab invalid) are `[code][lua]`-proven.
