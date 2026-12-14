---
opcode: 0x082D
name: StorefrontCatalogRequest
direction: C2S
client_functions:
  size: FUN_14007a600
  write: FUN_14007a610
  senders: FUN_14044db80, FUN_1404eae10
  uses: FUN_1400161d0, FUN_140038120, FUN_14034bc70
status: derived
date: 2026-11-18
---

# 0x082D StorefrontCatalogRequest (C2S)

Requests the in-game Storefront catalog localized for the client's active language (`Language.tbl` ID), clearing `StorefrontLib.IsStoreReady()` (`*(DAT_140c65908 + 4) = 0`) before transmitting. Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** attempted on realm `0x0003` handshake (`FUN_140038120` -> `FUN_14044db80`) and sent in world whenever the player opens the Storefront while `not IsStoreReady() or IsStoreCatalogDirty()` (`StorefrontLib.RequestCatalog`, `FUN_1404eae10`). Answered either by the catalog S2C stream ([0x0988 StoreCatalogHeader](0x0988-StoreCatalogHeader.md) -> one or more [0x098B StoreCatalogOffers](0x098B-StoreCatalogOffers.md) -> [0x0987 StoreCatalogReady](0x0987-StoreCatalogReady.md)) or by S2C [0x098A](0x098A-StoreError.md) (`StoreError`). See [_STORE.md](_STORE.md) for the complete Storefront & Free-Signature specification.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `language_id` | `Language.tbl` ID (`+0x00`) loaded from `*(u32*)(DAT_140c7aac0 + 8)` (`1` = `en-US`, `2` = `de-DE`, `3` = `fr-FR`, `5` = `zh-CN`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream (14 bits = 2 bytes zero-padded in the `0x038C` inner payload buffer).

## Behaviour

- **Language ID source (`FUN_14034bc70`):** `DAT_140c7aac0` points to the mapped `.bin` string table header (`'XETL'`, version `4`), where offset `+0x08` stores the `u32` `Language.tbl` row ID (verified in `en-US.bin`: `+0x08 = 1`). All four rows in `Language.tbl` are `1` (`en-US`), `2` (`de-DE`), `3` (`fr-FR`), and `5` (`zh-CN`).
- **Transport wrapper (`FUN_1400161d0`):** serializes `0x082D` into `client+0x1730` and wraps it in C2S `0x038C` with channel selector `0x13` (`19`) on connection `*(DAT_140c635f0 + 0x1728)`. If `*(DAT_140c635f0 + 0x1728) == 0`, `FUN_1400161d0` is a no-op.
- **Callers (2 total in `WildStar64.exe`):**
  1. **Automatic handshake helper (`FUN_14044db80`):** called from `FUN_140038120` (`0x140038330`, realm handshake right after C2S `0x058F` when `DAT_140c65908 != 0`). Sets `*(u32*)(DAT_140c65908 + 4) = 0` and invokes `FUN_1400161d0(DAT_140c635f0, 0x82d, &language_id)` (transmitted only if `client+0x1728` is already bound; otherwise `IsStoreReady` simply remains `0` until world entry).
  2. **Lua `StorefrontLib.RequestCatalog()` (`FUN_1404eae10`):** sets `*(u32*)(DAT_140c65908 + 4) = 0` and sends `0x082D` via `FUN_1400161d0`. Called in `UI/ProtectedAddons/Storefront/Storefront.lua:441` (`OnOpenStore` when `not StorefrontLib.IsStoreReady() or StorefrontLib.IsStoreCatalogDirty()`) and `Storefront.lua:539` (`OnStoreCatalogUpdated` while the store window is open).
- **Server response & UI state:** while awaiting a response, `Storefront.lua:440` displays `wndFullBlocker` with `"Storefront_WaitingForCatalogUpdate"`. Sending [0x098A](0x098A-StoreError.md) `{1}` (`StoreDisabled`) leaves `IsStoreReady == false` and replaces the spinner with the `"StoreDisabled"` error dialog (see [0x098A](0x098A-StoreError.md#audit-of-current-server-choice-0x082d---0x098a-1--storedisabled) for the full audit).

## Confidence and open questions

- **High confidence (derived directly from client binary, `Language.tbl`, `en-US.bin`, and `Storefront.lua`):** C2S registration (`0x140078165`), 14-bit `language_id` wire layout (`FUN_14007a600` / `FUN_14007a610`), `0x038C` selector `0x13` transport (`FUN_1400161d0`), `DAT_140c7aac0 + 8` localization header source (`FUN_14034bc70`), and both sender paths (`FUN_14044db80`, `FUN_1404eae10`).
- **Unproven from client binary alone:** none for `0x082D` itself (the full S2C catalog sequence [0x0988](0x0988-StoreCatalogHeader.md) -> [0x098B](0x098B-StoreCatalogOffers.md) -> [0x0987](0x0987-StoreCatalogReady.md) is specified in [_STORE.md](_STORE.md)).

## Evidence

- Registry entry: opcode 2093 (`0x140078165..0x140078197`).
- Capture verification is pending.
