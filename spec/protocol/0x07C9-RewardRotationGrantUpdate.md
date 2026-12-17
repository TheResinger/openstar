---
opcode: 0x07C9
name: RewardRotationGrantUpdate
direction: S2C
client_functions:
  read: FUN_1400a2040
  handler: FUN_1406369c0
  uses: FUN_1400a1ee0, FUN_14063a0e0
status: derived
date: 2026-12-16
---

# 0x07C9 RewardRotationGrantUpdate (S2C)

Sets the flags of a grant the reward rotation manager's grants list (`DAT_140c65c20 + 0x140`) already holds, and marks the matching rotation rewards granted.

**Where in the flow:** in world, when a bonus rotation reward the player had already received changes.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | RewardRotationGrant | `grant` | (`FUN_1400a1ee0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Handling (`FUN_1406369c0`)

Binary-searches the sorted list for the key (`content_type`, `content_id`, `reward_kind`, `reward_id`). Without a match nothing happens. A match takes the new `granted_flags`, then `FUN_14063a0e0` marks the rotation rewards granted as for [0x07C8](0x07C8-RewardRotationGrantsSnapshot.md) (a cleared bit does not unmark them). No event fires. `[code]`

## Confidence and open questions

- Wire layout and handler are read from the decompilation; not yet checked against a capture.
