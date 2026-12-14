---
opcode: 0x03BD
name: FriendshipInvitesMarkSeen
direction: C2S
client_functions:
  write: FUN_14009b8f0
  size: FUN_14009b8d0
  sender: FUN_1405df820 <- FUN_1405de890 <- FUN_14070d9d0 (FriendshipLib.InviteMarkSeen)
status: derived
date: 2026-11-18
---

# 0x03BD FriendshipInvitesMarkSeen (C2S)

Flushes a batch of character-friend invitation UUIDs that have been marked as seen. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+ Social panel): `FriendshipLib.InviteMarkSeen(nInviteId)` (`FUN_14070d9d0` -> `FUN_1405de890`) queues unseen invite IDs into `world + 0x6b48`, and `FUN_1405df820` flushes up to `255` IDs via `0x03BD`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `count` | number of 64-bit invite IDs in `invite_uuids` (`+0x00`) |
| 1 | 64 × count | u64[] | `invite_uuids` | seen character-invite UUIDs (`*(+0x08)`, `FUN_1403360d0` over `count * 8` bytes) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u8 count` + `count * 64` bits via `FUN_14009b8d0` / `FUN_14009b8f0`) and batch sender `FUN_1405df820` (`FUN_1403f4740` selector `11`) are `[code][lua]`-proven.
