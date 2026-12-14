---
opcode: 0x0765
name: RealmTransferResult
direction: S2C
client_functions:
  read: FUN_1400804e0
  handler: FUN_140020ea0 (`character_select`, fires `RealmTransferResult(result)`)
status: verified
date: 2026-11-19
---

# 0x0765 RealmTransferResult (S2C)

Reports the 6-bit result code of C2S [0x0142](0x0142-RealmTransfer.md) and fires `RealmTransferResult(eResult)` (`"i"`) `[code]`.

**Where in the flow:** `character_select` (`FUN_140020ea0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `result` | 6-bit transfer result code (`+0x00`, `FUN_1400804e0` -> `FUN_14006c090(..., 6)`, passed to `RealmTransferResult`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 1893 (`struct_size = 4`, `read = FUN_1400804e0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400804e0`, `FUN_140020ea0`) matched the 6-bit `result` field and `RealmTransferResult(eResult)` (`"i"`) field-for-field. Promoted to `status: verified`.
