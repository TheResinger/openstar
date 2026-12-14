---
opcode: 0x0125
name: MailTakeAllRequest
direction: C2S
client_functions:
  write: FUN_140089ed0
  size: FUN_140089eb0
  sender: FUN_14062aa70 (called by Mail:TakeAllAttachments FUN_1406b4770 and MailSystemLib.TakeAllAttachmentsFromMultipleMessages FUN_1406b56f0; sort helper FUN_14062b4f0 / FUN_14062aa20)
status: derived
date: 2026-11-18
---

# 0x0125 MailTakeAllRequest (C2S)

Asks the server to claim all attached items and gift currency from one or more mail messages. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world while within `20.0` m of a Mailbox (`GameFormula.tbl` row `237`): the player confirms `Actions -> Take` on checked inbox messages (`MailSystemLib.TakeAllAttachmentsFromMultipleMessages`) or calls `msgMail:TakeAllAttachments()`. See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `mail_ids` (`+0x00`) |
| 1 | count x 64 | u64[count] | `mail_ids` | raw byte block of `count` little-endian 64-bit mail IDs (`*(+0x08)`, written via `FUN_1403360d0` over `count * 8` bytes) |
| 2 | 32 | u32 | `mailbox_unit_id` | world `unit_id` of the nearest non-hostile Mailbox (`CreationTypeEnum == 12`) within `20.0` m (`*(uint32_t *)(world + 0x6bc8)` -> `+0x10`; `0` if none in range) |

Types: `u32` = 32-bit unsigned integer, LSB first in the stream; `u64[count]` = `count * 8` raw bytes written via `FUN_1403360d0`. Total payload size is **`64 + 64 * count` bits** (`0x20 + count * 0x40 + 0x20`, `FUN_140089eb0`).

## Behaviour

- **Client pre-checks & sorting (`FUN_14062aa70`):**
  1. Runs the `CMailSystem` token-bucket rate limiter (`64 Mail_Busy` on overflow).
  2. Checks local player level `*(uint32_t *)(player + 0x38) >= GameFormula[2361].dataint0` (`FUN_140200220(0x939)`, row `2361` = `1` in 1.7.8, fallback `3`); on failure fires `"MailResult"` with `0xA1` (`161`, `Mail_LevelRequirement`).
  3. Deduplicates `mail_ids` and filters them through `FUN_140629af0(world + 0x6bc8, mail_id)`. If `count > 1`, sorts them via `FUN_14062b4f0` + `FUN_14062aa20` (`*(int32_t *)(mail2 + 0x70) - *(int32_t *)(mail1 + 0x70)`).
  4. Writes `mailbox_unit_id = *(uint32_t *)(world + 0x6bc8)` without requiring an explicit `0x07EA` interaction.
- **Critical server implementation rules:**
  1. **Unpaid CoD guard:** in `Mail.lua:545`, `RefreshActionsButton` enables bulk `TakeBtn` whenever any mail has `monGift > 0 or #arAttachments > 0` **without excluding CoD messages (`monCod > 0`)**. If the player selects an unpaid CoD message and clicks `Actions -> Take`, `0x0125` includes its `mail_id`. The server **must** skip (or reject) any `mail_id` whose `cod_amount > 0`!
  2. **Takes both gift money and item attachments:** `Mail.lua:545` enables `TakeBtn` even on mails that have `monGift > 0` and `#arAttachments == 0`. For each non-CoD `mail_id` in `mail_ids`:
     - If `gift_amount > 0`: credit the currency to the player, send the S2C currency update, and send **S2C [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action = 2 (or 3), mail_id, result = 0}`** (zeroes `monGift`, sets `flags |= 0x0A`, fires `"RefreshMail"`).
     - For each item attachment that fits into the player's inventory (`location = 1`): grant the item via [0x0111 ItemAdd](0x0111-ItemAdd.md) / [0x017F ItemStackCount](0x017F-ItemStackCount.md) (`reason = 20` `Mail`) and send **S2C [0x05A8 MailTakeAttachmentResult](0x05A8-MailTakeAttachmentResult.md) `{mail_id, result = 0, attachment_index}`**.
  3. **Attachment index compaction order (`FUN_14079fe80`):** each `0x05A8` erases `attachments[attachment_index]` and **shifts subsequent elements down by 1** (`FUN_14079ffd0`). When removing multiple attachments from one mail, the server **must** either send `0x05A8` in **descending** slot order (`n - 1, n - 2, ..., 0`) **or** send `attachment_index = 0` repeatedly as the front element shifts into slot `0`—never `0, 1, 2, ...`!
  4. If inventory becomes full mid-batch, stop transferring further items and send `0x05A8 {mail_id, result = 27 (Item_InventoryFull), attachment_index}` (or `0x05A2` with `result = 27`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `GameFormula.tbl`, and `Mail.lua`):** opcode `0x0125` registration (`0x140070d42..0x140070d77`), `64 + 64 * count` wire layout (`FUN_140089eb0` / `FUN_140089ed0`), level check against `GameFormula` `2361`, `world + 0x6bc8` mailbox proximity (`20.0` m), unpaid-CoD UI leak in `Mail.lua:545`, and `FUN_14079fe80` vector-erase compaction on `0x05A8`.
- **Unproven from client binary alone:** whether retail silently skipped unpaid CoD mails during bulk `0x0125` or emitted a `MailResult` error after processing valid mails.

## Evidence

- Registry entry: opcode 293 (`0x140070d42..0x140070d77`).
- Sender entry: `0x0125` (`FUN_14062aa70` at `0x14062ac7a`).
- Capture verification is pending.
