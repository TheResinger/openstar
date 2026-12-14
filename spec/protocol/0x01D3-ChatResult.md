---
opcode: 0x01D3
name: ChatResult
direction: S2C
client_functions:
  read: FUN_1400869d0
  dispatcher: 0x1403efd68
  handler: FUN_140403850
  uses: FUN_140405e00 (frees pending message)
status: verified
date: 2026-11-19
---

# 0x01D3 ChatResult (S2C)

Reports a channel result / error code for an outgoing chat message or channel command and drops any associated pending outgoing message `[code]`.

**Where in the flow:** in world — negative or status reply to [0x01C3](0x01C3-ChatSend.md), [0x01D4](0x01D4-ChatWhisperSend.md), or a channel command `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target `(type, id)` (`+0x00..+0x0F`); ignored when the client has no matching channel object `[code]` |
| 1 | 5 | bits | `result` | `ChatSystemLib.ChatChannelResult_*` (`+0x10`: `1` DoesntExist, `2` BadPassword, `3` NoPermissions, `4` NoSpeaking, `5` Muted, `6` Throttled, `8` NotInGroup, `9` NotInGuild, `10` NotInSociety, `11` NotGuildOfficer, `12` AlreadyMember, `13` BadName, `14` NotMember, `15` NotInWarParty, `16` NotWarPartyOfficer, `17` InvalidMessageText, `18` InvalidPasswordText, `19` TruncatedText, `20` InvalidCharacterName, `21` GMMuted, `23` TooManyCustomChannels, `24` MissingEntitlement) `[code][lua]` |
| 2 | 16 | u16 | `message_id` | pending `ChatTextOut.message_id` to free without echoing (`+0x14`; `0` = none) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Frees `message_id` (`FUN_140405e00`) and fires Apollo event `ChatResult(channel, eResult)` (`"Hi"`) unless `ChatChannel.flags & 0x100` (on `Support` channel `19`, results `4, 17, 22` route to the support window) `[code]`.

## Evidence

- Registry entry: opcode 467 (`struct_size = 24`, `read = FUN_1400869d0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400869d0`, `FUN_1403ec6a0` at `0x1403efd68`, `FUN_140403850`, `FUN_140405e00`) matched `(14 + 64) + 5 + 16` and `ChatResult` (`"Hi"`) field-for-field. Promoted `status` from `derived` to `verified`.
