---
opcode: 0x0478
name: GuildBankTabCountUpdate
direction: S2C
client_functions:
  read: FUN_140086e70
  handler: FUN_14057d6e0 (via FUN_1405845f0, world dispatcher case 0x1403f02b7)
status: derived
date: 2026-11-18
---

# 0x0478 GuildBankTabCountUpdate (S2C)

Updates the number of unlocked bank tabs (`guild + 0x278`, clamped to `<= 10`, each `GameFormula` `644` = `128` slots) and fires `GuildBankTabCount(guild)`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): server broadcast after a guild or warparty purchases an additional bank tab.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 32 | u32 | `tab_count` | new unlocked bank tab count (`+0x10`, `0..10`, `Game.Guild:GetBankTabCount`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `u32` via `FUN_140086e70`), `GameFormula` `644` (`128` slots/tab), and `FUN_14057d6e0` (`GuildBankTabCount`) are `[code][lua][table]`-proven.
