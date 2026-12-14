---
opcode: 0x01BF
name: ChatChannelLeft
direction: S2C
client_functions:
  read: FUN_140087020
  dispatcher: 0x1403efdaf
  handler: FUN_140403c80
status: verified
date: 2026-11-19
---

# 0x01BF ChatChannelLeft (S2C)

Removes the player from a joinable chat channel (`ChatChannel.flags & 0x80`), firing `ChatLeave` and destroying the channel object `[code]`.

**Where in the flow:** in world — after leaving, being kicked or banned, or when the server removes a zone channel `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | `(type, id)` of the channel left (`+0x00..+0x0F`) `[code]` |
| 1 | 2 | bits | `reason` | `0` = left voluntarily, `1` = kicked (`bKicked = true`), `2` = banned (`bBanned = true`) (`+0x10`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Processed only for channels whose `ChatChannel.tbl` row has flag `0x80`; fires Apollo event `ChatLeave(channel, bKicked, bBanned)` (`"Hbb"`) and destroys the channel object `[code]`.

## Evidence

- Registry entry: opcode 447 (`struct_size = 24`, `read = FUN_140087020`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140087020`, `FUN_1403ec6a0` at `0x1403efdaf`, `FUN_140403c80`) matched `(14 + 64) + 2` and `ChatLeave` (`"Hbb"`) field-for-field. Promoted `status` from `derived` to `verified`.
