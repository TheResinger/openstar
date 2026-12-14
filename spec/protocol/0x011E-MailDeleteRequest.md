---
opcode: 0x011E
name: MailDeleteRequest
direction: C2S
client_functions:
  write: FUN_14008a070
  size: FUN_14008a050
  sender: FUN_14062ad80 (called by Mail:DeleteMessage FUN_1406b4de0 and MailSystemLib.DeleteMultipleMessages FUN_1406b53a0)
status: derived
date: 2026-11-18
---

# 0x011E MailDeleteRequest (C2S)

Asks the server to permanently delete one or more mail messages from the player's inbox. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (no mailbox proximity required): the player clicks `Delete` on an open message (`Mail:DeleteMessage`) or confirms `Actions -> Delete` on checked inbox messages (`MailSystemLib.DeleteMultipleMessages`). See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `mail_ids` (`+0x00`) |
| 1 | count x 64 | u64[count] | `mail_ids` | raw byte block of `count` little-endian 64-bit mail IDs (`*(+0x08)`, written via `FUN_1403360d0` over `count * 8` bytes) |

Types: `u32` = 32-bit unsigned integer, LSB first in the stream; `u64[count]` = `count * 8` raw bytes written into the bitstream at the current bit cursor via `FUN_1403360d0` (matching `count` 64-bit little-endian `u64` values). Total payload size is **`32 + 64 * count` bits** (`FUN_14008a050`). Shares its codec with [0x0122 MailMarkReadRequest](0x0122-MailMarkReadRequest.md).

## Behaviour

- **Client pre-checks (`FUN_14062ad80`):**
  1. Runs the `CMailSystem` token-bucket rate limiter (`world + 0x6bd0..0x6be0`: burst `51` within `1000` ms step / `51000` ms reset). If exhausted, emits Apollo `"MailResult"` with `0x40` (`64`, `Mail_Busy`) and returns `0x80004005` without sending.
  2. Deduplicates the input `mail_ids` and filters them through `FUN_140629af0(world + 0x6bc8, mail_id)` so only mail IDs currently present in the client's inbox cache are included. If the resulting `count == 0`, returns `0x80004005` without sending.
  3. **Does not require `AtMailbox()`** (`world + 0x6bc8` is not checked or sent), and **C++ does not check whether the message still has money, CoD, or item attachments**—only Lua (`Mail.lua:546, 1637, 1648`) disables the delete button when `monGift > 0`, `monCod > 0`, or `#arAttachments > 0`.
- **Server validation & S2C replies:**
  - For each `mail_id`: verify the mail belongs to this character and has **no** remaining item attachments, **no** unclaimed `gift_amount`, and **no** unpaid `cod_amount`.
  - If a message cannot be deleted (e.g. still holds attachments/money/CoD, or does not exist), reply with [0x05A2 MailActionResult](0x05A2-MailActionResult.md) `{action, mail_id, result = 70 (Mail_CannotDelete) | 71 (Mail_DoesNotExist)}`.
  - For each deleted message, remove it from storage and send **S2C [0x05A7 MailUnavailable](0x05A7-MailUnavailable.md) `{mail_id}`**, which deletes the cached `CMailMessage` on the client and fires `"UnavailableMail"`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Mail.lua`):** opcode `0x011E` registration (`0x140070e1e..0x140070e53`), `32 + 64 * count` wire layout (`FUN_14008a050` / `FUN_14008a070`), Lua callers (`FUN_1406b4de0`, `FUN_1406b53a0`), rate-limiter and inbox-membership filtering in `FUN_14062ad80`, and S2C removal via `0x05A7` / error via `0x05A2`.
- **Unproven from client binary alone:** any server-side cap on `count` per packet (`FUN_1406b53a0` preallocates `0x32 = 50` entries and grows dynamically if the player selects more than 50 messages).

## Evidence

- Registry entry: opcode 286 (`0x140070e1e..0x140070e53`).
- Sender entry: `0x011e` (`FUN_14062ad80` at `0x14062af0f`).
- Capture verification is pending.
