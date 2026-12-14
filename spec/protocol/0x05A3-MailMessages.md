---
opcode: 0x05A3
name: MailMessages
direction: S2C
client_functions:
  read: FUN_1400a9f60 (record: FUN_1400a9900, sender: FUN_1400852f0, attachment: FUN_1400a9450)
  write: FUN_1400a9db0 (record: FUN_1400a9540, sender: FUN_140085170, attachment: FUN_1400a9260)
  size: FUN_1400a9cb0
  dispatch: 0x1403ef1bb (in FUN_1403ec6a0)
  handler: FUN_14062a340 (calls FUN_140629c20 and FUN_140430650)
  uses: FUN_14079fd90, FUN_1401e82f0, FUN_1401e83a0, FUN_14062b370, FUN_140629a50, FUN_1406b33f0, FUN_1406b1300
status: derived
date: 2026-11-18
---

# 0x05A3 MailMessages (S2C)

Delivers one or more complete mail messages (headers, body text or template IDs, gift/CoD amounts, expiration countdown, flags, sender identity, and item attachment previews) into the client's `CMailSystem` inbox cache (`world + 0x6bc8`), firing `"AvailableMail"` (and `"AlertMailInfo"` + new-mail sound when `is_new_mail == true`).

**Where in the flow:**
1. **On world entry** (mail is **not** part of `0x025E`): the server sends `0x05A3` with `is_new_mail = false` containing the character's current inbox (if non-empty) so the HUD `InterfaceMenuList` unread badge (`CalculateMailAlert`) and `MailSystemLib.GetInbox()` are populated immediately without visiting a mailbox.
2. **During play whenever a new mail is delivered** (instant player/NPC/auction/CoD-payment/returned mail, or when an `Hour` / `Day` delivery timer matures): the server pushes `0x05A3` with `is_new_mail = true` and `count = 1`.
See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `is_new_mail` | `0` = initial world-entry / silent sync; `1` = newly arrived mail (plays `PlayUINewMailReceivedSFX` in `Mail.lua:399` and emits `"AlertMailInfo"` in `FUN_140430650`) |
| 1 | 32 | u32 | `count` | number of `MailHeaderRecord` elements (`+0x04`) |
| 2 | count x struct | MailHeaderRecord[count] | `messages` | array at `*(+0x08)`, `0x68` bytes per element in packet memory; see [_STRUCTS.md](_STRUCTS.md#mailheaderrecord) |

Each `MailHeaderRecord` (`FUN_1400a9900`) contains in wire order:
0. `mail_id` (`64` bits `u64`, `+0x00` -> `mail+0x08`; must be nonzero; retail GUID tag `0x0500000000000000 | u32_id`).
1. `sender_type` (`32` bits `u32`, `+0x08` -> `mail+0x10`): `0` = `Character`, `1` = `Creature` (NPC), `2` = `GMMail`, `4` = `CommodityAuction`, `5` = `ItemAuction`.
2. `template_type` (`14` bits, `+0x0c` -> `mail+0x14`): `0` for normal player/NPC mail; nonzero selects parameter formatting in `FUN_1406b1300` when `body_text_id != 0`.
3. `subject` (`wstring`, `+0x10` -> `mail+0x18`).
4. `body` (`wstring`, `+0x18` -> `mail+0x20`).
5. `subject_text_id` (`21` bits, `+0x20` -> `mail+0x28`): `LocalizedText.tbl` ID (`0` = use literal `subject`).
6. `body_text_id` (`21` bits, `+0x24` -> `mail+0x2c`): `LocalizedText.tbl` ID (`0` = use literal `body`).
7. `sender_creature_id` (`18` bits, `+0x28` -> `mail+0x30`): `Creature2.tbl` ID (`0` for player mail).
8. `gift_currency_type` (`4` bits, `+0x2c` -> `mail+0x34`): `Money.CodeEnumCurrencyType` (`1` = Credits/Gold).
9. `gift_amount` (`64` bits `u64`, `+0x30` -> `mail+0x38`, Lua `monGift`).
10. `cod_amount` (`64` bits `u64`, `+0x38` -> `mail+0x40`, Lua `monCod`, always Credits).
11. `expiration_days` (`32` bits `f32`, `+0x40`, IEEE float days remaining, e.g. `30.0f` = `0x41f00000`; converted to `FILETIME` at `mail+0x70` by `FUN_1401e82f0`).
12. `flags` (`32` bits `u32`, `+0x44` -> `mail+0x4c`): `0x02` `Read`, `0x04` `Saved`, `0x08` **`NotReturnable`** (`bIsReturnable = ~(flags >> 3) & 1`), `0x20` `NoExpiry`, `0x40` `Gift`.
13. `sender_identity` (`ItemCharacterIdentity`: `14`-bit `realm_id` + `64`-bit `character_id`, `+0x48` -> `mail+0x50..+0x5f`; `{0, 0}` for NPC/system mail).
14. `attachment_count` (`32` bits `u32`, `+0x58` -> `mail+0x60`, `0..10`).
15. `attachments` (`MailAttachmentRecord[attachment_count]`, `676` bits each, `FUN_1400a9450`):
    `18`b `item_id`, `32`b `stack_count`, `32`b `i32 unknown_08`, `64`b `random_stat_data`, `32`b `rune_socket_types`, `64`b `dye_data`, `18`b `schematic_id`, `20`B `f32[5] multipliers_raw`, `32`B `u32[8] runes_raw`; see [_STRUCTS.md](_STRUCTS.md#mailattachmentrecord).

## Behaviour

- **Insert-only upsert & descending sort (`FUN_14062a340` -> `FUN_140629c20`):**
  - If `msg->count == 0`, `FUN_14062a340` returns immediately without firing any event (so the server can either omit `0x05A3` on login when inbox is empty, or send `count = 0`).
  - For each `MailHeaderRecord`:
    - Binary-searches `world + 0x6be8` (`count` at `world + 0x6bf0`, sorted in **descending** `u64 mail_id` order by `FUN_140629a50`).
    - **Critical insert-only rule:** if a `CMailMessage` with the same `mail_id` **already exists** in `world + 0x6be8`, `FUN_140629c20` **ignores the duplicate** (`uVar14 <= uVar13 || existing_id != uVar18`)! Mutations to an already-delivered message must use [0x05A2](0x05A2-MailActionResult.md), [0x05A8](0x05A8-MailTakeAttachmentResult.md), or [0x05A7](0x05A7-MailUnavailable.md) (never re-sending `0x05A3` with the same `mail_id` expecting an overwrite).
    - Allocates a `0x88`-byte `CMailMessage` (`vtable 0x140b77d28`), copies fields via `FUN_14079fd90`, converts `expiration_days` (`f32`) to a local `FILETIME` deadline via `FUN_1401e82f0(&mail->expiration_filetime, record.expiration_days)`, inserts it into `world + 0x6be8`, and if `(flags & 0x02) == 0` (unread), stores `*(world + 0x6bf8) = mail_id` (`CMailSystem + 0x30`).
  - Re-sorts `world + 0x6be8` descending via `FUN_14062b370`, and fires any queued [0x0566](0x0566-MailItemDeprecationAlert.md) `"ItemDeprecationAlert"` matches.
- **Lua events (`FUN_140430650`):**
  - Fires **`"AvailableMail"(arNewMailIdStrings, is_new_mail != 0)`** (`Mail.lua:394`: plays `PlayUINewMailReceivedSFX` when `bNewMail` is true and updates the unread badge or repopulates `MailWindow`).
  - If `is_new_mail != 0` and `*(world + 0x6bf8)` resolves in `world + 0x6bc8`, builds `tMessageInfo` (`FUN_1406b33f0`) and fires **`"AlertMailInfo"(tMessageInfo)`**.
- **Sender name resolution (`FUN_1406b33f0` + `FUN_14062a080`):**
  - When `sender_identity` (`realm_id`, `character_id`) are both nonzero, `FUN_1406b33f0` queries `FUN_1403f82f0` with async callback `FUN_14062a080` (`world + 0x6bc8`): if the character's name is not cached yet, `strSenderName` temporarily falls back to `Creature2` / `"Unknown"` (`LocalizedText` `108`) and automatically fires `"RefreshMail"(strMailId)` as soon as the server answers the name lookup!

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Mail.lua`):** opcode `0x05A3` registration in `FUN_1400a8190` (`0x1400a82dc`), exact bit-level layouts of `0x05A3`, `MailHeaderRecord`, and `MailAttachmentRecord`, IEEE `f32` `expiration_days` -> `FILETIME` conversion (`FUN_1401e82f0` / `FUN_1401e83a0`), all `flags` bits (including inverted `0x08` `NotReturnable`), `EmailType_*` values (`0, 1, 2, 4, 5`), insert-only duplicate skip in `FUN_140629c20`, and `"AvailableMail"` / `"AlertMailInfo"` events.
- **Unproven from client binary alone:**
  1. Meaning of `MailAttachmentRecord.unknown_08` (`32`-bit `i32`, never read by `FUN_1406b33f0`; `0` is safe).
  2. Exact delimiter character at `0x1409f69e4` for auction/store `template_type` body strings (not needed for player or plain `LocalizedText` NPC mail, where `template_type = 0`).

## Evidence

- Registry entry: opcode 1443 (`FUN_1400a8190` at `0x1400a82dc`).
- Dispatch entry: world dispatcher case 1443 (`0x1403ef1bb` -> `FUN_14062a340`).
- Capture verification is pending.
