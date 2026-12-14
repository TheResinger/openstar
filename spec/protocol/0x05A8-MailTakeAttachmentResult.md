---
opcode: 0x05A8
name: MailTakeAttachmentResult
direction: S2C
client_functions:
  read: FUN_14008e890
  dispatch: 0x1403ef1a5 (in FUN_1403ec6a0)
  handler: FUN_14062a2b0 (calls CMailMessage::RemoveAttachments thunk_FUN_14079fe80 / FUN_14079fe80 and FUN_140430a40)
status: derived
date: 2026-11-18
---

# 0x05A8 MailTakeAttachmentResult (S2C)

Confirms removal of a single item attachment from a mail message—compacting the client's cached `CMailMessage` attachment array, marking the message read and non-returnable, and firing `"RefreshMail"`—or reports a `GameLib.CodeEnumGenericError` failure via `"MailResult"`.

**Where in the flow:** sent in response to [0x0126 MailTakeAttachmentRequest](0x0126-MailTakeAttachmentRequest.md) and once per taken item attachment during [0x0125 MailTakeAllRequest](0x0125-MailTakeAllRequest.md) (alongside [0x0111 ItemAdd](0x0111-ItemAdd.md) / [0x017F ItemStackCount](0x017F-ItemStackCount.md) with `reason = 20` `Mail`). See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `mail_id` | unique 64-bit ID of the mail message (`+0x00`) |
| 1 | 8 | u8 | `result` | `GameLib.CodeEnumGenericError` (`+0x08`): `0` = `Ok` (attachment removed); nonzero fires Apollo `"MailResult"(result)` |
| 2 | 32 | u32 | `attachment_index` | **0-based** index into the mail's **current** `attachments` array (`+0x0c`) |

Types: `u64` / `u8` / `u32` = 64/8/32-bit unsigned integers, LSB first in the stream. Total payload size is **104 bits** (`64 + 8 + 32`, struct size `0x10` bytes).

## Behaviour

- **Error branch (`result != 0`, `FUN_14062a2b0` at `0x14062a2be..0x14062a2da`):**
  - Fires Apollo **`"MailResult"(result)`** (e.g. `27 Item_InventoryFull`, `65 Mail_MailBoxOutOfRange`, `66 Mail_NoAttachment`, `69 Mail_UniqueExists`, `71 Mail_DoesNotExist`) without modifying the cached `CMailMessage`.
- **Success branch (`result == 0`, `FUN_14062a2b0` -> `FUN_14079fe80`):**
  1. Looks up `mail_id` in `CMailSystem` (`world + 0x6bc8`) via `FUN_140629af0`.
  2. Invokes `mail->vtable[1](mail, &msg->attachment_index, 1)` (`thunk_FUN_14079fe80` -> `FUN_14079fe80`):
     - If `attachment_index < mail->attachment_count` (`mail + 0x80`), marks `attachments[attachment_index].item_id = 0xFFFFFFFF` and calls **`FUN_14079ffd0(mail + 0x78, attachment_index)`** (`RemoveAt`), **shifting all higher-indexed attachments down by 1 and decrementing `mail->attachment_count` (`mail + 0x80` and `mail + 0x60`)**!
     - Sets **`mail->flags |= 0x0A`** (`0x02` `bIsRead = true` | `0x08` `bIsReturnable = false`).
  3. Calls `FUN_140430a40(*(world + 0x7340), mail->mail_id)` to fire Apollo **`"RefreshMail"(strMailId)`**, updating both the inbox row's attachment icons and any open `MailMessage` window (including enabling `ReceiveDeleteBtn` once `attachment_count == 0` and `monGift == 0`).
- **Critical multi-attachment ordering rule for [0x0125 MailTakeAllRequest](0x0125-MailTakeAllRequest.md):**
  - Because `FUN_14079fe80` erases and compacts `mail->attachments` on each `0x05A8` packet, removing `n` attachments from one mail via multiple `0x05A8` packets **must** emit `attachment_index` in **descending** order (`n - 1, n - 2, ..., 0`) **or** emit `attachment_index = 0` `n` times as elements shift down—sending `0, 1, 2, ...` skips every other attachment and leaves ghost icons on the client!
- **Inventory delivery is separate:** `0x05A8` only removes the attachment preview from `CMailMessage`; the actual inventory item must be added via [0x0111 ItemAdd](0x0111-ItemAdd.md) or [0x017F ItemStackCount](0x017F-ItemStackCount.md) (`reason = 20` `Mail`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Mail.lua`):** opcode `0x05A8` registration (`0x140072840..0x14007286f`), 104-bit `{u64 mail_id, u8 result, u32 attachment_index}` wire layout (`FUN_14008e890`), handler `FUN_14062a2b0`, `CMailMessage` vtable `+0x08` (`0x140b77d30` -> `FUN_14079fe80`) vector compaction + `flags |= 0x0A`, and `"RefreshMail"` emission.

## Evidence

- Registry entry: opcode 1448 (`0x140072840..0x14007286f`).
- Dispatch entry: world dispatcher case 1448 (`0x1403ef1a5` -> `FUN_14062a2b0`).
- Capture verification is pending.
