---
opcode: 0x0479
name: GuildBankTabNamesUpdate
direction: S2C
client_functions:
  read: FUN_1400926e0
  handler: FUN_14057d5b0 (via FUN_1405845f0, world dispatcher case 0x1403f0293)
status: derived
date: 2026-11-18
---

# 0x0479 GuildBankTabNamesUpdate (S2C)

Updates all 10 bank tab names (`tab[i] + 0x18`) for a Guild or Warparty and fires `GuildBankTabRename(guild)`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): server broadcast after [0x04B3 GuildRenameBankTab](0x04B3-GuildRenameBankTab.md) (`GuildBank.lua` `OnGuildBankTabRename`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 10 x str | wstring[10] | `tab_names` | 10 UTF-16LE bank tab names (`+0x10..+0x5f`, `FUN_140336a40`, copied into `tab[0..9] + 0x18`, `Game.Guild:GetBankTabName`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `10 x wstring` via `FUN_1400926e0`) and `FUN_14057d5b0` (`GuildBankTabRename`) are `[code][lua]`-proven.
