---
opcode: 0x01D9
name: ChatWhisperFailed
direction: S2C
client_functions:
  read: FUN_140086a50
  dispatcher: 0x1403efd77
  handler: FUN_140403970
  uses: FUN_140405e00 (frees pending message)
status: verified
date: 2026-11-19
---

# 0x01D9 ChatWhisperFailed (S2C)

Reports that a pending whisper (`message_id`) could not be delivered because `target_name` does not exist or is offline `[code]`.

**Where in the flow:** in world — negative reply to [0x01D4 ChatWhisperSend](0x01D4-ChatWhisperSend.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `target_name` | undeliverable recipient name (`+0x00`, Lua `strCharacterTo`) `[code]` |
| 1 | 1 | bool | `is_account_whisper` | `0` = lookup channel `6` (`Whisper`), `1` = lookup channel `34` (`AccountWhisper`) (`+0x08`) `[code]` |
| 2 | 16 | u16 | `message_id` | pending `ChatTextOut.message_id` freed via `FUN_140405e00` (`+0x0C`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Frees `message_id` (`FUN_140405e00`) and fires Apollo event `ChatTellFailed(channel, strCharacterTo)` (`"HS"`) `[code]`.

## Evidence

- Registry entry: opcode 473 (`struct_size = 16`, `read = FUN_140086a50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086a50`, `FUN_1403ec6a0` at `0x1403efd77`, `FUN_140403970`, `FUN_140405e00`) matched `wstring + 1 + 16` and `ChatTellFailed` (`"HS"`) field-for-field. Promoted `status` from `derived` to `verified`.
