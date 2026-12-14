---
opcode: 0x0966
name: AccountCurrencyList
direction: S2C
client_functions:
  read: FUN_1400a0430
  dispatcher: FUN_140003fb0
  handler: FUN_140005600
  uses: FUN_140004140, FUN_1400a8020, FUN_1404e32f0
status: derived
date: 2026-11-18
---

# 0x0966 AccountCurrencyList (S2C)

Bulk login / world-entry snapshot of account currency balances (`AccountCurrencyType.tbl` IDs `4..18`, including `Omnibits = 6`, `NCoins = 7`, `Loyalty = 8`, `ServiceToken = 9`, `ProtoBucks = 11`, `PromotionToken = 13`, and Primal Essences `15..18`).

**Where in the flow:** pregame character select and world entry: sent to initialize `AccountItemLib.GetAccountCurrency(type)` (`FUN_1404e32f0` -> `FUN_140004140`). **Important:** `0x0966` does **not** fire `"AccountCurrencyChanged"` on ProtectedAddons (`world+0x7fe0`, where `Storefront.lua` runs), so post-purchase currency updates **must** use S2C [0x0967 AccountCurrencyUpdate](0x0967-AccountCurrencyUpdate.md). See [_STORE.md](_STORE.md#5-currencies--balances).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `AccountCurrencyEntry` records (`+0x00`) |
| 1 | count x struct | AccountCurrencyEntry[count] | `entries` | `{5-bit currency_type, u64 amount}` (`*(+0x08)`, inline in `FUN_1400a0430`; see [_STRUCTS.md](_STRUCTS.md#accountcurrencyentry)) |

## Behaviour

- **`FUN_140005600(mgr, msg)`:**
  - Zeroes `mgr+0xf0..+0x160` (`AccountCurrencyType` slots `4..18`), leaving slots `1..3` (`CREDD`, `RealmTransfer`, `NameChange` at `mgr+0xd8..+0xe8`) untouched because those three are counted from bound `AccountItem`s in `mgr+0x68` ([0x096D](0x096D-AccountItemList.md) / [0x0975](0x0975-AccountItemAdd.md) / [0x097C](0x097C-AccountItemRemove.md)).
  - Ignores any wire entry with `currency_type <= 3` or `currency_type >= 19`, writing `amount` into `*(u64*)(mgr + 0xd0 + currency_type * 8)`.
  - Fires `"AccountCurrencyChanged"` on normal world addons (`world+0x7340`) via `FUN_1400a8020` and on pregame (`pregame+0x288`), **omitting** `world+0x7fe0` (ProtectedAddons).

## Confidence and open questions

- **High confidence:** exact reader `FUN_1400a0430`, `mgr+0xd0` array layout and `1..3` exclusion in `FUN_140005600`, and missing `world+0x7fe0` dispatch.
- **Unproven from client binary alone:** none.

## Evidence
