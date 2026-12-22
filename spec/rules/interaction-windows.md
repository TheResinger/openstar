---
title: Interaction Windows and the Event_Cancel* Globals
status: derived
date: 2026-12-21
client_functions:
  - FUN_1403a71f0
  - FUN_14042ef80
  - FUN_14042f440
  - FUN_140426890
  - FUN_1404268d0
  - FUN_140426ac0
  - FUN_140426b60
---

# Interaction windows and the `Event_Cancel*` globals

The world keeps one interaction: its unit at `world + 0x6640` and its type at `world + 0x6644` (an index into the
activation table at `0x140c48150`, `0x65` for none). `FUN_1403a71f0(world, unit, type, send)` is the only switch; see
[0x07EA SetInteraction](../protocol/0x07EA-SetInteraction.md) for the message and the type names.

## 1. Ending an interaction

`FUN_1403a71f0(world, 0, 0x65, 1)` `[code]`:

1. stores `(0, 0x65)`;
2. if the old unit was not 0, does the old type's close step (table below), before anything is sent;
3. sends 0x07EA `{0, 0x65}` (also when the old unit was 0).

The close events `HideBank`, `HideRealmBank`, `CloseVendorWindow` and `CloseTradeskillTrainerWindow` come from
`FUN_140426890`, `FUN_1404268d0`, `FUN_140426ac0` and `FUN_140426b60`. Each would end the interaction again if the
type were still its own, which it no longer is.

## 2. The `Event_Cancel*` globals

The 25 natives at `0x14042ef80`..`0x14042f440` (table of 38 `Event_*` globals at `0x140c59100`) share no helper of
their own: each compares `world + 0x6644` with its type and, when equal, calls `FUN_1403a71f0(world, 0, 0x65, 1)`.
They read no argument, push nothing, send no other message and change no other state `[code]`. With another type, or
none, they do nothing. The two with two types compare them one after the other.

| Global | Address | Type | Close event |
|---|---|---|---|
| `Event_CancelVending` | `0x14042ef80` | `0x31` | `CloseVendorWindow` |
| `Event_CancelTaxiVendor` | `0x14042efb0` | `0x30`, `0x2E` | `TaxiWindowClose` |
| `Event_CancelEngravingStation` | `0x14042f000` | `0x4F` | `TradeskillEngravingStationClose` |
| `Event_CancelConverting` | `0x14042f030` | `0x28`, `0x29` | `ResourceConversionClose` |
| `Event_CancelExperimentation` | `0x14042f080` | `0x1D` | none |
| `Event_CancelTradeskillTraining` | `0x14042f0b0` | `0x2B` | `CloseTradeskillTrainerWindow` |
| `Event_CancelCrafting` | `0x14042f0e0` | `0x2C` | `CraftingStationClose` |
| `Event_CancelBanking` | `0x14042f110` | `0x42` | `HideBank` |
| `Event_CancelRealmBanking` | `0x14042f140` | `0x43` | `HideRealmBank` |
| `Event_CancelSettlerHub` | `0x14042f170` | `0x1E` | `SettlerHubClose` |
| `Event_CancelTraining` | `0x14042f1a0` | `0x2A` | `AbilitiesWindowClose(true)` |
| `Event_CancelHousingMannequin` | `0x14042f1d0` | `0x50` | `HousingMannequinClose` |
| `Event_CancelCommodities` | `0x14042f200` | `0x4B` | `MarketplaceWindowClose` |
| `Event_CancelAuctionhouse` | `0x14042f230` | `0x4C` | `AuctionWindowClose` |
| `Event_CancelCREDDExchange` | `0x14042f260` | `0x52` | `CREDDExchangeWindowClose` |
| `Event_CancelDyeWindow` | `0x14042f290` | `0x45` | `HideDye` |
| `Event_CancelGuildBank` | `0x14042f2c0` | `0x48` | `GuildBankerClose` |
| `Event_CancelGuildRegistration` | `0x14042f2f0` | `0x46` | `GuildRegistrarClose` |
| `Event_CancelWarpartyBank` | `0x14042f320` | `0x49` | `WarPartyBankerClose` |
| `Event_CancelMail` | `0x14042f350` | `0x44` | `MailBoxDeactivate` |
| `Event_CancelCityDirections` | `0x14042f380` | `0x51` | `CityDirectionsClose` |
| `Event_CancelContractBoard` | `0x14042f3b0` | `0x55` | `ContractBoardClose` |
| `Event_CancelBarber` | `0x14042f3e0` | `0x56` | `BarberClose` |
| `Event_CancelMasterCraftsman` | `0x14042f410` | `0x57` | `MasterCraftsmanClose` |
| `Event_CancelCommunityRegistration` | `0x14042f440` | `0x54` | `CommunityRegistrarClose` |

So a window opened with no NPC (the mail window, contracts or Holo-Wardrobe from their toggles) closes with no effect:
the type is not theirs.

`Event_CancelTaxiVendor` omits `0x2F` and `0x2D` (see [_TAXI.md](../protocol/_TAXI.md)).

## 3. Close events of the other types

`FUN_1403a71f0` also has: `0x08` `HousingGuildNeighborhoodBrokerClose`; the dialog types (`0x0B..0x13`, `0x25`,
`0x33`, `0x3D..0x3F`) `Dialog_Close`, then `FUN_140554ea0` on the dialog manager; `0x24`
`HideInstanceGameModeDialog(true)`; `0x2D` `ShuttlePromptClose`; `0x2F` `TaxiWindowClose`; `0x41`
`MannequinWindowClose`; `0x47` `WarPartyRegistrarClose` `[code]`.

`CREDDExchangeWindowClose` (and the open event) fire only while `DAT_140c635f0 + 0x1708` is 0. **Unknown:** what sets
that field.
