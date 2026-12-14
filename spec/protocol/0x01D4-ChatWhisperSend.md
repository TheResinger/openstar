---
opcode: 0x01D4
name: ChatWhisperSend
direction: C2S
client_functions:
  write: FUN_140086600 (nested FUN_140085e30)
  size: FUN_140086550
  sender: FUN_140401e40 (`ChatChannel:Send` on Whisper `6` and AccountWhisper `34`)
  uses: FUN_14040b680 (splits `name[@realm] text`), FUN_1404015d0, FUN_140405cb0
status: derived
date: 2026-11-19
---

# 0x01D4 ChatWhisperSend (C2S)

Sends a whisper (`channel == 6`) or account whisper (`channel == 34`) to a character identified by name and realm `[code]`. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11` `[code]`.

**Where in the flow:** in world — the player sends a tell on `Whisper` (`6`) or `AccountWhisper` (`34`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `target_name` | recipient character name (`+0x00`) `[code]` |
| 1 | str | wstring | `target_realm` | recipient realm name (`+0x08`; empty string for the local player's own realm) `[code]` |
| 2 | struct | ChatTextOut | `text` | message body, `ChatFormat` ranges, and `message_id` (`+0x10..+0x2F`, `FUN_140085e30`) `[code]` |
| 3 | 1 | bool | `is_account_whisper` | `1` when sent on channel `34` (`AccountWhisper`, after resolving an account friend's online character and realm), `0` on channel `6` (`Whisper`) (`+0x30`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Stores a pending copy under `text.message_id` (`FUN_140405cb0`); server replies to the sender with [0x01C2 ChatMessageAccepted](0x01C2-ChatMessageAccepted.md), [0x01D9 ChatWhisperFailed](0x01D9-ChatWhisperFailed.md), or [0x01D3 ChatResult](0x01D3-ChatResult.md), and delivers [0x01C8 ChatMessage](0x01C8-ChatMessage.md) on channel `6` or `34` to the recipient `[code]`.
- On channel `34`, an unknown account-friend display name fails locally with `ChatAccountTellFailed(channel, strName)` without sending `[code]`.

## Evidence

- Registry entry: opcode 468 (`struct_size = 56`, `size = FUN_140086550`, `write = FUN_140086600`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086550`, `FUN_140086600`, `FUN_140085e30`, `FUN_140401e40`, `FUN_1404015d0`, `FUN_1403f4740`) matched `wstring + wstring + ChatTextOut + 1` (selector `11`) field-for-field. Kept `status: derived` because nested `ChatFormat` / `ChatFormatItem` (`_STRUCTS.md`) retain unresolved `unknown_*` fields `[unproven]`.
