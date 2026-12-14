---
opcode: 0x03DC
name: InboundWorldEnvelope
direction: S2C
client_functions:
  read: FUN_140079f70
  receive: FUN_140014f10
  uses: FUN_140336fa0, FUN_1403370c0, FUN_140337250
status: verified
date: 2026-11-18
---

# 0x03DC InboundWorldEnvelope (S2C)

The outer payload begins on a byte boundary and contains a complete inner frame. Its first four bytes are the inner frame's own little-endian size, including those four bytes (`4 <= inner_size <= 0x200000`). This is the size used for the copy and the subsequent decode.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `inner_size` | Total inner frame size in bytes including this 4-byte word |
| 1 | 8 × (`inner_size` − 4) | bytes | `inner_body` | Inner frame (`u16` opcode + payload) after the size word |

When the connection has a cipher at `*(net + 0x1628)`, the receive handler `FUN_140014f10` (`0x140014f5e -> 0x14001523c`) transforms `inner_body` in place. It then passes the complete inner frame to the registered message decoder (`registry->vtable + 0x100`). The resulting message and opcode proceed through the normal receive path. `FUN_140079f70` has a zero-size branch (`FUN_1403370c0(reader, 4)`), but `FUN_140014f10` dereferences the frame pointer and rejects sizes `< 4` or `> 0x200000`. A zero-size word is therefore outside the usable envelope format.

## Evidence

- Registry call at `0x14006c34b` selects `FUN_140079f70` (`byteSize = 8`), the same reader as [0x0076](0x0076-InboundPregameEnvelope.md).
- `FUN_140014f10` selects connection cipher slot `+0x1628` for `0x03DC` and `+0x1620` for `0x0076`. The receive handler uses the same unwrap logic for both.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c34b`, `FUN_140079f70`, `FUN_140014f10`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
