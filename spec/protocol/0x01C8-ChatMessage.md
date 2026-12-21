---
opcode: 0x01C8
name: ChatMessage
direction: S2C
client_functions:
  read: FUN_140086ac0 (nested FUN_1400852f0, FUN_140086410)
  dispatcher: 0x1403efd07
  handler: FUN_140402f20
  uses: FUN_1404045c0 (`ChatMessage` event), FUN_140408850 (segment builder), FUN_140405ac0 (`nReportId`)
status: derived
date: 2026-11-19
---

# 0x01C8 ChatMessage (S2C)

Delivers an inbound chat line on a channel (Say, Yell, Zone, Party, Guild, Whisper, AccountWhisper, Custom, System, etc.) `[code]`.

**Where in the flow:** in world, any time — inbound chat message to recipients (the sender's own outgoing message is echoed via [0x01C2 ChatMessageAccepted](0x01C2-ChatMessageAccepted.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target `(type, id)` (`+0x00..+0x0F`); ignored when the client has no matching channel object `[code]` |
| 1 | 1 | bool | `is_gm` | Lua `bGM` (`+0x10`, key at `0x140af8898`) `[code]` |
| 2 | 1 | bool | `is_self` | Lua `bSelf` (`+0x14`); when `0`, `FUN_140405ac0` records `(sender, sender_name, text)` in the spam-report ring and emits `nReportId` (`0x140af87f8`) `[code]` |
| 3 | 1 | bool | `is_auto_response` | Lua `bAutoResponse` (`+0x18`); also suppresses `bShowChatBubble` when nonzero `[code]` |
| 4 | struct | ChatCharacterIdentity | `sender` | sender `(realm_id, character_id)` (`+0x20..+0x2F`, `FUN_1400852f0`); dropped silently when ignored (`world + 0x68E8`, `entry + 0xD0 == 1`), or on channel `34` (`AccountWhisper`) when `is_self == 0` and not an account friend (`FUN_1405e2090`); `{0, 0}` for system lines `[code]` |
| 5 | str | wstring | `sender_name` | Lua `strSender` (`+0x30`, `0x140af8870`) `[code]` |
| 6 | str | wstring | `sender_realm` | Lua `strRealmName` (`+0x38`, `0x140af8850`) `[code]` |
| 7 | 3 | bits | `presence_state` | Lua `nPresenceState` (`+0x40`, `0x140af87b8`, `FriendshipLib.AccountPresenceState_*`; always emitted: `FUN_1404045c0` writes it with `FUN_1400f06f0` unconditionally) `[code]` |
| 8 | struct | ChatText | `text` | body text, `ChatFormat` ranges, `bCrossFaction`, and unused `message_id` (`+0x48..+0x67`, `FUN_140086410`) `[code]` |
| 9 | 32 | u32 | `unit_id` | speaker unit ID (`+0x68`, `0` = none; populates `unitSource` when known and enables `bShowChatBubble` when `ChatChannel.flags & 0x10` and `is_auto_response == 0`) `[code]` |
| 10 | 8 | u8 | `premium_tier` | Lua `nPremiumTier` (`+0x6C`, `FUN_14006be30`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Fires Apollo event `ChatMessage(channel, tMessage)` (`"HT"`) with `{bAutoResponse, bGM, bSelf, strSender, strRealmName, nPresenceState, arMessageSegments, unitSource, bShowChatBubble, bCrossFaction, nReportId, nPremiumTier}` unless `channel` is missing or has `ChatChannel.flags & 0x100` (`Support`) `[code]`.
- `nReportId` is written only when it is nonzero; every other key always is, `unitSource` only for a unit the client knows (`FUN_1403d90d0`) `[code]`.
- Before posting, `FUN_140402f20` drops the line when the sender identity has both halves set and the friendship manager's entry for it (`world + 0x68e8` hash) has type `1` (Ignore); and drops an `AccountWhisper` (`34`) line with `is_self == 0` when no account friend lists that character (`FUN_1405e2090`). `bShowChatBubble` is set when the channel's row has flag `0x10`, `unit_id` names a unit the client knows and `is_auto_response == 0` `[code]`.
- `FUN_140405ac0` (report ring, `mgr + 0xd8..+0xf0`, `0x30`-byte slots): raises the counter at `mgr + 0xe0` by one, writes it, the sender identity, name, text and the system time into slot `counter % size`, and returns the counter, which is `nReportId` (first id `1`) `[code]`.
- When profanity filtering is enabled, `FUN_140402f20` appends `ChatFormat` type `7` ranges over matched words, replacing characters with `#`; `FUN_140408850` splits `arMessageSegments` and garbles `#`-masked `Alien` (type `1`) ranges with PRNG `FUN_1401ae310` `[code]`.

## Evidence

- Registry entry: opcode 456 (`struct_size = 112`, `read = FUN_140086ac0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086ac0`, `FUN_1400852f0`, `FUN_140086410`, `FUN_1403ec6a0` at `0x1403efd07`, `FUN_140402f20`, `FUN_1404045c0`, `FUN_140408850`) matched all 11 top-level fields and Lua `tMessage` keys field-for-field. Kept `status: derived` because nested `ChatText` / `ChatFormat` / `ChatFormatItem` (`_STRUCTS.md`) retain unresolved `unknown_*` fields `[unproven]`.
