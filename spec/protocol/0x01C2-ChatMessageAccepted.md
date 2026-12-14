---
opcode: 0x01C2
name: ChatMessageAccepted
direction: S2C
client_functions:
  read: FUN_140086d20 (nested FUN_140085790)
  dispatcher: 0x1403efd3b
  handler: FUN_140403400
  uses: FUN_140402f20 (echoes pending message as `is_self = 1`), FUN_140405e00 (frees pending slot)
status: derived
date: 2026-11-19
---

# 0x01C2 ChatMessageAccepted (S2C)

Positive acknowledgement to the sender's own [0x01C3 ChatSend](0x01C3-ChatSend.md) or [0x01D4 ChatWhisperSend](0x01D4-ChatWhisperSend.md): resolves linked inventory items (`ChatFormat` type `9` -> `8`), echoes the pending outgoing text locally via `FUN_140402f20` (`is_self = 1`), and frees the pending slot `[code]`.

**Where in the flow:** in world — server acknowledgement of a chat line sent by this client `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `message_id` | client `ChatTextOut.message_id` slot in `mgr + 0xF8` (`+0x00`; `0` or unknown slot frees/ignores without displaying) `[code]` |
| 1 | 1 | bool | `is_gm` | copied to `is_gm` (`+0x10` of synthetic `0x01C8` record, Lua `bGM`) (`+0x04`) `[code]` |
| 2 | 5 | bits | `item_count` | number of `ChatFormatItem` records (`+0x08`) `[code]` |
| 3 | item_count x struct | ChatFormatItem[item_count] | `items` | resolved item records (`+0x10`, `FUN_140085790`); upgrades matching `ChatFormat` type `9` (`item_guid`) segments in the pending message to type `8` (`ItemFull`) `[code]` |
| 4 | str | wstring | `sender_name` | echoed `strSender` (`+0x18`; for whispers, the recipient/echo label displayed locally) `[code]` |
| 5 | str | wstring | `sender_realm` | echoed `strRealmName` (`+0x20`) `[code]` |
| 6 | 32 | u32 | `unit_id` | speaker unit ID (`+0x28`, `unitSource` / chat bubble anchor) `[code]` |
| 7 | 8 | u8 | `premium_tier` | echoed `nPremiumTier` (`+0x2C`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Builds a synthetic [0x01C8](0x01C8-ChatMessage.md) struct with `is_self = 1`, `is_auto_response = 0`, zero sender identity, and local presence state (`world + 0x6B28`), dispatching through `FUN_140402f20` on the original channel (`6` Whisper or `34` AccountWhisper for pending whispers) `[code]`.
- Frees `message_id` via `FUN_140405e00`; unacknowledged pending messages expire silently after 30 s (`FUN_140405cb0` / `FUN_14040acf0`), so without `0x01C2` the sender never sees their own chat line `[code]`.

## Evidence

- Registry entry: opcode 450 (`struct_size = 48`, `read = FUN_140086d20`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086d20`, `FUN_140085790`, `FUN_1403ec6a0` at `0x1403efd3b`, `FUN_140403400`, `FUN_140402f20`) matched the top-level layout and echo synthesis field-for-field. Kept `status: derived` because nested `ChatFormatItem` (`_STRUCTS.md`) retains unresolved `unknown_*` per-instance item fields `[unproven]`.
