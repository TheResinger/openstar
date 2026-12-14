---
opcode: 0x01C0
name: ChatChannelMemberList
direction: S2C
client_functions:
  read: FUN_140087090
  dispatcher: 0x1403efdbe
  handler: FUN_140403d70
  uses: FUN_140401b70 (replaces channel member list)
status: derived
date: 2026-11-19
---

# 0x01C0 ChatChannelMemberList (S2C)

Delivers the member roster and per-member moderation flags of a chat channel `[code]`.

**Where in the flow:** in world — server reply to `Channel:RequestMembers()` (`0x01D2`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | `(type, id)` of the channel (`+0x00..+0x0F`) `[code]` |
| 1 | 32 | u32 | `member_count` | number of members (`+0x10`) `[code]` |
| 2 | member_count x str | wstring[member_count] | `member_names` | member names (`+0x18`, copied up to 32 wide characters per entry) `[code]` |
| 3 | member_count x 32 | u32[member_count] | `member_flags` | raw block of `member_count * 4` bytes (`+0x20`, `FUN_140337160`): bit `0` owner (`bIsChannelOwner`), bit `1` moderator (`bIsModerator`), bit `2` muted (`bIsMuted`) `[code][lua]` |
| 4 | 1 | bool | `unknown_28` | trailing 1-bit flag (`+0x28`), unread by `FUN_140403d70` `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Replaces the channel object's member list (`FUN_140401b70`) and fires Apollo event `ChatList(channel)` (`"H"`) `[code]`.

## Evidence

- Registry entry: opcode 448 (`struct_size = 48`, `read = FUN_140087090`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140087090`, `FUN_1403ec6a0` at `0x1403efdbe`, `FUN_140403d70`, `FUN_140401b70`) matched `(14 + 64) + 32 + member_count * wstring + member_count * 32 + 1` and `ChatList` (`"H"`) field-for-field. Kept `status: derived` because `unknown_28` (`+0x28`) is unread by `FUN_140403d70` `[unproven]`.
