---
opcode: 0x08B7
name: PathMessage08B7
direction: S2C
client_functions:
  read: FUN_1400981c0
  dispatcher: 0x1403eed52
  handler: FUN_140611eb0
  uses: FUN_140432960
status: verified
date: 2026-11-18
---

# 0x08B7 PathMessage08B7 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `hub_id` | `PathSettlerHub.tbl` row ID (`+0x00`, resolved via `FUN_140432960`) `[code][table]` |
| 1 | 3 x 32 | u32[3] | `avenue_values` | Raw 12 bytes (`FUN_140337160(..., 0x0C)`) of three Settler hub avenue totals (`+0x04..+0x0F` -> `hub+0x60..+0x6B`) `[code]` |

The handler resolves the hub via `FUN_140432960` and writes the
three totals at hub `+0x60`, `+0x64` and `+0x68`, then emits
`SettlerHubUpdated()` `[code]`. `GetSettlerHubValues` reads those words
in order, clamps each to the corresponding maximum from the hub
definition, and exports the result as `arAvenues[i].nValue`
(`0x1406efaf1–0x1406efb21`, `0x1406efbe5`) `[code]`. BuildMap.lua
uses them to render avenue progress `[lua]`. These are current totals,
not increments `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400753cc`, `FUN_1400981c0`, `FUN_140611eb0`, `FUN_140432960`) matched the fixed 110-bit (`14 + 3 x 32`) layout and hub avenue updates field-for-field. Promoted `status` from `partial` to `verified`.
