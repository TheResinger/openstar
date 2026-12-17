---
opcode: 0x07CB
name: RewardRotationGrantAdd
direction: S2C
client_functions:
  read: FUN_1400a2040
  handler: FUN_1406368d0
  uses: FUN_1400a1ee0, FUN_14063a810, FUN_14063a0e0
status: derived
date: 2026-12-16
---

# 0x07CB RewardRotationGrantAdd (S2C)

Adds one grant to the reward rotation manager's grants list (`DAT_140c65c20 + 0x140`), or sets the flags of the grant with the same key, and marks the matching rotation rewards granted.

**Where in the flow:** in world, when the player receives a bonus rotation reward.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | RewardRotationGrant | `grant` | (`FUN_1400a1ee0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Handling (`FUN_1406368d0`)

Binary-searches the sorted list for the key (`content_type`, `content_id`, `reward_kind`, `reward_id`): a match takes the new `granted_flags`; otherwise the grant is inserted at its sorted place (`FUN_14063a810`). Then `FUN_14063a0e0` marks the rotation rewards granted as for [0x07C8](0x07C8-RewardRotationGrantsSnapshot.md). No event fires. `[code]`

## Confidence and open questions

- Wire layout and handler are read from the decompilation; not yet checked against a capture.
