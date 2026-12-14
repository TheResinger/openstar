---
opcode: 0x0477
name: GuildBankOpenTab
direction: C2S
client_functions:
  write: FUN_140091750
  size: FUN_140087bb0
  sender: FUN_14057ee50 (via Game.Guild:OpenBankTab FUN_1406993a0)
status: derived
date: 2026-11-18
---

# 0x0477 GuildBankOpenTab (C2S)

Requests the initial item snapshot ([0x047A GuildBankTabSnapshot](0x047A-GuildBankTabSnapshot.md)) for an uncached Guild (`100..109`) or Warparty (`200..209`) bank tab. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): sent by `Game.Guild:OpenBankTab(nTab)` (`FUN_1406993a0` -> `FUN_14057ee50`, `GuildBank.lua`) the first time a tab is opened while `*tab == 0` (uncached). If `*tab != 0`, `FUN_14057ee50` fires `GuildBankTab` locally without sending `0x0477`. Server responds with [0x047A GuildBankTabSnapshot](0x047A-GuildBankTabSnapshot.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 9 | bits | `tab_location` | 9-bit container ID (`+0x10`: `100 + tab_zero_based` for `Guild`, `200 + tab_zero_based` for `WarParty`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `9`-bit `tab_location`, fixed `87` bits = `0x57` via `FUN_140087bb0` / `FUN_140091750`) and `Game.Guild:OpenBankTab` (`FUN_1406993a0` -> `FUN_14057ee50`) are `[code][lua]`-proven.
