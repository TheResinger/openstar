---
opcode: 0x045C
name: GroupSetMemberOrder
direction: C2S
client_functions:
  write: FUN_140083190
  size: FUN_140083180
  sender: FUN_140744550 (GroupLib.SetOrder) -> FUN_140601f00
status: derived
date: 2026-12-16
---

# 0x045C GroupSetMemberOrder (C2S)

Asks to move a member of the primary group to a display position (Lua `nOrder`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world, grouped: sent by `GroupLib.SetOrder(nMemberIdx, nOrder)` (`FUN_140744550`, both read with `FUN_140056d60`) through `FUN_140601f00(mgr, nMemberIdx - 1, nOrder)`, which resolves the member by the client's member order (0 = the player's own row `group + 0x68`, then the others in slot order) and returns whether it sent. The new orders come back as [0x0438 GroupMemberOrder](_GROUPS.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | struct | ItemCharacterIdentity | `target` | the member (`+0x08..+0x17`, member `+0x10` / `+0x18`) |
| 2 | 32 | u32 | `order` | the Lua `nOrder` argument as given (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer; nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Writer and size function (`FUN_140083190` / `FUN_140083180`, struct size 32) from the message registry (`spec/INDEX-opcodes.tsv`); the selector and field widths from [_GROUPS.md](_GROUPS.md) §1. The writer itself was not re-read for this spec.
- `[unproven]`: whether `order` is 0- or 1-based on the wire (`GetGroupMember` shows member `+0x0C` + 1 as `nOrder`; the sender passes the argument through).
