---
opcode: 0x01C6
name: ChatSystemTextId
direction: S2C
client_functions:
  read: FUN_140086c10
  dispatcher: 0x1403efd1d
  handler: FUN_140403330
  uses: FUN_140003890, FUN_14034bdd0 (`LocalizedText.tbl` lookup)
status: verified
date: 2026-11-19
---

# 0x01C6 ChatSystemTextId (S2C)

Posts a parameterless localized line (`LocalizedText.tbl[text_id]`) with a localized sender name (`LocalizedText.tbl[sender_text_id]`) to a chat channel `[code][table]`.

**Where in the flow:** in world, any time — fixed localized server/system message `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target `(type, id)` (`+0x00..+0x0F`) `[code]` |
| 1 | 21 | bits | `sender_text_id` | `LocalizedText.tbl` row ID for `strSender` (`+0x10`; `0` = empty sender name) `[code][table]` |
| 2 | 21 | bits | `text_id` | `LocalizedText.tbl` row ID of the message body (`+0x14`; `0` = ignored) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Resolves `sender_text_id` and `text_id` via `FUN_14034bdd0` and posts to `channel` via `FUN_140003890` (firing `ChatMessage(channel, tMessage)` when the channel object exists and lacks flag `0x100`) `[code]`.

## Evidence

- Registry entry: opcode 454 (`struct_size = 24`, `read = FUN_140086c10`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086c10`, `FUN_1403ec6a0` at `0x1403efd1d`, `FUN_140403330`, `FUN_140003890`, `FUN_14034bdd0`) matched `(14 + 64) + 21 + 21` and `LocalizedText.tbl` posting field-for-field. Promoted `status` from `derived` to `verified`.
