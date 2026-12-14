---
opcode: 0x015B
name: CasterResurrectedPlayer
direction: S2C
client_functions:
  read: FUN_14008e090
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef871)
  uses: FUN_1403d90d0, FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x015B CasterResurrectedPlayer (S2C)

Notifies a dead local player that another unit has cast a resurrection spell on them, setting the pending caster-revive flag `world+0x1b88 = 1` and firing Apollo event `CasterResurrectedPlayer(strCasterName)` so the UI shows the Accept Resurrection prompt (answered via [0x015A ResurrectRequest](0x015A-ResurrectRequest.md)).

**Where in the flow:** in world (Level 1+): received when another player or NPC revives the dead local player.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `caster_unit_id` | unit ID of the resurrecting caster (`+0x00`; looked up via `FUN_1403d90d0` to pass `unit + 0x10` name string to `CasterResurrectedPlayer`, or `L""` if out of range) |
| 1 | 18 | bits | `world_or_spell_id` | 18-bit ID (`+0x04`; unread by the inline client handler) |
| 2 | 32 | u32 | `unknown_08` | 32-bit integer (`+0x08`; unread by client handler, candidate destination zone/world) |
| 3 | 32 | u32/f32 | `unknown_0c` | 32-bit value (`+0x0c`, `FUN_14006c1c0`; candidate revive X) |
| 4 | 32 | u32/f32 | `unknown_10` | 32-bit value (`+0x10`, `FUN_14006c1c0`; candidate revive Y) |
| 5 | 32 | u32/f32 | `unknown_14` | 32-bit value (`+0x14`, `FUN_14006c1c0`; candidate revive Z) |
| 6 | 32 | u32/f32 | `unknown_18` | 32-bit value (`+0x18`, `FUN_14006c1c0`; candidate revive yaw) |
| 7 | 32 | u32/f32 | `unknown_1c` | 32-bit value (`+0x1c`, `FUN_14006c1c0`; unread by client handler) |
| 8 | 1 | bool | `unknown_20` | 1-bit flag (`+0x20`; unread by client handler) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32, 18, 32, 5 x 32, 1` bits) in `FUN_14008e090` and inline handler `0x1403ef871` (`world+0x1b88 = 1`, `CasterResurrectedPlayer` `"S"`) are `[code]`-proven.
- Unproven: exact server meaning of trailing fields `1..8` (the client handler only reads `caster_unit_id`); marked `[inferred]`.
