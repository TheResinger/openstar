---
opcode: 0x07EA
name: SetInteraction
direction: C2S
client_functions:
  write: FUN_14008b080
  size: FUN_14008b070
  sender: FUN_1403a71f0 (interaction-window switch; called by FUN_14039d5a0 / FUN_14039d5d0, FUN_140558930, FUN_1403e85d0, FUN_14042e470.. / FUN_14042ef80..)
status: verified
date: 2026-11-19
---

# 0x07EA SetInteraction (C2S)

Informs the server which unit and activation-window type the client currently has open (`{unit_id, interaction_type}` on open, `{0, 0x65}` on close). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world: opening or closing an NPC service window (vendor, taxi, shuttle, trainer, bank, mail, dialog, crafting, auction/commodities, etc.) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | interacted world unit ID (`+0x00`, `world + 0x6640`); `0` when closing the active interaction `[code]` |
| 1 | 7 | bits | `interaction_type` | activation table index (`+0x04`, `world + 0x6644`, `0..0x65` in `0x140c48150`; `0x65` = `101` = None/close) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Window activation types in `0x140c48150` (`0x66` entries of `0x48` bytes): `0x08` HousingGuildBroker, `0x1D` ScientistActivate, `0x1E` SettlerImprovement, `0x21` SoldierBuild, `0x24` InstancePortal, `0x25` TalkTo (plus `0x0B..0x13`, `0x33..0x3F` quest dialog types), `0x28` ConvertItem, `0x29` ConvertRep, `0x2A` Trainer, `0x2B` TradeskillTrainer, `0x2C` CraftingStation, `0x2D` Shuttle, `0x2E` FlightPathSettler, `0x2F` FlightPathNew, `0x30` FlightPath, `0x31` Vendor (opens when server replies with `0x090B`), `0x41` Mannequin, `0x42` Bank, `0x43` SharedRealmBank, `0x44` Mail, `0x45` Dye, `0x46` GuildRegistrar, `0x47` WarPartyRegistrar, `0x48` GuildBank, `0x49` WarPartyBank, `0x4B` CommodityMarketplace, `0x4C` ItemAuctionhouse, `0x4F` EngravingStation, `0x50` HousingMannequin, `0x51` CityDirections, `0x52` CREDDExchange, `0x54` CommunityRegistrar, `0x55` ContractBoard, `0x56` Barber, `0x57` MasterCraftsman, `0x58` Fortune, `0x65` None `[code]`.
- Close sends `{0, 0x65}` via `FUN_1403a71f0(world, 0, 0x65, 1)` (except S2C [0x0237 InteractionClose](0x0237-InteractionClose.md), which closes locally without echoing `0x07EA`). Note client quirk in `Event_CancelTaxiVendor` (`FUN_14042efb0`): checks only `0x30` and `0x2E`, omitting `0x2F` (`FlightPathNew`) and `0x2D` (`Shuttle`), so servers should send `0x0237` when starting a taxi/shuttle on `0x00FF` `[code]`.

## Evidence

- Registry entry: opcode 2026 (`struct_size = 8`, `size = FUN_14008b070` `39 bits`, `write = FUN_14008b080`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008b070`, `FUN_14008b080`, `FUN_1403f4900`, `FUN_1403a71f0`, `0x140c48150`, `FUN_14042efb0`) matched `32 + 7 = 39` bits (`unit_id`, `interaction_type`), selector `3`, and open/close semantics field-for-field. Promoted to `status: verified`.
