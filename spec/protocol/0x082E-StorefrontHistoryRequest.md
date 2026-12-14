---
opcode: 0x082E
name: StorefrontHistoryRequest
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_1404f1d50
  uses: FUN_1400161d0
status: derived
date: 2026-11-18
---

# 0x082E StorefrontHistoryRequest (C2S)

Zero-bit request for the account's Storefront transaction history. Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** in world (`UI/ProtectedAddons/Storefront/History.lua`): sent by `StorefrontLib.RequestPurchaseHistory()` (`FUN_1404f1d50`). Answered by S2C [0x098E StorePurchaseHistory](0x098E-StorePurchaseHistory.md) (or S2C [0x098A StoreError](0x098A-StoreError.md)). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| *(empty)* | 0 | — | — | Zero payload bits (`FUN_140001b70` / `FUN_140001ba0`) |

## Behaviour

- **`FUN_1404f1d50`:** sends 0-bit `0x082E` via `FUN_1400161d0(DAT_140c635f0, 0x82e, &dummy)` on selector `19`.

## Confidence and open questions

- **High confidence:** 0-bit serializer (`FUN_140001b70` / `FUN_140001ba0`), sender `FUN_1404f1d50`, and selector `19`.
- **Unproven from client binary alone:** none.

## Evidence
