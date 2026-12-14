---
opcode: 0x0831
name: SupportStuck
direction: C2S
client_functions:
  write: FUN_14007c7c0
  size: FUN_14007c7b0
  sender: FUN_14053bcc0
  uses: FUN_14053bfc0
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x0831 SupportStuck (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `support_action` | Support action (`1` `RecallBind`, `2` `RecallHouse`, `3` `RecallDeath`, `+0x00`) `[code][lua]` |
| 1 | 32 | u32 | `client_cast_id` | Client spell-cast ID from `cast_ctx+0x60` (`+0x04`) `[code]` |

The native enum registration at `0x14070be49–0x14070be62`
reads three entries from `0x140c328d0` `[code]`. The sender resolves
the action's spell through `FUN_14053bfc0` `[code]`:

| Action | Lua name | GameFormula ID | Fallback Spell4 ID |
|---|---|---|---|
| 1 | RecallBind | 971 | 49881 |
| 2 | RecallHouse | 972 | 49882 |
| 3 | RecallDeath | 994 | 52577 |

`Stuck.lua` calls `GameLib.SupportStuck` with these enum values `[lua]`.
The native sender runs the local spell check, copies the action
and the cast object's `+0x60` ID at `0x14053bf7f–0x14053bf8a`,
and sends through world selector 3 (`FUN_1403f4900`) at `0x14053bf98` `[code]`. The
packet does not carry the resolved spell ID, a residence ID, or
a destination `[code]`. Values outside 1–3 fail the sender's spell lookup `[code]`.

## Real-client request capture (2026-11-17)

A real-client session (2026-11-17; the trace is not kept in this
repository) recorded C2S 0x0831 at 11:32:09.466502–11:32:09.466549
with five-byte payload `22 00 00 00 00`, sent by the stuck dialog's
Go Home button.

Decoded LSB-first with this spec: action `0x22 & 7 = 2`
(RecallHouse), client cast ID `0x22 >> 3 = 4`, with the final
five padding bits zero. This directly confirms the request shape
and the button's action value for that session. The server in that
session ignored the message, so the trace supplies no evidence
of a successful recall or subsequent packet ordering.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d130`, `FUN_14007c7c0`, `FUN_14007c7b0`, `FUN_14053bcc0`, `FUN_14053bfc0`) matched the fixed 35-bit (`3 + 32`) layout, enum values, and real-client capture field-for-field. Promoted `status` from `derived` to `verified`.
