---
opcode: 0x05A7
name: MailUnavailable
direction: S2C
client_functions:
  read: FUN_1400806f0
  dispatch: 0x1403ef1d1 (in FUN_1403ec6a0)
  handler: FUN_140629b70 and FUN_1404308e0
status: derived
date: 2026-11-18
---

# 0x05A7 MailUnavailable (S2C)

Removes a single mail message from the client's `CMailSystem` inbox cache and notifies Lua via `"UnavailableMail"`.

**Where in the flow:** sent by the server whenever a message leaves the player's inbox—after [0x011E MailDeleteRequest](0x011E-MailDeleteRequest.md) (one `0x05A7` per deleted message), after [0x0124 MailReturnRequest](0x0124-MailReturnRequest.md), or when a message expires on the server while the player is online. See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `mail_id` | unique 64-bit ID of the removed mail message (`+0x00`) |

Types: `u64` = 64-bit unsigned integer, LSB first in the stream (`FUN_14006c120`). Total payload size is **64 bits** (`8` bytes).

## Behaviour

- **World dispatch (`0x1403ef1d1..0x1403ef1f8` in `FUN_1403ec6a0`):**
  1. Calls `FUN_140629b70(world + 0x6bc8, msg->mail_id)`:
     - Binary-searches `world + 0x6be8` (`count` at `+0x6bf0`) for `mail_id`.
     - If found: clears `*(world + 0x6bf8)` (`CMailSystem + 0x30`) if it matched `mail_id`, destroys the `CMailMessage` (`FUN_140780660`), and removes the slot from `world + 0x6be8` (`FUN_140007270`).
  2. Calls `FUN_1404308e0(*(world + 0x7340), msg->mail_id)`:
     - Formats `mail_id` with `"%I64u"` into a single-element Lua array `{ [1] = strMailId }` and emits Apollo **`"UnavailableMail"(arMailIds)`**.
- **Stock UI (`Mail.lua:410-434`):**
  - Destroys the corresponding `MailItem` row in `MailWindow` (if open) and recalculates the HUD unread badge (`CalculateMailAlert`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Mail.lua`):** opcode `0x05A7` registration (`0x1400727ad..0x1400727dc`), 64-bit `{u64 mail_id}` wire layout (`FUN_1400806f0`), world dispatch (`0x1403ef1d1`), cache removal (`FUN_140629b70`), and `"UnavailableMail"({strMailId})` emission (`FUN_1404308e0`).

## Evidence

- Registry entry: opcode 1447 (`0x1400727ad..0x1400727dc`).
- Dispatch entry: world dispatcher case 1447 (`0x1403ef1d1` -> `FUN_140629b70`, `FUN_1404308e0`).
- Capture verification is pending.
