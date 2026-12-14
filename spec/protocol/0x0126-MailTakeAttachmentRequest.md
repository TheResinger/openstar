---
opcode: 0x0126
name: MailTakeAttachmentRequest
direction: C2S
client_functions:
  write: FUN_140089cb0
  size: FUN_14007d490
  sender: FUN_14062a8c0 (called by Mail:TakeAttachment FUN_1406b4ad0)
status: derived
date: 2026-11-18
---

# 0x0126 MailTakeAttachmentRequest (C2S)

Asks the server to claim a single item attachment from a mail message into the player's inventory. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world while within `20.0` m of a Mailbox (`GameFormula.tbl` row `237`): the player clicks one of `ItemSlotBack.1..ItemSlotBack.10` in an open `MailMessage` window (`MailReceived:OnClickAttachment` -> `msgMail:TakeAttachment(nServerIndex)`). See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `mail_id` | unique 64-bit ID of the mail message (`+0x00`) |
| 1 | 32 | u32 | `attachment_index` | **0-based** index (`0..9`) into the mail's current `attachments` array (`+0x08`; `FUN_1406b4ad0` subtracts `1` from Lua's 1-based `nServerIndex`, defaulting to `0` if omitted) |
| 2 | 32 | u32 | `mailbox_unit_id` | world `unit_id` of the nearest non-hostile Mailbox (`CreationTypeEnum == 12`) within `20.0` m (`*(uint32_t *)(world + 0x6bc8)` -> `+0x0c`; `0` if none in range) |

Types: `u64` / `u32` = 64/32-bit unsigned integers, LSB first in the stream. Total payload size is **128 bits** (`0x80`, `FUN_14007d490`).

## Behaviour

- **1-based Lua to 0-based wire index:**
  - `Mail:GetMessageInfo` (`FUN_1406b33f0` at `0x1406b4290`) sets `tAttachment.nServerIndex = slot_idx + 1` (`1..10`) for each valid entry in `mail->attachments`.
  - `Mail:TakeAttachment(nServerIndex)` (`FUN_1406b4ad0`) passes `nServerIndex - 1` (`0..9`) to `FUN_14062a8c0`.
  - Because `0x05A8` (`FUN_14079fe80`) compacts `mail->attachments` in place whenever an attachment is removed and fires `"RefreshMail"` (rebuilding `nServerIndex = 1..remaining_count`), the server must likewise compact its attachment list on removal—or map `0..remaining_count - 1` in order—so subsequent single-click `attachment_index` values agree with the client's compacted array!
- **Client pre-checks (`FUN_14062a8c0`):**
  1. Runs the `CMailSystem` token-bucket rate limiter (`64 Mail_Busy` on overflow).
  2. Checks player level `*(uint32_t *)(player + 0x38) >= GameFormula[2361].dataint0` (`1` in 1.7.8, fallback `3`; fires `"MailResult"` `161 Mail_LevelRequirement` on failure).
  3. Sends `{mail_id, attachment_index, mailbox_unit_id = *(uint32_t *)(world + 0x6bc8)}`. Notice `FUN_14062a8c0` does **not** locally check `AtMailbox()` before sending—if the player clicks an attachment while away from a mailbox, `mailbox_unit_id` is `0` and the server rejects it with `65 Mail_MailBoxOutOfRange`.
- **Server validation & S2C sequence:**
  1. Verify player is alive, not in combat (`63`), `mailbox_unit_id` is a valid non-hostile `CreationTypeEnum == 12` Mailbox within `20.0` m (`65 Mail_MailBoxOutOfRange`), `mail_id` belongs to the player (`71 Mail_DoesNotExist`), **`cod_amount == 0`** (must pay CoD via `0x0123` first!), `attachment_index < attachment_count` (`66 Mail_NoAttachment`), unique-item constraints pass (`69 Mail_UniqueExists`), and inventory (`location = 1`) has space (`27 Item_InventoryFull`).
  2. On failure: send **S2C [0x05A8 MailTakeAttachmentResult](0x05A8-MailTakeAttachmentResult.md) `{mail_id, result = error_code, attachment_index}`** (or [0x05A2](0x05A2-MailActionResult.md)).
  3. On success:
     - Place the item into the player's inventory (`location = 1`), sending [0x0111 ItemAdd](0x0111-ItemAdd.md) or [0x017F ItemStackCount](0x017F-ItemStackCount.md) with `reason = 20` (`Item.CodeEnumItemUpdateReason.Mail`).
     - Erase `attachments[attachment_index]` (compacting the server's list to match `FUN_14079fe80`), set `flags |= 0x0A` (`Read | NotReturnable`), and send **S2C [0x05A8 MailTakeAttachmentResult](0x05A8-MailTakeAttachmentResult.md) `{mail_id, result = 0, attachment_index}`**.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `GameFormula.tbl`, and `Mail.lua`):** opcode `0x0126` registration (`0x140070d0b..0x140070d40`), 128-bit `{u64 mail_id, u32 attachment_index, u32 mailbox_unit_id}` layout (`FUN_14007d490` / `FUN_140089cb0`), 1-based -> 0-based conversion (`FUN_1406b4ad0`), level check (`GameFormula` `2361`), and `0x05A8` compaction (`FUN_14079fe80`).
- **Unproven from client binary alone:** whether retail merged taken mail attachments into partial inventory stacks (`0x017F`) or always placed them into the first free inventory slot (`0x0111`). Both work cleanly on the client.

## Evidence

- Registry entry: opcode 294 (`0x140070d0b..0x140070d40`).
- Sender entry: `0x0126` (`FUN_14062a8c0` at `0x14062aa00`).
- Capture verification is pending.
