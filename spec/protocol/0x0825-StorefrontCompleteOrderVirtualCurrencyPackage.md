---
opcode: 0x0825
name: StorefrontCompleteOrderVirtualCurrencyPackage
direction: C2S
client_functions:
  size: FUN_1400a19f0
  write: FUN_1400a1a80
  sender: FUN_140450970
  uses: FUN_1400161d0, FUN_1404f1550
status: derived
date: 2026-11-18
---

# 0x0825 StorefrontCompleteOrderVirtualCurrencyPackage (C2S)

Step 2 of purchasing a real-money `StoreVirtualCurrencyPackage`: submits the `order_token` received in [0x0991 StorePurchaseVirtualCurrencyPackageResult](0x0991-StorePurchaseVirtualCurrencyPackageResult.md) (`mgr+0x1c8`) along with client timezone offsets and locale tag to finalize settlement. Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** pregame or in world (`AddFunds.lua`): sent by `StorefrontLib.CompleteOrderVirtualCurrencyPackage` (`FUN_1404f1550` -> `FUN_140450970`). Answered by S2C [0x0990 StoreCompleteOrderVirtualCurrencyPackageResult](0x0990-StoreCompleteOrderVirtualCurrencyPackageResult.md) + S2C [0x0967 AccountCurrencyUpdate](0x0967-AccountCurrencyUpdate.md). See [_STORE.md](_STORE.md).

## Fields in wire order

96 fixed bits (`0x60`) plus 2 `wstring`s:

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | i32 | `active_tz_offset_minutes` | client active timezone bias in minutes (`+0x00`, `FUN_1400a72a0`, computed from `GetTimeZoneInformation`) |
| 1 | 32 | i32 | `standard_tz_offset_minutes` | client standard-time bias in minutes (`+0x04`, `FUN_1400a72a0`) |
| 2 | 32 | i32 | `daylight_tz_offset_minutes` | client daylight-time bias in minutes (`+0x08`, `FUN_1400a72a0`) |
| 3 | str | wstring | `order_token` | cached `order_token` from `mgr+0x1c8` set by [0x0991](0x0991-StorePurchaseVirtualCurrencyPackageResult.md) (`+0x10`, `FUN_140336040`) |
| 4 | str | wstring | `locale_tag` | client locale tag (`+0x18`, `FUN_140336040`, from `*(wchar_t**)(DAT_140c7aac0 + 0x18)` e.g. `L"en-US"`) |

## Behaviour

- **`FUN_140450970`:** queries `GetTimeZoneInformation`, negates `Bias` / `Bias + StandardBias` / `Bias + DaylightBias` into minutes from UTC, reads `mgr+0x1c8` (`order_token`) and `DAT_140c7aac0 + 0x18` (`locale_tag`), and sends `0x0825` on selector `19`.

## Confidence and open questions

- **High confidence:** exact 96-bit + 2-`wstring` layout (`FUN_1400a19f0` / `FUN_1400a1a80`), `GetTimeZoneInformation` calculation in `FUN_140450970`, and selector `19`.
- **Unproven from client binary alone:** none.

## Evidence
