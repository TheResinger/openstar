---
opcode: 0x0076
name: InboundPregameEnvelope
direction: S2C
client_functions:
  read: FUN_140079f70
  receive: FUN_140014f10
  uses: FUN_140336fa0, FUN_1403370c0, FUN_140337250
status: verified
date: 2026-11-18
---

# 0x0076 InboundPregameEnvelope (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `inner_size` | Total inner frame size in bytes including this 4-byte word (`4 <= inner_size <= 0x200000`) |
| 1 | 8 × (inner_size − 4) | bytes | `inner_body` | Inner opcode (`u16`) and payload, decrypted in place via pregame cipher slot `*(net + 0x1620)` if non-null |

The layout is shared with [0x03DC](0x03DC-InboundWorldEnvelope.md): `FUN_140079f70` aligns the bitstream cursor to a byte boundary (`*(reader + 0x20) != 0`), peeks `inner_size` (`FUN_140336fa0`), and copies `inner_size` bytes into an arena buffer (`FUN_140337250`). `FUN_140014f10` (`0x140014f54 -> 0x140015248`) rejects `inner_size < 4` or `> 0x200000`, decrypts `[buf + 4 .. buf + inner_size]` through connection cipher slot `+0x1620` (instead of `+0x1628` for `0x03DC`), decodes the inner frame (`registry->vtable + 0x100`), and dispatches it recursively.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c31a`, `FUN_140079f70`, `FUN_140014f10`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
