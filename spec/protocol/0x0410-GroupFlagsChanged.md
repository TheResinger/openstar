---
opcode: 0x0410
name: GroupFlagsChanged
direction: S2C
client_functions:
  read: FUN_140083850
  handler: FUN_140602ca0 (world dispatcher case 0x1403f05ee)
status: derived
date: 2026-11-18
---

# 0x0410 GroupFlagsChanged (S2C)

Updates a group's 32-bit flags word (`group + 0x08`) and fires `Group_FlagsChanged()`.

**Where in the flow:** in world (Level 2+ Party / Raid): server broadcast after [0x0406 GroupSetFlags](0x0406-GroupSetFlags.md) or server-initiated raid/queue/instance flag transitions.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target group ID (`+0x00`, matched against primary/secondary `group + 0x48`) |
| 1 | 32 | u32 | `unknown_8` | unread by `FUN_140602ca0` (`+0x08`, shared Group notification header slot) |
| 2 | 32 | u32 | `flags` | updated group flag bitmask (`+0x0c`, stored at `group + 0x08` preserving client cross-faction bit `0x100`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `u32`, `u32` via `FUN_140083850`) and `FUN_140602ca0` (`Group_FlagsChanged`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
- `unknown_8` (`+0x08`) is unread by the client (`[inferred]` sequence/change serial shared with `0x0405`, `0x042F`, `0x0437`, `0x0447`, `0x0450`, `0x0462`).
