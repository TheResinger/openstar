---
opcode: 0x0153
name: ResetSingleInstance
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_1407017d0 (GameLib.ResetSingleInstance)
status: derived
date: 2026-11-18
---

# 0x0153 ResetSingleInstance (C2S)

Requests resetting the existing saved instance associated with the currently open instance portal (`portal_unit_id`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 6+ Expedition / Level 10+ Dungeon portal): sent by `GameLib.ResetSingleInstance()` (`FUN_1407017d0`, `InstanceSettings.lua:304` `OnReset`) using `world + 0x7d84` stored by [0x0164 InstanceSettingsDialog](0x0164-InstanceSettingsDialog.md). Server replies with [0x0155 InstanceResetSingleResult](0x0155-InstanceResetSingleResult.md) or [0x0154 InstanceResetError](0x0154-InstanceResetError.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `portal_unit_id` | world unit ID of the active instance portal (`+0x00`, copied from `world + 0x7d84`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007d000` / `FUN_14007d010`), `GameLib.ResetSingleInstance` (`FUN_1407017d0`, `140b73140`), and `InstanceSettings.lua:304` are `[code][lua]`-proven.
