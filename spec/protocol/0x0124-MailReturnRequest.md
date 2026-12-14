---
opcode: 0x0124
name: MailReturnRequest
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_14062acc0 (called by Mail:ReturnToSender FUN_1406b4810)
status: derived
date: 2026-11-18
---

# 0x0124 MailReturnRequest (C2S)

Asks the server to return a received mail message (along with any unclaimed gift money or item attachments, or an unpaid CoD package) to its original sender. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (no mailbox proximity required): the player clicks `Return` (`OnReturnBtn`) on a returnable player mail or clicks `Reject` (`OnRejectCODBtn`) on an unpaid CoD mail; both UI buttons invoke `msgMail:ReturnToSender()`. See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `mail_id` | unique 64-bit ID of the mail message to return (`+0x00`) |

Types: `u64` = 64-bit unsigned integer, LSB first in the stream. Total payload size is **64 bits** (`0x40`, `FUN_14007d830`).

## Behaviour

- **Client pre-checks (`FUN_14062acc0`):**
  1. Runs the `CMailSystem` token-bucket rate limiter (`64 Mail_Busy` on overflow).
  2. Looks up `mail_id` in `world + 0x6bc8` via `FUN_140629af0`; if missing, fires `"MailResult"` with `0x47` (`71`, `Mail_DoesNotExist`) and aborts.
  3. Tests bit `3` (`0x08`, `NotReturnable`) of `mail->flags` (`mail + 0x4c`):
     - If `(*(byte *)(mail + 0x4c) & 8) != 0`, fires `"MailResult"` with `0x77` (`119`, `Mail_CannotReturn`) and aborts without sending.
     - If `(*(byte *)(mail + 0x4c) & 8) == 0`, sends `0x0124 {mail_id}`.
  4. **Does not require `AtMailbox()`**: a player can return mail or reject a CoD from anywhere in the world (`Mail.lua:1612, 1829`).
- **Server validation & S2C replies:**
  - Verify `mail_id` belongs to the player (`71 Mail_DoesNotExist`), has `(flags & 0x08) == 0`, and has a valid original character sender (`EmailType_Character == 0`, else `119 Mail_CannotReturn`).
  - On refusal: send **S2C [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action, mail_id, result = error_code}`**.
  - On success:
    1. Send **S2C [0x05A7 MailUnavailable](0x05A7-MailUnavailable.md) `{mail_id}`** to the returning player so the message is removed from their inbox cache (`FUN_140629b70` + `"UnavailableMail"`).
    2. Reassign/deliver the message (with any remaining attachments and `gift_amount`, **`cod_amount = 0`**, **`flags` bit `0x08` (`NotReturnable`) set**, `flags` bit `0x02` (`Read`) cleared, and a fresh `expiration_days` window) to the original sender, pushing [0x05A3 MailMessages](0x05A3-MailMessages.md) (`is_new_mail = true`) if that character is online.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Mail.lua`):** opcode `0x0124` registration (`0x140070e55..0x140070e8a`), 64-bit `{u64 mail_id}` layout (`FUN_14007d830` / `FUN_14007d840`), `(flags & 0x08) == 0` client check (`119 Mail_CannotReturn` on failure), shared use by `Return` and `Reject CoD` (`Mail.lua:1791, 1829`), no mailbox range requirement, and S2C removal via `0x05A7`.
- **Unproven from client binary alone:** whether retail preserved the existing `mail_id` when transferring ownership back to the original sender or minted a new `mail_id`, and whether returned mail arrived instantly or had a delivery delay.

## Evidence

- Registry entry: opcode 292 (`0x140070e55..0x140070e8a`).
- Sender entry: `0x0124` (`FUN_14062acc0` at `0x14062ad71`).
- Capture verification is pending.
