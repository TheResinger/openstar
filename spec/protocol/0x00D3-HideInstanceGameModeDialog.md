---
opcode: 0x00D3
name: HideInstanceGameModeDialog
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef82c)
  uses: FUN_1400ea3e0 (HideInstanceGameModeDialog)
status: derived
date: 2026-11-18
---

# 0x00D3 HideInstanceGameModeDialog (S2C)

Closes an open Instance Settings / Restricted portal dialog without echoing [0x00D2 CloseInstanceSettings](0x00D2-CloseInstanceSettings.md) back to the server (`HideInstanceGameModeDialog(false)`).

**Where in the flow:** in world (Level 6+ Shiphand / Level 10+ Dungeon portal): server dismissal of [0x0164 InstanceSettingsDialog](0x0164-InstanceSettingsDialog.md) or [0x0158 ShowInstanceRestrictedDialog](0x0158-ShowInstanceRestrictedDialog.md) (`InstanceSettings.lua:307`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `portal_unit_id` | 32-bit value (`+0x00`, unread by `0x1403ef82c`; `[inferred]` portal `unit_id` matching `0x00D2` / `0x0164`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`), inline handler `0x1403ef82c` passing `bNeedToNotifyServer = false` (`XOR R9D, R9D`, format `"b"`) to `HideInstanceGameModeDialog`, and `InstanceSettings.lua:307` are `[code][lua]`-proven.
- Meaning of the unread `u32` at `+0x00` is `[inferred]` (`portal_unit_id` symmetric with `0x00D2` and `0x0164`).
