---
opcode: 0x0958
name: WarplotBattleStateUpdate
direction: S2C
client_functions:
  read: FUN_140093180
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403f01a7) -> FUN_1405c16d0
  uses: FUN_1400911c0 (WarplotPlugStateEntry), FUN_14076a0e0 (MatchingGameLib.GetWarplotBattleState), FUN_14042ff30 (WarplotBattleStateChanged)
status: derived
date: 2026-11-18
---

# 0x0958 WarplotBattleStateUpdate (S2C)

Updates Warplot battle header counters (`DAT_140c65b98 + 0x190..+0x198`) and per-plug structure health/tier entries (`WarplotPlugStateEntry`), firing throttled `WarplotBattleStateChanged()`.

**Where in the flow:** in world (Warplot match): read by `MatchingGameLib.GetWarplotBattleState()` (`FUN_14076a0e0`, `WarpartyBattle.lua:279`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | stored at `DAT_140c65b98 + 0x190` (`+0x00`; read by `FUN_14049ebf0`) |
| 1 | 16 | u16 | `unknown_4` | stored at `DAT_140c65b98 + 0x194` (`+0x04`, `FUN_14006bf60`) |
| 2 | 16 | u16 | `unknown_6` | stored at `DAT_140c65b98 + 0x198` (`+0x06`, `FUN_14006bf60`) |
| 3 | 8 | u8 | `plug_count` | number of `WarplotPlugStateEntry` records (`+0x08`, `FUN_14006be30`) |
| 4 | plug_count x struct | WarplotPlugStateEntry[plug_count] | `plugs` | plug health and upgrade-tier updates (`*(+0x10)`, `FUN_1400911c0`, indexed by `plug_index` in `DAT_140c65b98 + 0x1a0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32`, `u16`, `u16`, `u8 plug_count`, `plug_count x WarplotPlugStateEntry` via `FUN_140093180` / `FUN_1400911c0`), `MatchingGameLib.GetWarplotBattleState` (`FUN_14076a0e0`: `nPlugIndex`, `nCurrentHealth`, `nMaxHealth`, `nUpgradeTier`), and throttled event `WarplotBattleStateChanged` (`FUN_14042ff30`, `WarpartyBattle.lua:79`) are `[code][lua]`-proven.
- Exact Warplot gameplay meanings of header fields `unknown_0` (`+0x190`), `unknown_4` (`+0x194`), and `unknown_6` (`+0x198`) are `[inferred]` (Warplot energy/nanocore/recall counters; `GetWarplotBattleState` only reads `plugs`).
