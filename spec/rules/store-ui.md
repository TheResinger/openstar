---
title: The In-Game Store's UI Environment
status: partial
date: 2026-12-21
client_functions:
  - FUN_140434a00
  - FUN_140434900
  - FUN_1404351e0
  - FUN_140435810
  - FUN_1403fa280
  - FUN_1403fa490
  - FUN_1403fa610
  - FUN_1407086c0
  - FUN_140708680
  - FUN_1404f2860
  - FUN_1404eae60
  - FUN_1404f44e0
  - FUN_1404d25c0
---

# The In-Game Store's UI Environment (`WildStar64.exe` Build 16042)

Openstar: `openstar-lua`'s `store_ui` and `storefront`, `openstar-client`'s `store_ui`. The catalog and purchase
messages are in [`../protocol/_STORE.md`](../protocol/_STORE.md).

## 1. The environment `[code]`

The store is not part of the in-game UI. The object at `world + 0x7fe0` has its own UI manager (`+0x60`), with its own
Lua state and window tree. `FUN_140434a00` builds it with the world and `FUN_14053b4a0` again on `ReloadUI`;
`FUN_140434900` tears it down.

- Strata, in order: `StoreDialogs`, `DefaultStratum`.
- Addons, in order: `UI\Util`, `UI\ProtectedAddons\Storefront`, `UI\ProtectedAddons\AccountInventory`, `UI\ToolTips`,
  then the tooltip form `CRB_TooltipBasic`.
- The manager's `+0x38` is `min(+0x3c, 0x556)`. What it limits is not confirmed.
- Seven globals (`0x140c59360`): `String_GetWeaselString`, `Event_FireGenericEvent`, and

| global | address | does |
|--------|---------|------|
| `CloseStore` | `0x1404361b0` | closes the store |
| `IsStoreOpen` | `0x1404361d0` | whether it is open with every screen above it closed |
| `OpenAccountInventory` | `0x140435870` | closes it, then fires `AccountInventoryWindowShow` on the in-game manager |
| `OpenInventory` | `0x1404358c0` | closes it, then fires `ShowInventory` on the in-game manager |
| `OpenFortunes` | `0x140435910` | closes it, then opens the Fortunes screen (`FUN_1403fa280`) |

`StorefrontLib` has 42 natives here (`0x140b69c60`, constants from `FUN_1404f2860`) and `AccountItemLib` 37
(`0x140b69660`), more than the in-game ones.

`+0x28` is the screen's state: 3 open, 4 closed. Closing (`FUN_1404351e0`) fires `StoreClosed` on the store's manager
and gives the input mode back.

## 2. Opening it `[code]`

| native | function | fires on the store's manager |
|--------|----------|------------------------------|
| `GameLib.OpenStore` | `FUN_140708680` -> `FUN_1403fa490` | `OpenStore` |
| `GameLib.OpenAccountInventory` | `FUN_1407086c0` | `OpenStore`, `AccountInventoryWindowShow` |
| `StorefrontLib.OpenLink(-1)` | `FUN_1403fa610` | `OpenStore`, `OpenSignature` |

`FUN_1403fa490` takes the input mode 0xcd and sets the state to 3 before it fires.

None of these reach the in-game manager. That matters for `AccountInventoryWindowShow`: the in-game `AccountInventory`
addon answers it, and `ToggleAccountInventoryWindow`, with `GameLib.OpenAccountInventory()`. The addons have no check
that ends that exchange; the separate managers do. `[code][lua]`

`OpenStore` fired from an in-game script does nothing: no in-game addon listens for it. `[lua]`

## 3. Which manager gets which event `[code]`

| event | in-game (`world + 0x7340`) | store |
|-------|:--:|:--:|
| `StoreCatalogReady`, `StoreCatalogUpdated`, `StoreError` | no | yes |
| `StoreLinksRefresh` | yes | no |
| `AccountPendingItemsUpdate`, `AccountItemUpdate`, `AccountInventoryUpdate`, `PremiumTierChanged`, `AccountEntitlementUpdate` | yes | yes |
| `AccountCurrencyChanged` from 0x0967 | yes | yes |
| `AccountCurrencyChanged` from 0x0966 | yes | no |
| `CharacterEntitlementUpdate` | yes | as `AccountEntitlementUpdate` (`FUN_1404356b0`) |
| `RewardTrackUpdated` (`FUN_1404d13a0`), `RewardTrackActive` (`FUN_140435810`) | yes | only while open |

## 4. The category tree `[code]`

`GetCategoryTree` (`FUN_1404eae60`) lists the children of category 26 (51 on the test realms), each with its own
children as `tGroups`. `FUN_1404f44e0` sorts each list by the category's priority (`+0x08`) with `0x140450ab0`: a plain
unsigned comparison, so 0 comes first. **PROVISIONAL**: that equal priorities keep the manager's order, by id.

The manager's list (`FUN_14044c170`) comes from 0x0988 alone. A category with no offers is listed with `nOfferCount` 0.

## 5. The loyalty bar `[code][table]`

The `Storefront` addon shows the active reward track of type 2. Its tiers are linked by
`RewardTrack.rewardTrackIdParent`: at the end of the reward track manager's init (`FUN_1404d25c0`, `0x1404d2a90`) each
track with a parent is added to the parent's children (`+0x28`) and gets it as `+0x20`. A track loses its template
(`FUN_1404d2f60`) when the parent has none, or has `flags & 1` and a child already.

| method | address | returns |
|--------|---------|---------|
| `GetName`, `GetSummary` | `0x1406b9960`, `0x1406b9ba0` | the texts of `localizedTextId`, `localizedTextIdSummary` |
| `GetImageAssetPath`, `GetButtonImageAssetPath` | `0x1406b9de0`, `0x1406b9f00` | `assetPathImage`, `assetPathButtonImage` |
| `GetParent`, `GetChild` | `0x1406bba80`, `0x1406bbb00` | the parent, the first child, or nil |
| `GetChildren` | `0x1406bbb90` | an array, or nil without any |

The first four return an empty string for a row without the value.

## 6. Not confirmed

- When the client gets its first catalog. It asks at the realm handshake (`FUN_14044db80`), which only sends when the
  connection at `client + 0x1728` is bound. Openstar asks once as the environment is built.
- What draws the blurred game behind the open store.
