---
opcode: 0x0972
name: AccountSupportTicketResult
direction: S2C
client_functions:
  read: FUN_1400807f0
  handler: FUN_140402ec0 (world dispatcher case 0x1403efcf8)
  uses: FUN_140401220, FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x0972 AccountSupportTicketResult (S2C)

Reports the 1-bit success/failure outcome of an account/customer support ticket ([0x06D1 SubmitSupportTicket](0x06D1-SubmitSupportTicket.md)), firing Apollo event `AccountSupportTicketResult`.

**Where in the flow:** in world (Level 1+): server response after submitting a support ticket.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `success` | 1-bit result passed to `AccountSupportTicketResult` (`+0x00`, `FUN_1400807f0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (1-bit `bool`) and `AccountSupportTicketResult` emission in `FUN_140402ec0` are `[code]`-proven.
