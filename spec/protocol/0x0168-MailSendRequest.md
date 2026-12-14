---
opcode: 0x0168
name: MailSendRequest
direction: C2S
client_functions:
  write: FUN_140089b50 (helpers: FUN_140336040, FUN_1400a7160, FUN_1400a7110, FUN_1403360d0)
  size: FUN_140089a30
  sender: FUN_14062a4c0 (0 item attachments) and FUN_14062a5f0 (1..10 item attachments), called from ActionConfirmButton SendMail (FUN_1406cc110 / FUN_140517890)
status: derived
date: 2026-11-18
---

# 0x0168 MailSendRequest (C2S)

Sends a composed mail message—text-only, with gift currency (`monGift`), or with `1..10` attached items and optional `monGift` or Cash-on-Delivery (`monCoD`)—to another character. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world when the player clicks the `ActionConfirmButton` `SendBtn` (`GameLib.CodeEnumConfirmButtonType.SendMail` = `SendMail` in `Mail.lua:1252`). Plain text messages can be sent from anywhere; attaching items or sending money requires being within `20.0` m of a Mailbox (`GameFormula.tbl` row `237`). See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `recipient_name` | target character name (`+0x00`, max `32` chars via `GetNameCharacterLimit` `FUN_1406b4e80`) |
| 1 | str | wstring | `recipient_realm` | target realm name (`+0x08`, max `50` chars via `GetRealmCharacterLimit` `FUN_1406b4eb0`; prefilled with `GameLib.GetRealmName()`) |
| 2 | str | wstring | `subject` | message subject (`+0x10`, max `49` chars via `GetSubjectCharacterLimit` `FUN_1406b4f10`) |
| 3 | str | wstring | `body` | message body (`+0x18`, `GetMessageCharacterLimit` = `499`, clamped to `498` chars by `Mail.lua:1243`) |
| 4 | 64 | u64 | `gift_amount` | attached Credits (`Money` type `1`) sent as a gift (`+0x20`, `FUN_1400a7160`; `0` if none) |
| 5 | 64 | u64 | `cod_amount` | requested Cash-on-Delivery Credits (`+0x28`, `FUN_1400a7160`; `0` if none; mutually exclusive with `gift_amount`) |
| 6 | 2 | bits | `delivery_speed` | `MailSystemLib.MailDeliverySpeed_*` (`+0x30`, `uVar1 & 3`): `0` = `Instant`, `1` = `Hour` (UI default), `2` = `Day` |
| 7 | 32 | u32 | `mailbox_unit_id` | world `unit_id` of nearest Mailbox (`*(uint32_t *)(world + 0x6bc8)` -> `+0x34`) when `attachment_item_guids` is non-empty (`FUN_14062a5f0`), **or `0` whenever 0 items are attached (`FUN_14062a4c0`), even if `gift_amount > 0`!** |
| 8 | 640 | u64[10] | `attachment_item_guids` | fixed 80-byte raw block (`+0x38..+0x87`, `FUN_1403360d0`) of `10` little-endian `u64` item instance GUIDs (`0` in unused trailing slots) |

Types: `wstring` = 7-bit (`< 0x80`: `[len<<1 | 0]` 8 bits) or 15-bit (`>= 0x80`: `[len<<1 | 1]` 16 bits) character count followed by `len * 16` UTF-16LE bits (`FUN_140336040`); `u64` / `u32` = 64/32-bit unsigned integers, LSB first. Struct size is `0x88` (`136` bytes); fixed non-string tail is `64 + 64 + 2 + 32 + 640 = 802` bits (`FUN_140089a30`: `0x32a = 810` bits including the 4th string's 8-bit short-length header).

## Behaviour

- **Hardware-confirmed send only (`ActionConfirmButton`):**
  - `MailSystemLib` intentionally exposes **no** Lua `SendMail` function (`0x140b70180` is `MailSystemLib.is` `FUN_1406b5d90`). Mail can only be sent by clicking an `ActionConfirmButton` configured via `wndSendBtn:SetActionData(GameLib.CodeEnumConfirmButtonType.SendMail, strTo, strRealm, strSubject, strMessage, arAttachments, nDeliverySpeed, monCoD, monGift)` (`Mail.lua:1252`, executed by `FUN_1406cc110` / `FUN_140517890`).
- **Two C++ send paths & critical `mailbox_unit_id == 0` quirk on gold-only mail:**
  1. **Zero item attachments (`attachment_count == 0` -> `FUN_14062a4c0`):**
     - Used for **both** plain text mail (allowed anywhere) **and** gold-only gift mail (`gift_amount > 0`, `#arAttachments == 0`, which `Mail.lua:1129` only allows when `AtMailbox() == true`).
     - Runs the `CMailSystem` rate limiter (`64 Mail_Busy`), validates `recipient_name` syntax via `FUN_1403e1170(recipient_name, 0)` (on failure fires `"MailResult"` `0x35` = `53 Mail_CannotFindPlayer`), zeroes `local_c8` (`0x88` bytes), fills `recipient_name`, `recipient_realm`, `subject`, `body`, `gift_amount`, and `delivery_speed`, **leaves `cod_amount = 0`, `mailbox_unit_id = 0`, and `attachment_item_guids[0..9] = 0`**, and sends `0x0168`.
     - **Server rule:** when `attachment_item_guids` are all `0` and `gift_amount > 0`, `mailbox_unit_id` on the wire is **always `0`**! The server must verify that the player is within `20.0` m (`GameFormula` `237`) of **some** non-hostile `CreationTypeEnum == 12` Mailbox unit on the map rather than rejecting `mailbox_unit_id == 0`! (When `gift_amount == 0`, `cod_amount == 0`, and all 10 `attachment_item_guids == 0`, no mailbox is required at all.)
  2. **One to ten item attachments (`attachment_count >= 1` -> `FUN_14062a5f0`):**
     - `FUN_1406cc110` / `FUN_140517890` first requires `FUN_1406b4cf0()` (`AtMailbox() != 0`), then calls `FUN_14062a5f0`.
     - `FUN_14062a5f0` checks:
       1. `CMailSystem` rate limiter (`64 Mail_Busy`);
       2. `attachment_count != 0` (else `66 Mail_NoAttachment`);
       3. `FUN_1403a6930(world) != 0` (`RewardProperty` `14` `Trading` in `world + 0x1c00`; else `0x9E = 158 Mail_CannotSendAttachments`);
       4. `*(float *)(world + 0x6bcc) <= GameFormula[237].datafloat0` (`20.0` m, fallback `5.0` m; else `65 Mail_MailBoxOutOfRange`);
       5. Checks whether `recipient_name` case-insensitively matches one of the sender's own characters on the account (`DAT_140c635f0 + 0x1748`, `FUN_14018e2c0` -> `is_same_account_alt`), and calls `item->CanMail(is_same_account_alt)` (`vtable + 0x68`) on each attached item so account-bound items can only be mailed to same-account alts (else `158 Mail_CannotSendAttachments`);
       6. Resolves up to `10` item GUIDs into `attachment_item_guids[0..9]` and writes `mailbox_unit_id = *(uint32_t *)(world + 0x6bc8)`.
- **Optimistic UI close:** `FUN_1406cc110` / `FUN_140517890` immediately fires window event `"EmailSent"(true)` once `0x0168` is queued (`iVar1 >= 0`), closing `ComposeMessage` and unlocking the inventory slots locally.
- **Postage & delivery delay (`FUN_1403e0370` + `FUN_1403e0630`, `GameFormula.tbl` rows `860..863`):**
  - If **0 item attachments** (regardless of `delivery_speed` or `gift_amount`): **`GameFormula` `860`** -> **`50` copper** postage, **`0.0` days (instant)** delivery.
  - If **`k >= 1` item attachments**:
    - `delivery_speed == 0` (`Instant`, **`GameFormula` `861`**): **`1000 + sum_i floor(float(item_i_credit_sell_price) * 0.0625f)` copper**, **`0.0` days (instant)** delivery.
    - `delivery_speed == 1` (`Hour`, **`GameFormula` `862`**): **`100 + 200 * k` copper**, **`0.0416667` days (`1` hour)** delivery.
    - `delivery_speed == 2` (`Day`, **`GameFormula` `863`**): **`50 + 50 * k` copper**, **`1.0` day (`24` hours)** delivery.
    *(Note: `FUN_1403e0630` reads `Item2` unit sell price `item2 + 0x60` / `+0x78` without multiplying by `stack_count`; account-bound mail to a same-account alt may still pay normal postage unless exempted.)*
- **Server validation & S2C replies:**
  - Validate recipient exists on realm (`53 Mail_CannotFindPlayer`) and is not the sender (`120 Mail_CannotMailSelf`), strings pass length (`<= 32/50/49/498`) and text filter (`92 Mail_InvalidText`), sender is not chat-restricted (`134 Mail_Squelched`), `!(gift_amount > 0 && cod_amount > 0)` (`93 Mail_CanNotHaveCoDAndGift`), `!(cod_amount > 0 && k == 0)` (`66 Mail_NoAttachment`), `delivery_speed <= 2` (`101 Mail_InvalidDeliverySpeed`), mailbox proximity (`<= 20.0` m) holds whenever `k > 0 || gift_amount > 0` (`65 Mail_MailBoxOutOfRange`), `RewardProperty` `14` / entitlements / trade money cap hold (`126`, `158`, `159`), attached GUIDs are unique, owned, unequipped/inventory items that are tradeable (or account-bound to a same-account alt: `91` / `158`), and sender has `>= postage + gift_amount` Credits (`67 Mail_InsufficientFunds`).
  - **On error:** send **S2C [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action = 0 (or 1), mail_id = 0, result = error_code}`** (displays the error dialog via `"MailResult"`).
  - **On success:**
    1. Deduct `postage + gift_amount` from the sender's Credits (sending S2C currency update).
    2. Remove each attached item from the sender's inventory (`location = 1`), sending **S2C [0x0148 ItemRemove](0x0148-ItemRemove.md) `{item_guid, reason = 20 (Mail)}`** for each item.
    3. Persist the new mail (`sender_type = 0`, `expiration_days = 30.0f`, `flags = 0` so `bIsRead = false` and `bIsReturnable = true`, `sender_identity = {realm_id, sender_char_id}`). When the delivery timer elapses (`0` s for text/gold-only or `Instant`, `3600` s for `Hour`, `86400` s for `Day`), if the recipient is online, push **S2C [0x05A3 MailMessages](0x05A3-MailMessages.md) `{is_new_mail = true, count = 1, messages = [record]}`**.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `GameFormula.tbl`, and `Mail.lua`):** opcode `0x0168` registration (`0x140070cd4..0x140070d09`), exact wire field order (`gift_amount` at `+0x20` before `cod_amount` at `+0x28`, 2-bit `delivery_speed`, `u32 mailbox_unit_id`, `u64[10] attachment_item_guids`), `mailbox_unit_id == 0` on 0-item sends (`FUN_14062a4c0`), `GameFormula` `860..863` postage & delivery-delay table, and same-account alt check (`DAT_140c635f0 + 0x1748`).
- **Unproven from client binary alone:**
  1. Whether retail delivered same-account alt mails instantly regardless of selected `delivery_speed`, or respected `GameFormula` `862`/`863` (`1` h / `24` h).
  2. Whether retail sent `0x05A2 {action = 0|1, mail_id = 0, result = 0}` on successful `0x0168` (a client no-op in `FUN_14062a230`) or omitted `0x05A2` on success.

## Evidence

- Registry entry: opcode 360 (`0x140070cd4..0x140070d09`).
- Senders: `0x0168` (`FUN_14062a4c0` at `0x14062a5c2`, `FUN_14062a5f0` at `0x14062a842`).
- Capture verification is pending.
