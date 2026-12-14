---
opcode: 0x0158
name: ShowInstanceRestrictedDialog
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef850)
  uses: FUN_1400ea3e0 (ShowInstanceRestrictedDialog)
status: derived
date: 2026-11-18
---

# 0x0158 ShowInstanceRestrictedDialog (S2C)

Opens the non-leader 'waiting on group leader' portal dialog (`ShowInstanceRestrictedDialog()`, `InstanceSettingsRestrictedForm`).

**Where in the flow:** in world (Level 6+ Expedition / Level 10+ Dungeon portal): sent when a non-leader group member activates an unconfigured instance portal (`InstanceSettings.lua:91`); dismissed by [0x00D3 HideInstanceGameModeDialog](0x00D3-HideInstanceGameModeDialog.md) or world transfer.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `portal_unit_id` | 32-bit value (`+0x00`, unread by `0x1403ef850`; `[inferred]` portal `unit_id` symmetric with `0x0164` and `0x00D3`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`), inline handler `0x1403ef850` (`ShowInstanceRestrictedDialog`, no args), and `InstanceSettings.lua:91` are `[code][lua]`-proven.
- Meaning of the unread `u32` at `+0x00` is `[inferred]` (`portal_unit_id`).
