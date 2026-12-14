---
opcode: 0x01B7
name: ChatChannelMemberFlags
direction: S2C
client_functions:
  read: FUN_140086e70
  dispatcher: 0x1403efd59
  handler: FUN_1404037d0
status: verified
date: 2026-11-19
---

# 0x01B7 ChatChannelMemberFlags (S2C)

Updates the local player's membership flags (`owner`, `moderator`, `muted`) on a chat channel `[code]`.

**Where in the flow:** in world — when the player becomes channel owner/moderator or is muted/unmuted `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target `(type, id)` (`+0x00..+0x0F`); ignored when the client has no matching channel object `[code]` |
| 1 | 32 | u32 | `member_flags` | stored at `channel_obj + 0x00` (`+0x10`): bit `0` (`0x1`) owner (`Channel:IsOwner`), bit `1` (`0x2`) moderator (`Channel:IsModerator`), bit `2` (`0x4`) muted (`Channel:IsMuted`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Writes `member_flags` to `channel_obj + 0x00` and fires Apollo event `ChatFlag(channel)` (`"H"`) `[code]`.

## Evidence

- Registry entry: opcode 439 (`struct_size = 24`, `read = FUN_140086e70`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086e70`, `FUN_1403ec6a0` at `0x1403efd59`, `FUN_1404037d0`) matched `(14 + 64) + 32` and `ChatFlag` (`"H"`) field-for-field. Promoted `status` from `derived` to `verified`.
