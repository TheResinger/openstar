---
opcode: 0x07C7
name: RewardRotationGrantRemove
direction: S2C
client_functions:
  read: FUN_1400a2040
  handler: FUN_140636ac0
  uses: FUN_1400a1ee0, FUN_14063abc0, FUN_14063a270
status: derived
date: 2026-12-16
---

# 0x07C7 RewardRotationGrantRemove (S2C)

Removes a grant from the reward rotation manager's grants list (`DAT_140c65c20 + 0x140`) and unmarks the matching rotation rewards.

**Where in the flow:** in world, when a bonus rotation reward no longer counts as received.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | RewardRotationGrant | `grant` | (`FUN_1400a1ee0`; `granted_flags` is not read by the handler) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Handling (`FUN_140636ac0`)

Binary-searches the sorted list for the key (`content_type`, `content_id`, `reward_kind`, `reward_id`) and erases the match (`FUN_14063abc0`). Whether or not one was found, `FUN_14063a270` clears the granted mark of every reward of `reward_kind` (1 / 2 / 3) in the rotation for (`content_type`, `content_id`) whose row id is `reward_id`. No event fires. `[code]`

## Confidence and open questions

- Wire layout and handler are read from the decompilation; not yet checked against a capture.
