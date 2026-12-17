---
opcode: 0x07C8
name: RewardRotationGrantsSnapshot
direction: S2C
client_functions:
  read: FUN_1400a1f80
  handler: FUN_140636840
  uses: FUN_1400a1ee0, FUN_14063a760, FUN_14063a8f0, FUN_14063a0e0
status: derived
date: 2026-12-16
---

# 0x07C8 RewardRotationGrantsSnapshot (S2C)

Replaces the reward rotation manager's grants list (`DAT_140c65c20 + 0x140`, count `+0x148`): which rotation rewards the player has already received.

**Where in the flow:** in world, with the bonus reward rotations ([0x07CA RewardRotationsUpdate](0x07CA-RewardRotationsUpdate.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of grants (`+0x00`) |
| 1 | count x struct | RewardRotationGrant[count] | `grants` | (`*(+0x08)`, `FUN_1400a1ee0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Handling (`FUN_140636840`)

Empties the list, appends the grants (`FUN_14063a760`), sorts it by (`content_type`, `content_id`, `reward_kind`, `reward_id`) (`FUN_14063a8f0`, a stable index sort), then applies each grant in sorted order with `FUN_14063a0e0`: when the grant's flag bit is set (bit 31 for an essence, bit 0 for an item or modifier, nothing for other kinds), every reward of that kind in the rotation for (`content_type`, `content_id`) whose row id is `reward_id` is marked granted. Rewards are never unmarked here, and no event fires. `[code]`

## Confidence and open questions

- Wire layout and handler are read from the decompilation; not yet checked against a capture.
