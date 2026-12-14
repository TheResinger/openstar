---
opcode: 0x0828
name: StorefrontGiftOffer
direction: C2S
client_functions:
  size: FUN_1400809d0
  write: FUN_140080a20
  sender: FUN_1404507e0
  uses: FUN_140016010, FUN_1400acf80, FUN_140085170, FUN_1404f1110
status: derived
date: 2026-11-18
---

# 0x0828 StorefrontGiftOffer (C2S)

Purchases a single-`GameItem` Storefront `StoreOffer` as a gift for an account friend, a character friend, or an alt character on the buyer's own account. Wrapped inside C2S `0x038C` selector `0x0B` (`11`) via `FUN_140016010` (world only).

**Where in the flow:** in world (`Storefront.lua:1998-2010`): sent by `StorefrontLib.GiftOffer` (`FUN_1404f1110` -> `FUN_1404507e0`). Answered to the buyer by S2C [0x0967 AccountCurrencyUpdate](0x0967-AccountCurrencyUpdate.md) + S2C [0x098D StoreGiftOfferResult](0x098D-StoreGiftOfferResult.md), and delivers an `AccountPendingItemRecord` ([0x0976](0x0976-AccountPendingItemAdd.md)) to the recipient's escrow. See [_STORE.md](_STORE.md).

## Fields in wire order

335 fixed bits (`0x14f`) plus 1 `wstring`:

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | StorePurchaseOfferCore | `core` | 225-bit purchase header (`+0x00..+0x2f`, `FUN_1400acf80`; `quantity` at `+0x28` is `1` in stock `Storefront.lua`) |
| 1 | 32 | u32 | `reserved_zero` | `0` (`+0x30`, zeroed by `memset` in `FUN_1404507e0`) |
| 2 | struct | ItemCharacterIdentity | `recipient` | `{14-bit realm_id, u64 character_id}` (`+0x38..+0x47`, `FUN_140085170`): `{0, friendId}` when gifting to an account friend; `{0, 0}` when gifting by character name |
| 3 | str | wstring | `recipient_character_name` | target character name (`+0x48`, `FUN_140336040`) when gifting to an alt or character friend; `L""` when gifting to an account friend via `recipient.character_id` |

## Behaviour

- **`FUN_1404507e0`:** builds `StorePurchaseOfferCore` identically to `0x082A` (`quantity = param_6` at `+0x28`), leaves `+0x30` zero, populates `recipient` (`+0x38`) and `recipient_character_name` (`+0x48`), and transmits on selector **`11`** (`FUN_140016010`).
- **UI eligibility (`Storefront.lua`):** gifting is disabled when `currency_type == 6` (`Omnibits`), `offer.item_count != 1`, `offer.items[0].item_type != 0` (`GameItem`), or `(AccountItem.flags & 0x1) != 0`.

## Confidence and open questions

- **High confidence:** exact 335-bit + `wstring` layout (`FUN_1400809d0` / `FUN_140080a20`), `FUN_1404507e0` stack offsets (`local_30` = `+0x28` `quantity`, `local_28` = `+0x30` `0`), selector `11`, and all three `Storefront.lua` gift modes.
- **Unproven from client binary alone:** server-side purpose of always-zero `u32` at `+0x30`.

## Evidence
