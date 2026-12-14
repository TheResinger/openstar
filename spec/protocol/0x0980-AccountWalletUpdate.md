---
opcode: 0x0980
name: AccountWalletUpdate
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: FUN_140003fb0
  handler: FUN_140003fb0
status: derived
date: 2026-11-18
---

# 0x0980 AccountWalletUpdate (S2C)

Stores a 32-bit unsigned integer at `*DAT_140c658c8` (`mgr+0x00`) and fires `"WalletUpdate"` on normal world addons (`world+0x7340`).

**Where in the flow:** in world: legacy/auxiliary account wallet balance update handled inline in `FUN_140003fb0` (`0x1400043cf`). Not used by NA/EU `Storefront.lua` (which reads `AccountCurrencyType` slots via `0x0966`/`0x0967`). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `wallet_balance` | 32-bit wallet value (`+0x00` -> `*(u32*)mgr`, `FUN_14007ab50`) |

## Behaviour

- **Inline in `FUN_140003fb0` (`0x1400043cf`):** writes `*(u32*)mgr = msg->wallet_balance`; if `DAT_140c65898 != 0`, fires `"WalletUpdate"` (no args) on `*(world+0x7340)+0x2af8`.

## Confidence and open questions

- **High confidence:** 32-bit reader `FUN_14007ab50` and inline handler in `FUN_140003fb0`.
- **Unproven from client binary alone:** whether any retail region populated `*mgr` (stock UI addons register no `"WalletUpdate"` listener).

## Evidence
