---
opcode: 0x0127
name: MailTakeMoneyRequest
direction: C2S
client_functions:
  write: FUN_140082d90
  size: FUN_14007d0b0
  sender: FUN_14062af50 (called by Mail:TakeMoney FUN_1406b4b60)
status: derived
date: 2026-11-18
---

# 0x0127 MailTakeMoneyRequest (C2S)

Asks the server to claim the attached gift currency (`monGift`) from a mail message. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world while within `20.0` m of a Mailbox (`GameFormula.tbl` row `237`): the player clicks `Take Cash` (`ReceiveTakeCashBtn` -> `OnTakeCashBtn` -> `msgMail:TakeMoney()`) in an open `MailMessage` window. See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `mail_id` | unique 64-bit ID of the mail message (`+0x00`) |
| 1 | 32 | u32 | `mailbox_unit_id` | world `unit_id` of the nearest non-hostile Mailbox (`CreationTypeEnum == 12`) within `20.0` m (`*(uint32_t *)(world + 0x6bc8)` -> `+0x08`; `0` if none in range) |

Types: `u64` / `u32` = 64/32-bit unsigned integers, LSB first in the stream. Total payload size is **96 bits** (`0x60`, `FUN_14007d0b0`). Shares its codec with [0x0123 MailPayCoDRequest](0x0123-MailPayCoDRequest.md).

## Behaviour

- **Client sender (`FUN_14062af50`):**
  - Runs the `CMailSystem` token-bucket rate limiter (`64 Mail_Busy` on overflow) and sends `{mail_id, mailbox_unit_id = *(uint32_t *)(world + 0x6bc8)}`.
  - Notice that in `Mail.lua:1670`, `ReceiveTakeCashBtn` is enabled even when `not MailSystemLib.AtMailbox()`! If the player clicks `Take Cash` while away from a mailbox, the client sends `mailbox_unit_id = 0`, and the server must refuse with `0x05A2 {action = 2 (or 3), mail_id, result = 65 (Mail_MailBoxOutOfRange)}`.
- **Server validation & S2C sequence:**
  1. Verify player is alive, not in combat (`63`), `mailbox_unit_id` is a valid non-hostile `CreationTypeEnum == 12` Mailbox within `20.0` m (`65 Mail_MailBoxOutOfRange`), and `mail_id` belongs to the player (`71 Mail_DoesNotExist`) with `gift_amount > 0` and `cod_amount == 0` (`66 Mail_NoAttachment` if `gift_amount == 0`).
  2. On failure: send **S2C [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action = 2 (or 3), mail_id, result = error_code}`**.
  3. On success:
     - Credit `gift_amount` of currency `gift_currency_type` (`1` = Credits) to the player and send the S2C currency update (`PlayerCurrencyChanged`).
     - Zero `gift_amount = 0` and set `flags |= 0x0A` (`Read | NotReturnable`) on the mail record.
     - Send **S2C [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action = 2 (or 3), mail_id, result = 0}`**, which zeroes `mail->gift_amount` and `mail->cod_amount`, sets `mail->flags |= 0x0A`, and fires `"RefreshMail"(strMailId)`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `GameFormula.tbl`, and `Mail.lua`):** opcode `0x0127` registration (`0x140070d79..0x140070dae`), 96-bit `{u64 mail_id, u32 mailbox_unit_id}` layout (`FUN_14007d0b0` / `FUN_140082d90`), `world + 0x6bc8` proximity source (`20.0` m, `GameFormula` `237`), and S2C confirmation via `0x05A2` with `action` `2` or `3`.
- **Unproven from client binary alone:** which of `action = 2` vs `action = 3` in `0x05A2` was `TakeMoney` (`0x0127`) vs `PayCoD` (`0x0123`) on retail (`FUN_14062a230` treats `2` and `3` identically).

## Evidence

- Registry entry: opcode 295 (`0x140070d79..0x140070dae`).
- Sender entry: `0x0127` (`FUN_14062af50` at `0x14062afef`).
- Capture verification is pending.
