---
opcode: 0x01CA
name: ChatSystemText
direction: S2C
client_functions:
  read: FUN_140086c90
  dispatcher: 0x1403efd2c
  handler: FUN_1404033a0
  uses: FUN_140003890, FUN_14034bdd0 (`LocalizedText.tbl` lookup)
status: verified
date: 2026-11-19
---

# 0x01CA ChatSystemText (S2C)

Posts a free-text `wstring` line to a chat channel with a localized sender name (`LocalizedText.tbl[sender_text_id]`) `[code][table]`.

**Where in the flow:** in world, any time — server-authored free-text chat/system message `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target `(type, id)` (`+0x00..+0x0F`, e.g. `{2, 0}` for `System`) `[code]` |
| 1 | 21 | bits | `sender_text_id` | `LocalizedText.tbl` row ID for `strSender` (`+0x10`; `0` = empty sender name) `[code][table]` |
| 2 | str | wstring | `text` | message text (`+0x18`; ignored when null or empty) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Resolves `sender_text_id` via `FUN_14034bdd0` and posts `text` to `channel` via `FUN_140003890` (`ChatMessage(channel, tMessage)` with one plain segment and all boolean flags false) `[code]`.

## Evidence

- Registry entry: opcode 458 (`struct_size = 32`, `read = FUN_140086c90`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086c90`, `FUN_1403ec6a0` at `0x1403efd2c`, `FUN_1404033a0`, `FUN_140003890`, `FUN_14034bdd0`) matched `(14 + 64) + 21 + wstring` and `FUN_140003890` posting field-for-field. Promoted `status` from `derived` to `verified`.
