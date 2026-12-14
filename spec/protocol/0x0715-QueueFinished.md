---
opcode: 0x0715
name: QueueFinished
direction: S2C
client_functions:
  read: FUN_14007d8e0 (empty reader)
  handlers: FUN_140020ea0 (`character_select`, fires `QueueFinished`); FUN_140045a70 (`realm_select`, accepts and ignores)
status: verified
date: 2026-11-19
---

# 0x0715 QueueFinished (S2C)

Signals that the realm login queue has finished `[code]`.

**Where in the flow:** `character_select` (`FUN_140020ea0` fires `QueueFinished()`); `realm_select` (`FUN_140045a70`) accepts and ignores it (`return 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_14007d8e0` only checks that the destination is non-null `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 1813 (`struct_size = 1`, `read = FUN_14007d8e0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d8e0`, `FUN_140020ea0`, `FUN_140045a70`) matched the empty payload and `QueueFinished` / `realm_select` handling field-for-field. Promoted to `status: verified`.
