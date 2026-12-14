---
opcode: 0x0967
name: AccountCurrencyUpdate
direction: S2C
client_functions:
  read: FUN_140082110
  dispatcher: FUN_140003fb0
  handler: FUN_140005730
  uses: FUN_140004140, FUN_1400a8020, FUN_1404e32f0
status: derived
date: 2026-11-18
---

# 0x0967 AccountCurrencyUpdate (S2C)

Updates a single `AccountCurrencyType` balance (`total_amount`), optionally reporting `base_gain` + `bonus_gain` (for OmniBit/Essence drop loot notifications), and fires `"AccountCurrencyChanged"` across **all** addon realms — including ProtectedAddons (`Storefront.lua`) — **iff `total_amount != old_balance`**.

**Where in the flow:** pregame or in world: sent whenever an account currency changes (in-world OmniBit drops, C2S [0x082A](0x082A-StorefrontPurchaseOffer.md) / [0x0828](0x0828-StorefrontGiftOffer.md) Storefront purchases, [0x0825](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md) VC top-ups, or claiming currency-granting `AccountItem`s). See [_STORE.md](_STORE.md#5-currencies--balances).

## Fields in wire order

Fixed 197 bits (`0xc5`):

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `currency_type` | `AccountCurrencyType.tbl` ID (`+0x00`, `4..18`: e.g. `6` = `Omnibits`, `7` = `NCoins`, `8` = `Loyalty`, `9` = `ServiceToken`, `11` = `ProtoBucks`, `13` = `PromotionToken`) |
| 1 | 64 | u64 | `total_amount` | new absolute integer balance (`+0x08`) |
| 2 | 64 | u64 | `base_gain` | base amount earned (`+0x10`; `0` on Storefront deductions/top-ups; nonzero triggers `"AccountCurrencyGained"` loot floater) |
| 3 | 64 | u64 | `bonus_gain` | Signature/VIP bonus amount earned (`+0x18`; `0` on Storefront deductions/top-ups) |

## Behaviour

- **`FUN_140005730(mgr, msg)`:**
  - Rejects `currency_type <= 3` or `>= 19`.
  - **Equality early-exit (`0x140005768`):** compares `total_amount` against `old = *(u64*)(mgr + 0xd0 + currency_type * 8)`. **If `total_amount == old`, returns `0` immediately without firing any events!**
  - Updates `*(u64*)(mgr + 0xd0 + currency_type * 8) = total_amount`.
  - Fires `"AccountCurrencyChanged"` via `FUN_1400a8020` (token bucket allowing 5 immediate `0 ms` dispatches per 5 s window) on **both** `world+0x7340` (`+0x2a88`, normal addons) and **`world+0x7fe0` (`+0xa8`, ProtectedAddons: `Storefront.lua`)**, plus `pregame+0x288`.
  - If `total_amount > old` and `(base_gain != 0 || bonus_gain != 0)`, also fires currency-gain floater/chat notification.
- **Zero-price Storefront purchase rule:** because `Storefront.lua:1983` blocks on `AccountCurrencyChanged`, a `0`-price purchase (`unit_price == 0.0f`, balance `B` unchanged) must send two `0x0967` packets: `{currency_type, B > 0 ? B - 1 : 1, 0, 0}` followed by `{currency_type, B, 0, 0}`.

## Confidence and open questions

- **High confidence:** exact 197-bit reader `FUN_140082110`, equality guard and `world+0x7fe0` ProtectedAddons dispatch in `FUN_140005730`, and `FUN_1400a8020` token-bucket behavior.
- **Unproven from client binary alone:** none.

## Evidence
