---
opcode: 0x0123
name: MailPayCoDRequest
direction: C2S
client_functions:
  write: FUN_140082d90
  size: FUN_14007d0b0
  sender: FUN_14062b000 (called by Mail:PayCoD FUN_1406b4ba0)
status: derived
date: 2026-11-18
---

# 0x0123 MailPayCoDRequest (C2S)

Asks the server to pay the Cash-on-Delivery (`monCod`) fee on a mail message so its item attachments become unlocked for retrieval. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world while within `20.0` m of a Mailbox (`GameFormula.tbl` row `237`): the player opens a CoD mail (`monCod > 0` and `#arAttachments > 0`) and clicks `Accept` (`OnAcceptCODBtn` -> `msgMail:PayCoD()`). Rejecting CoD (`OnRejectCODBtn`) does **not** use `0x0123`; it calls `msgMail:ReturnToSender()` ([0x0124 MailReturnRequest](0x0124-MailReturnRequest.md)). See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `mail_id` | unique 64-bit ID of the CoD mail message (`+0x00`) |
| 1 | 32 | u32 | `mailbox_unit_id` | world `unit_id` of the nearest non-hostile Mailbox (`CreationTypeEnum == 12`) within `20.0` m (`*(uint32_t *)(world + 0x6bc8)` -> `+0x08`; `0` if none in range) |

Types: `u64` / `u32` = 64/32-bit unsigned integers, LSB first in the stream. Total payload size is **96 bits** (`0x60`, `FUN_14007d0b0`). Shares its codec with [0x0127 MailTakeMoneyRequest](0x0127-MailTakeMoneyRequest.md).

## Behaviour

- **Client sender (`FUN_14062b000`):**
  - Runs the `CMailSystem` token-bucket rate limiter (`64 Mail_Busy` on overflow) and immediately sends `{mail_id, mailbox_unit_id = *(uint32_t *)(world + 0x6bc8)}`.
  - Notice `*(uint32_t *)(world + 0x6bc8)` is populated every tick by `FUN_14045a640 -> FUN_14062a160` from proximity (`<= 20.0` m, `GameFormula` `237`), **independent** of whether the player opened an explicit `0x07EA` `{unit_id, 0x44}` interaction.
- **Server validation & S2C sequence:**
  1. Verify the player is alive, not in combat (`63 Player_CannotWhileInCombat`), `mailbox_unit_id` refers to a valid non-hostile Mailbox (`Creature2.CreationTypeEnum == 12`) within `20.0` m (`65 Mail_MailBoxOutOfRange`), `mail_id` belongs to the player (`71 Mail_DoesNotExist`) with `cod_amount > 0` and `attachment_count > 0`, and the player has at least `cod_amount` Credits (`67 Mail_InsufficientFunds`).
  2. On failure: send **S2C [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action = 2 (or 3), mail_id, result = error_code}`**.
  3. On success:
     - Deduct `cod_amount` from the buyer's Credits and send the S2C player currency update (`PlayerCurrencyChanged`).
     - Clear `cod_amount = 0` and set `flags |= 0x0A` (`Read | NotReturnable`) on the buyer's mail record.
     - Create and deliver a payment mail (`gift_currency_type = 1`, `gift_amount = cod_amount`, `flags |= 0x08` `NotReturnable`) to the original sender (pushing [0x05A3 MailMessages](0x05A3-MailMessages.md) with `is_new_mail = true` if online).
     - Send **S2C [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action = 2 (or 3), mail_id, result = 0}`** to the buyer. In `FUN_14062a230`, `action` `2` or `3` with `result == 0` zeroes `mail->cod_amount` and `mail->gift_amount`, sets `mail->flags |= 0x0A` (`bIsRead = true`, `bIsReturnable = false`), and fires `"RefreshMail"(strMailId)`, which hides `CODFrame` (`Mail.lua:1671`, `"Accepts and pays the COD cost, removes the blocker"`) so the buyer can click individual attachments (`0x0126`) or `Take` (`0x0125`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `GameFormula.tbl`, and `Mail.lua`):** opcode `0x0123` registration (`0x140070db0..0x140070de5`), 96-bit `{u64 mail_id, u32 mailbox_unit_id}` layout (`FUN_14007d0b0` / `FUN_140082d90`), `world + 0x6bc8` proximity source (`20.0` m, `GameFormula` `237`), and S2C `0x05A2` `{action in {2, 3}, mail_id, result = 0}` clearing `cod_amount`, setting `flags |= 0x0A`, and lifting `CODFrame`.
- **Unproven from client binary alone:**
  1. Which of `action = 2` vs `action = 3` in `0x05A2` corresponded to `TakeMoney` (`0x0127`) vs `PayCoD` (`0x0123`) on retail (`FUN_14062a230` tests `*msg - 2U < 2` and executes identical code for both `2` and `3`).
  2. Exact `subject_text_id` / `body_text_id` (or formatted subject) used by the retail server when mailing the CoD payment back to the seller, and whether CoD remittance had a 1-hour delay or arrived instantly.

## Evidence

- Registry entry: opcode 291 (`0x140070db0..0x140070de5`).
- Sender entry: `0x0123` (`FUN_14062b000` at `0x14062b09f`).
- Capture verification is pending.
