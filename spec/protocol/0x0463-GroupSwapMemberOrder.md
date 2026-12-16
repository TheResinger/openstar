---
opcode: 0x0463
name: GroupSwapMemberOrder
direction: C2S
client_functions:
  write: FUN_1400830a0
  size: FUN_140083090
  sender: FUN_1407444e0 (GroupLib.SwapOrder) -> FUN_140601df0
status: derived
date: 2026-12-16
---

# 0x0463 GroupSwapMemberOrder (C2S)

Asks to swap two members' display positions in the primary group. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world, grouped: sent by `GroupLib.SwapOrder(nMemberIdxA, nMemberIdxB)` (`FUN_1407444e0`) through `FUN_140601df0(mgr, a - 1, b - 1)`, which resolves both members by the client's member order and sends only when both exist and differ; the native returns whether it sent. The new orders come back as [0x0438 GroupMemberOrder](_GROUPS.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | struct | ItemCharacterIdentity | `first` | the first member (`+0x08..+0x17`) |
| 2 | struct | ItemCharacterIdentity | `second` | the second member (`+0x18..+0x27`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer; nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Writer and size function (`FUN_1400830a0` / `FUN_140083090`, struct size 40) from the message registry (`spec/INDEX-opcodes.tsv`); the selector and fields from [_GROUPS.md](_GROUPS.md) §1. The writer itself was not re-read for this spec.
