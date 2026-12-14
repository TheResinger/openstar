---
opcode: 0x01A4
name: ElderPointsGained
direction: S2C
client_functions:
  read: FUN_1400819b0
  handler: FUN_1403c9070 (world dispatcher case 0x1403eca3d)
  uses: FUN_1404283d0 (floaters 5 & 7), FUN_14060ae10 (CombatLogElderPoints), FUN_14050ccb0 (GetElderPoints), FUN_14050cce0 (GetPeriodicElderPoints)
status: derived
date: 2026-11-18
---

# 0x01A4 ElderPointsGained (S2C)

Updates the local Level 50 player's current and periodic Elder Points (`world + 0x168c` / `world + 0x1690`), spawns Elder Point combat floaters, emits `CombatLogElderPoints`, and fires `ElderPointsGained(base_ep, rested_ep)`.

**Where in the flow:** in world (Level 50 Elder Gem progression): level-cap counterpart to [0x01AC ExperienceGained](0x01AC-ExperienceGained.md), sharing the exact `5 x u32` reader `FUN_1400819b0` (`XPBar.lua`, `FloatText.lua`, `CombatLog.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `total_ep_gained` | total Elder Points gained this tick (`+0x00`; base gain `iVar1 = total_ep_gained - rested_ep_gained - bonus_ep_gained`) |
| 1 | 32 | u32 | `current_elder_points` | updated Elder Point progress toward the next Elder Gem (`+0x04`, stored at `world + 0x168c`, read by `GetElderPoints` `FUN_14050ccb0`) |
| 2 | 32 | u32 | `periodic_elder_points` | updated weekly Elder Point progress toward the periodic cap (`+0x08`, stored at `world + 0x1690`, read by `GetPeriodicElderPoints` `FUN_14050cce0`) |
| 3 | 32 | u32 | `rested_ep_gained` | rested Elder Points portion (`+0x0c`, passed as 2nd arg `nRested` of `ElderPointsGained` and shown as floater type `5` via `FUN_1404283d0`) |
| 4 | 32 | u32 | `bonus_ep_gained` | bonus/signature Elder Points portion (`+0x10`, subtracted from `total_ep_gained` for base EP and shown when nonzero as floater type `7` via `FUN_1404283d0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`5 x u32 = 160` bits via `FUN_1400819b0`, shared with `0x01AC`), `world + 0x168c` (`GetElderPoints`), `world + 0x1690` (`GetPeriodicElderPoints`), base EP subtraction `msg[0] - msg[3] - msg[4]`, floater types `5` and `7` (`FUN_1404283d0`), combat-log type `0x21` (`FUN_14060ae10`), and `ElderPointsGained` (`"ii"`) are `[code][lua]`-proven.
- Bonus vs signature source breakdown inside `bonus_ep_gained` (`msg[4]`) is `[inferred]` by exact structural parallel with `0x01AC ExperienceGained` (floater type `6`).
