---
opcode: 0x06D1
name: SubmitSupportTicket
direction: C2S
client_functions:
  write: FUN_14007cc20
  size: FUN_14007cb90
  sender: FUN_14051d2e0
status: derived
date: 2026-11-18
---

# 0x06D1 SubmitSupportTicket (C2S)

Submits a customer-support help ticket including category/subcategory, player coordinates, subject, body, and client language ID, then fires UI event `SupportTicketSubmitted`. Answered by S2C [0x0972 AccountSupportTicketResult](0x0972-AccountSupportTicketResult.md). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent when submitting a Help / Support ticket (`FUN_14051d2e0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `category_id` | 16-bit ticket category (`+0x00`, `*(param_1 + 0x10)`, must not be `-1`; sign-extended via `MOVSX`) |
| 1 | 16 | u16 | `subcategory_id` | 16-bit ticket subcategory (`+0x02`, `*(param_1 + 0x14)`, must not be `-1`; sign-extended via `MOVSX`) |
| 2 | 32 | f32 | `pos_x` | local player X coordinate (`+0x04`, `player_unit + 0xf70`, `FUN_14006bd80`) |
| 3 | 32 | f32 | `pos_y` | local player Y coordinate (`+0x08`, `player_unit + 0xf74`, `FUN_14006bd80`) |
| 4 | 32 | f32 | `pos_z` | local player Z coordinate (`+0x0c`, `player_unit + 0xf78`, `FUN_14006bd80`) |
| 5 | str | wstring | `subject` | ticket subject/summary (`+0x10`, `*(param_1 + 0x20)`, `FUN_140336040`) |
| 6 | str | wstring | `body` | ticket body text (`+0x18`, `*(param_1 + 0x40)`, `FUN_140336040`) |
| 7 | 32 | s32 | `language_id` | client `Language.tbl` ID (`+0x20`, `*(u32*)(DAT_140c7aac0 + 8)`, written via `FUN_1400a72a0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Every field's width, order, and source in `FUN_14007cc20` and `FUN_14051d2e0` (`SupportTicketSubmitted`) are `[code]`-proven.
