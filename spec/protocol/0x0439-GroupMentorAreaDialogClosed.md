---
opcode: 0x0439
name: GroupMentorAreaDialogClosed
direction: C2S
client_functions:
  write: FUN_140083320
  size: FUN_140083310
  sender: FUN_140743010 (GroupLib.CloseMentoringAOIDialog) -> FUN_1406052d0
status: derived
date: 2026-12-16
---

# 0x0439 GroupMentorAreaDialogClosed (C2S)

Tells the server the player closed the "mentor left the area" dialog. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world, grouped: sent by `GroupLib.CloseMentoringAOIDialog()` (`FUN_140743010 -> FUN_1406052d0`), the answer to the dialog [0x043A GroupMentorLeftArea](_GROUPS.md) opens. `FUN_1406052d0` sends only with a primary group (`mgr + 0x40`) that has members, and when the current world's `World.tbl` row (`world + 0x7258`) is absent or its `type` (`+0x14`) is 0.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | struct | ItemCharacterIdentity | `self_identity` | the player (`+0x08..+0x17`, copied from `mgr + 0x50` / `+0x58`, the self identity 0x0427 stores) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer; nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Writer and size function (`FUN_140083320` / `FUN_140083310`, the same as [0x0428 GroupKick](0x0428-GroupKick.md): `u64` + `ItemCharacterIdentity`, struct size 24) from the message registry (`spec/INDEX-opcodes.tsv`); the selector and fields from [_GROUPS.md](_GROUPS.md) §1.
- The sender's checks are read from `FUN_1406052d0`; `world + 0x7258` is the current world's `World.tbl` row (`FUN_1403e70d0` stores it; `Unit:IsRallied`, `crates/lua/src/unit.rs`).
