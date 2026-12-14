---
opcode: 0x0977
name: AccountPendingItemsClear
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: FUN_140003fb0
  handler: FUN_140005a90
status: derived
date: 2026-11-18
---

# 0x0977 AccountPendingItemsClear (S2C)

Zero-bit message that clears all pending/escrow account items (`mgr+0x38` grouped and `mgr+0x28` ungrouped).

**Where in the flow:** pregame or in world: resets pending account escrow state (`FUN_140005a90`). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| *(empty)* | 0 | — | — | Zero payload bits (`FUN_14007d8e0`) |

## Behaviour

- **`FUN_140005a90(mgr)` (called from `FUN_140003fb0` at `0x14000428a`):** frees all pending groups (`mgr+0x38`) and ungrouped pending items (`mgr+0x28`).

## Confidence and open questions

- **High confidence:** 0-bit reader `FUN_14007d8e0` and handler `FUN_140005a90`.
- **Unproven from client binary alone:** none.

## Evidence
