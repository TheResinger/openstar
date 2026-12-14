---
opcode: 0x0122
name: MailMarkReadRequest
direction: C2S
client_functions:
  write: FUN_14008a070
  size: FUN_14008a050
  sender: FUN_14062b0b0 (called by Mail:MarkAsRead FUN_1406b4be0 and MailSystemLib.MarkMultipleMessagesAsRead FUN_1406b5a40)
status: derived
date: 2026-11-18
---

# 0x0122 MailMarkReadRequest (C2S)

Notifies the server that one or more unread mail messages have been marked as read. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (no mailbox proximity required): sent automatically when `Mail.lua` opens unread message windows (`UpdateMailItemsTimer` -> `MailSystemLib.MarkMultipleMessagesAsRead`) or when the player clicks `Actions -> Mark as Read` (`OnMarkReadMailBtn`), or via `Mail:MarkAsRead()`. See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `mail_ids` (`+0x00`) |
| 1 | count x 64 | u64[count] | `mail_ids` | raw byte block of `count` little-endian 64-bit mail IDs (`*(+0x08)`, written via `FUN_1403360d0` over `count * 8` bytes) |

Types: `u32` = 32-bit unsigned integer, LSB first in the stream; `u64[count]` = `count * 8` raw bytes written via `FUN_1403360d0`. Total payload size is **`32 + 64 * count` bits** (`FUN_14008a050`). Shares its codec with [0x011E MailDeleteRequest](0x011E-MailDeleteRequest.md).

## Behaviour

- **Optimistic client state update (`FUN_14062b0b0`):**
  1. Runs the `CMailSystem` rate limiter (`world + 0x6bd0..0x6be0`; emits `"MailResult"` `64 Mail_Busy` on overflow).
  2. Deduplicates `mail_ids` and keeps **only** entries found in `world + 0x6bc8` whose `flags` (`mail + 0x4c`) still have bit `1` (`0x02`, `bIsRead`) **clear** (`(*(byte *)(mail + 0x4c) & 2) == 0`). Already-read messages are filtered out; if none remain, nothing is sent.
  3. **Before sending `0x0122`, the client immediately sets `mail->flags |= 0x02` locally** on every included `CMailMessage` and fires Apollo `"MailRead"(strMailId)` for each one.
- **Expected S2C response:**
  - **None required on success:** because `FUN_14062b0b0` already set `flags |= 0x02` and fired `"MailRead"` locally, the server simply persists the `0x02` (`Read`) flag on each owned message so subsequent world entries (`0x05A3`) report `flags & 0x02 != 0`. (On error, [0x05A2 MailActionResult](0x05A2-MailActionResult.md) with nonzero `result` fires `"MailResult"`.)

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Mail.lua`):** opcode `0x0122` registration (`0x140070de7..0x140070e1c`), `32 + 64 * count` wire layout (`FUN_14008a050` / `FUN_14008a070`), unread-only filtering, optimistic local `flags |= 0x02` + `"MailRead"` emission in `FUN_14062b0b0`, and no required S2C packet on success.
- **Unproven from client binary alone:** whether retail shortened expiration time (e.g. from 30 days to a shorter read-mail retention window) upon marking a message read, or kept the original 30-day deadline. Note that `0x0122` does **not** alter `mail + 0x70` (`fExpirationTime`) locally, which strongly indicates marking a mail read did **not** shorten its expiry timer unless the server re-pushed `0x05A3` (and `FUN_140629c20` ignores `0x05A3` entries whose `mail_id` is already cached!).

## Evidence

- Registry entry: opcode 290 (`0x140070de7..0x140070e1c`).
- Sender entry: `0x0122` (`FUN_14062b0b0` at `0x14062b304`).
- Capture verification is pending.
