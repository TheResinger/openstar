---
opcode: 0x043B
name: GroupCancelMentoring
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_140742fa0 (GroupLib.CancelMentoring) -> FUN_140605210
status: derived
date: 2026-12-16
---

# 0x043B GroupCancelMentoring (C2S)

Asks to stop mentoring in the player's primary group. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world, grouped: sent by `GroupLib.CancelMentoring()` (`FUN_140742fa0 -> FUN_140605210`). The client sends it only with a primary group that has members (`mgr + 0x40`, `group + 0x60`), when `world + 0x7258` is unset or its `+0x14` is zero, and when the player's own member is found (`FUN_14079ee60(group, mgr + 0x50, &idx)`). Otherwise, with `world + 0x7258 / +0x14` set, it fires `Group_Operation_Result` with result 23 (`MentoringNotAllowed`) instead (`FUN_140604e20(mgr, mgr + 0x50, 0x17)`). The mentoring change comes back as [0x0441 GroupMentorChanged](_GROUPS.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (one 64-bit value, `FUN_14007d830` / `FUN_14007d840`) and the sender (`FUN_140742fa0 -> FUN_140605210`) are `[code]`.
- `[unproven]`: what `world + 0x7258` and its `+0x14` are (a state that forbids mentoring).
