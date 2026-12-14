---
opcode: 0x01C3
name: ChatSend
direction: C2S
client_functions:
  write: FUN_140086520 (nested FUN_140085170, FUN_140085e30)
  size: FUN_140086510
  sender: FUN_140401e40 (`ChatChannel:Send`, method table `0x140c5ceb0`)
  uses: FUN_140401510, FUN_140402720 (parse links/formats), FUN_140405cb0 (assign `message_id`)
status: derived
date: 2026-11-19
---

# 0x01C3 ChatSend (C2S)

Sends a chat line on a non-whisper channel (Say, Yell, Party, Zone, Guild, Custom, etc.; Whisper `6` and AccountWhisper `34` use [0x01D4 ChatWhisperSend](0x01D4-ChatWhisperSend.md)) `[code]`. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11` `[code]`.

**Where in the flow:** in world — the player submits a chat message via `Channel:Send(strText)` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target `(type, id)` (`+0x00..+0x0F`, `FUN_140085170`; `id = 0` for static channels) `[code]` |
| 1 | struct | ChatTextOut | `text` | message text, `ChatFormat` ranges, and `message_id` (`+0x10..+0x2F`, `FUN_140085e30`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Stores a pending copy under `text.message_id` (`mgr + 0xF8`, 30 s timeout in `FUN_140405cb0`) and awaits [0x01C2 ChatMessageAccepted](0x01C2-ChatMessageAccepted.md) or [0x01D3 ChatResult](0x01D3-ChatResult.md) while other recipients receive [0x01C8 ChatMessage](0x01C8-ChatMessage.md) `[code]`.
- Channel `1` (`Command`) executes local slash commands without sending; channels `6` and `34` route through [0x01D4](0x01D4-ChatWhisperSend.md) `[code]`.
- Inventory item links are encoded as `ChatFormat` type `9` (`item_guid`) so the server can expand them to type `8` (`ChatFormatItem`) in `0x01C2` / `0x01C8` `[code]`.

## Evidence

- Registry entry: opcode 451 (`struct_size = 48`, `size = FUN_140086510`, `write = FUN_140086520`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086510`, `FUN_140086520`, `FUN_140085170`, `FUN_140085e30`, `FUN_140401e40`, `FUN_140402720`, `FUN_1403f4740`) matched `ChatChannelId + ChatTextOut` (selector `11`) field-for-field. Kept `status: derived` because nested `ChatFormat` / `ChatFormatItem` (`_STRUCTS.md`) retain unresolved `unknown_*` fields `[unproven]`.
