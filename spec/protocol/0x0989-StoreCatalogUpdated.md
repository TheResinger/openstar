---
opcode: 0x0989
name: StoreCatalogUpdated
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: FUN_14044b630
  handler: FUN_14044cf40
  uses: FUN_1404eade0
status: derived
date: 2026-11-18
---

# 0x0989 StoreCatalogUpdated (S2C)

Zero-bit server push notifying the client that the Storefront catalog has changed on the server: marks `StorefrontLib.IsStoreCatalogDirty()` `true` (`*DAT_140c65908 = 1`) and fires `"StoreCatalogUpdated"`.

**Where in the flow:** pregame or in world: pushed asynchronously whenever the server reloads or mutates Storefront offers/discounts. If the Storefront window is currently open, `Storefront.lua:539` immediately sends a fresh C2S [0x082D](0x082D-StorefrontCatalogRequest.md); otherwise the client requests the updated catalog the next time the player opens the Storefront. See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| *(empty)* | 0 | — | — | Zero payload bits (`FUN_14007d8e0`) |

## Behaviour

- **`FUN_14044cf40(mgr)`:**
  - Sets `*(u32*)mgr = 1` (`StorefrontLib.IsStoreCatalogDirty()`, `FUN_1404eade0`).
  - Fires `"StoreCatalogUpdated"` (no arguments) on ProtectedAddons (`*(world+0x7fe0)+0x68`) when in world, or `*(pregame+0x50)` when in pregame (`state != 5`).

## Confidence and open questions

- **High confidence:** 0-bit reader `FUN_14007d8e0`, handler `FUN_14044cf40`, `*mgr = 1` dirty flag, and `Storefront.lua:539` behavior.
- **Unproven from client binary alone:** none.

## Evidence
