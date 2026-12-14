---
opcode: 0x06EA
name: PTRCharacterCopyQueued
direction: S2C
client_functions:
  read: FUN_14007d8e0 (empty reader)
  handlers: FUN_140020ea0 (`character_select`, fires `PTRCharacterCopyQueued`); world dispatcher case `0x1403f114c` (inline)
status: verified
date: 2026-11-19
---

# 0x06EA PTRCharacterCopyQueued (S2C)

Acknowledges [0x06E7 PTRCharacterCopy](0x06E7-PTRCharacterCopy.md) `[code]`.

**Where in the flow:** `character_select` (and handled in `world` at `0x1403f114c`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_14007d8e0` only checks that the destination is non-null `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **In `character_select` (`FUN_140020ea0`):** fires Apollo event `PTRCharacterCopyQueued()` (no arguments) `[code]`.
- **In `world` (`0x1403f114c`):** looks up `LocalizedText.tbl` row `0xA727B` (`684667`, `FUN_14034bdd0`) and posts it to chat channel `3` (`Debug`) via `FUN_140003890` `[code][table]`.

## Evidence

- Registry entry: opcode 1770 (`struct_size = 1`, `read = FUN_14007d8e0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d8e0`, `FUN_140020ea0`, `FUN_1403ec6a0` at `0x1403f114c`) matched the empty payload and `PTRCharacterCopyQueued` event field-for-field and documented the in-world handler at `0x1403f114c`. Promoted to `status: verified`.
