---
opcode: 0x0970
name: AccountOperationResults
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: FUN_140003fb0
  handler: FUN_140003fb0
  uses: FUN_1404e7160
status: derived
date: 2026-11-18
---

# 0x0970 AccountOperationResults (S2C)

Reports the completion (`operation_type` + `result_code`) of an account-inventory, gifting, C.R.E.D.D., coupon, or Primal Matrix operation, firing `"AccountOperationResults"`.

**Where in the flow:** pregame or in world: sent to conclude C2S [0x0233 ClaimPendingItemGroup](0x0233-ClaimPendingItemGroup.md) (`2`), [0x07C6 ReturnPendingGift](0x07C6-ReturnPendingGift.md) (`3`), [0x03F1](0x03F1-GiftPendingItemGroupToAccount.md)/[0x03F2](0x03F2-GiftPendingItemGroupToCharacter.md) (`4`), [0x0839 TakeAccountItem](0x0839-TakeAccountItem.md) (`5`), and [0x0770 RedeemCREDD](0x0770-RedeemCREDD.md) (`9`). See [_STORE.md](_STORE.md#63-accountitemlibcodeenumaccountoperation--codeenumaccountoperationresult-0x0970) for the complete `CodeEnumAccountOperation` (`0..11`) and `CodeEnumAccountOperationResult` (`0..25`) tables.

## Fields in wire order

Fixed 64 bits:

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `operation_type` | `AccountItemLib.CodeEnumAccountOperation` (`+0x00`: `0=MTXPurchase`, `1=ClaimPendingSingleItem`, `2=ClaimPendingItemGroup`, `3=ReturnPendingItemGroup`, `4=GiftItem`, `5=TakeItem`, `6=SellCREDD`, `7=BuyCREDD`, `8=CancelCREDDOrder`, `9=RedeemCREDD`, `10=RedeemCoupon`, `11=PrimalMatrixUpgrade`) |
| 1 | 32 | u32 | `result_code` | `AccountItemLib.CodeEnumAccountOperationResult` (`+0x04`: `0 = Ok`; `1..25` error codes in [_STORE.md](_STORE.md#63-accountitemlibcodeenumaccountoperation--codeenumaccountoperationresult-0x0970)) |

## Behaviour

- **Inline in `FUN_140003fb0` (`0x140004210`):** fires `"AccountOperationResults"(operation_type, result_code)` (`"ii"`) on **both** normal world addons (`*(world+0x7340)+0x2aa0`, `AccountInventory.lua`) and ProtectedAddons (`*(world+0x7fe0)+0xc0`), or on pregame (`*(pregame+0x2a0)`, `AccountServices.lua`).

## Confidence and open questions

- **High confidence:** 64-bit reader `FUN_14007a040`, inline dispatch in `FUN_140003fb0`, and complete enum tables at `0x140c34fb0` / `0x140c35070`.
- **Unproven from client binary alone:** none.

## Evidence
