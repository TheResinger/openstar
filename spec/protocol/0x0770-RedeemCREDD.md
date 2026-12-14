---
opcode: 0x0770
name: RedeemCREDD
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_140006f80
  uses: FUN_1400161d0, FUN_1404e5770
status: derived
date: 2026-11-18
---

# 0x0770 RedeemCREDD (C2S)

Zero-bit request to consume 1 bound C.R.E.D.D. (`AccountCurrencyType` `1` balance at `mgr+0xd8 > 0`, counted from bound `AccountItem`s in `mgr+0x68`) in exchange for 30 days of Signature membership. Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** pregame (`AccountServices.lua`) or in world (`AccountInventory.lua`, `CREDDExchange.lua`): sent by `AccountItemLib.RedeemCREDD()` (`FUN_1404e5770` -> `FUN_140006f80`). Answered by S2C [0x097C AccountItemRemove](0x097C-AccountItemRemove.md) + S2C `0x097B` (`6-bit` `"CREDDRedeemResult"`) + S2C [0x0970 AccountOperationResults](0x0970-AccountOperationResults.md) `{operation_type = 9 (RedeemCREDD), result_code = 0}` + live Signature activation ([0x092C](0x092C-RewardProperties.md) + [0x097F](0x097F-AccountTier.md) `{1}` + [0x0973](0x0973-AccountEntitlementUpdate.md) `{22, 1}`). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| *(empty)* | 0 | — | — | Zero payload bits (`FUN_140001b70` / `FUN_140001ba0`) |

## Behaviour

- **`FUN_140006f80(mgr)`:** requires `*(u64*)(mgr + 0xd8) != 0` (`CREDD` count `> 0`) and `*(int*)(DAT_140c635f0 + 0x1708) == 0` (NA/EU mode), then sends 0-bit `0x0770` via `FUN_1400161d0` (selector `19`).

## Confidence and open questions

- **High confidence:** 0-bit serializer (`FUN_140001b70` / `FUN_140001ba0`), `mgr+0xd8` balance check in `FUN_140006f80`, and selector `19`.
- **Unproven from client binary alone:** none.

## Evidence
