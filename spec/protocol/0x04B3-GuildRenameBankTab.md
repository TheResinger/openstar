---
opcode: 0x04B3
name: GuildRenameBankTab
direction: C2S
client_functions:
  write: FUN_1400915f0
  size: FUN_1400915a0
  sender: FUN_14057f920 (via Game.Guild:RenameBankTab FUN_1406999c0 and slash FUN_140587210 / FUN_14058df30)
status: derived
date: 2026-11-18
---

# 0x04B3 GuildRenameBankTab (C2S)

Requests renaming a Guild (`100..109`) or Warparty (`200..209`) bank tab (`operation = 0x16`) using the shared `0x04B1` GuildOperation wire layout. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): sent by `Game.Guild:RenameBankTab(nTab, strName)` (`FUN_1406999c0` -> `FUN_14057f920`, `GuildBank.lua`) and Guild/Warparty bank tab rename slash commands (`FUN_140587210` / `FUN_14058df30`). Server broadcasts [0x0479 GuildBankTabNamesUpdate](0x0479-GuildBankTabNamesUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 32 | u32 | `reserved_10` | always `0` in `FUN_14057f920` (`+0x10`) |
| 2 | 64 | u64 | `tab_location` | bank tab container ID (`+0x18`: `100 + tab_zero_based` for `Guild`, `200 + tab_zero_based` for `WarParty`) |
| 3 | str | wstring | `new_name` | proposed bank tab name (`+0x20`, `FUN_140336040`) |
| 4 | 6 | bits | `operation` | always `0x16` (`22`) in `FUN_14057f920` (`+0x28`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_1400915a0` / `FUN_1400915f0`) and `FUN_14057f920` (`tab_location = (100 or 200) + tab_idx`, `operation = 0x16`) are `[code][lua]`-proven.
