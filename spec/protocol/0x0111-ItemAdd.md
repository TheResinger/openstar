---
opcode: 0x0111
name: ItemAdd
direction: S2C
client_functions:
  read: FUN_14008cda0 (nested FUN_14008c0d0)
  dispatcher: 0x1403eeef2
  handler: FUN_1403b8380
  uses: FUN_1403b77d0 (creates item object), FUN_1403b8060 (events), FUN_1403b7d40 (replaces occupant)
status: derived
date: 2026-11-19
---

# 0x0111 ItemAdd (S2C)

Adds a new item instance to one of the player's containers (or adds an ability entry when `item.location.location == 4`) `[code]`.

**Where in the flow:** in world — item grant from loot, quest reward, vendor purchase, buyback, mail, crafting, etc. `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemRecord | `item` | item instance and target `ItemLocation` (`FUN_14008c0d0`; see `ItemRecord` in `_STRUCTS.md`) `[code]` |
| 1 | 6 | bits | `reason` | `Item.CodeEnumItemUpdateReason` (`+0xA8`, table `0x140c33530`: `0` StackSplit, `1` ConsumeCharge, `2` SpellReagent, `3` Transform, `4` Cheat, `5` Salvage, `6` Extract, `7` Vendor, `8` Quest, `9` SpellEffect, `10` Script, `11` PathReward, `12` ResourceConversion, `13` Auction, `14` MaterialBagConversion, `15` Loot, `16` Buyback, `17` Crafting, `18` NewCharacter, `19` PublicEvent, `20` Mail, `21` PlayerRequested, `22` GuildBank, `23` Trade, `24` HousingCrate, `26` Expired, `27` Gadget, `28` AltSpell, `29` Challenge, `36` PathExplorerReward, `38` LootForge, `39` RewardTrack, `40` MatchingReward, `42` ItemDeprecation, `43` PublicEventObjective, `44` MTXChest, `47` GenericUnlock, `48` RewardRotation; `49` = client silent/default) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Any existing occupant at `item.location` is removed first (`FUN_1403b7d40`, reason `49`), which fires `ItemRemoved` for it (see [0x0148 ItemRemove](0x0148-ItemRemove.md)) `[code]`.
- Fires `ItemAdded(item, nCount, eReason)` (`FUN_1403b8060`) with `item.stack_count` and `reason` `[code]`.
- For reasons `4, 5, 10, 11, 15, 19, 25, 36, 38, 39, 40, 43, 44`, also fires `ChannelUpdate_Loot(GameLib.ChannelUpdateLootType.Item, {itemNew, nCount})`; reason `17` fires `ChannelUpdate_Crafting`; `Vendor` (`7`) and `Quest` (`8`) rely on `ItemAdded` alone `[code][lua]`.
- Signals inventory update (`events + 0xE88`) `[code]`.
- When `item.location.location == 4`, records ability ID `item.item_id` at `world + 0xA90[slot]` without creating an item object and fires `AbilityBookChange` unless `reason == 49` `[code]`. The entry keeps the `reason` (`+0x44`): `27` (`Gadget`) makes it the gadget's in the action set ([0x019D](0x019D-ActionSet.md)), and a slot from 12 on takes only an ability of reason `4` from the player (`FUN_1403c2020`) `[code]`.

## Evidence

- Registry entry: opcode 273 (`struct_size = 176`, `read = FUN_14008cda0`), from `FUN_14006c290` at `0x1400716ac` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400716ac`, `FUN_14008cda0`, `FUN_14008c0d0`, `FUN_1403ec6a0` at `0x1403eeef2`, `FUN_1403b8380`, `FUN_1403b77d0`, `FUN_1403b8060`) matched `ItemRecord + 6-bit reason` field-for-field. Kept `status: derived` because nested `ItemRecord` (`_STRUCTS.md`) retains unresolved `unknown_*` fields `[unproven]`.
