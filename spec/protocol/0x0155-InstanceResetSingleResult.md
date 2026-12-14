---
opcode: 0x0155
name: InstanceResetSingleResult
direction: S2C
client_functions:
  read: FUN_14007c0c0
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef826 -> 0x1403ef805)
  uses: FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x0155 InstanceResetSingleResult (S2C)

Reports the outcome of a single-instance reset request (`GameLib.ResetSingleInstance`), sharing the `OnInstanceResetResult(bSuccess)` Apollo event emission at `0x1403ef805` with `0x0154`.

**Where in the flow:** in world (Level 6+ Expeditions / Level 10+ Dungeons, or `/resetinstances`): server reply to `ResetSingleInstance`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `instance_or_world_id` | 15-bit instance/world ID (`+0x00`; unread by the shared event jump at `0x1403ef826`) |
| 1 | 1 | bool | `succeeded` | `1` if reset succeeded, `0` if failed (`+0x04`, passed as format `"b"` to `OnInstanceResetResult`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`15` bits + `1` bit) in `FUN_14007c0c0` and shared dispatcher tail `0x1403ef826 -> 0x1403ef805` (`OnInstanceResetResult`, format `"b"`) are `[code]`-proven.
