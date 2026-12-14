---
opcode: 0x00AF
name: AchievementUpdate
direction: S2C
client_functions:
  read: FUN_14008c590
  handler: FUN_140611f20 (world dispatcher case 0x1403eed64)
  uses: FUN_14008c450, FUN_140643f00
status: derived
date: 2026-11-18
---

# 0x00AF AchievementUpdate (S2C)

Applies one or more live achievement updates, completions, or revocations (`silent = 0`), firing `AlertAchievement`, `AchievementGranted`, `AchievementUpdated`, `ProfessionAchievementUpdated`, `TradeskillAchievementUpdate`, and `TradeskillAchievementComplete` as applicable.

**Where in the flow:** in world (Level 1+): live achievement progress, grant, or reset.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `revoke` | `0` = create/update achievement progress; `1` = destroy and erase progress entry from `DAT_140c65c28 + 0x68` (`+0x00`) |
| 1 | 32 | u32 | `count` | number of `AchievementRecord` entries (`+0x04`) |
| 2 | count x struct | AchievementRecord[count] | `records` | updated achievement records (`*(+0x08)`, `143` bits each via `FUN_14008c450`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`bool revoke`, `u32 count`, `AchievementRecord[count]`) and all event/revocation branches in `FUN_140611f20` / `FUN_140643f00` are `[code][table]`-proven.
