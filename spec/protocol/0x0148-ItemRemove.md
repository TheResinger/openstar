---
opcode: 0x0148
name: ItemRemove
direction: S2C
client_functions:
  read: FUN_14008d9c0
  dispatcher: 0x1403eefc9
  handler: FUN_1403b7d40
  uses: FUN_1403b8250 (events)
status: derived
date: 2026-11-19
---

# 0x0148 ItemRemove (S2C)

Removes an item instance from the player's containers (sold, destroyed, consumed, turned in, traded, or sent to housing crate) `[code]`.

**Where in the flow:** in world — server removal of one of the player's items `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, matched against `ItemRecord` `item_guid`; unknown IDs are ignored) `[code]` |
| 1 | 6 | bits | `reason` | `Item.CodeEnumItemUpdateReason` (`+0x08`, table `0x140c33530`: `0` StackSplit, `1` ConsumeCharge, `2` SpellReagent, `3` Transform, `4` Cheat, `5` Salvage, `6` Extract, `7` Vendor, `8` Quest, `9` SpellEffect, `10` Script, `11` PathReward, `12` ResourceConversion, `13` Auction, `14` MaterialBagConversion, `15` Loot, `16` Buyback, `17` Crafting, `18` NewCharacter, `19` PublicEvent, `20` Mail, `21` PlayerRequested, `22` GuildBank, `23` Trade, `24` HousingCrate, `26` Expired, `27` Gadget, `28` AltSpell, `29` Challenge, `36` PathExplorerReward, `38` LootForge, `39` RewardTrack, `40` MatchingReward, `42` ItemDeprecation, `43` PublicEventObjective, `44` MTXChest, `47` GenericUnlock, `48` RewardRotation; `49` = client silent/default) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b8250` fires `ItemRemoved(itemData, nCount, eReason)` (`"oii"`) with the item's stack count, except when `reason == 24` (`HousingCrate`), where `0x1403b8294` fires `ItemSentToCrate(itemData, nCount, 24)` (`"oii"`, passing `24` as the 3rd argument) `[code]`.
- Clears the item's container slot and emits the inventory-changed signal (`events + 0xE88`) as in [0x0111 ItemAdd](0x0111-ItemAdd.md) `[code]`.
- Reason `21` (`PlayerRequested`) also plays the item-destroyed effect on the local player `[code]`.

## Evidence

- Registry entry: opcode 328 (`struct_size = 16`, `read = FUN_14008d9c0`), from `FUN_14006c290` at `0x1400717a0` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400717a0`, `FUN_14008d9c0`, `FUN_1403ec6a0` at `0x1403eefc9`, `FUN_1403b7d40`, `FUN_1403b8250`) matched the 70-bit (`64 + 6`) wire layout field-for-field and corrected the `ItemSentToCrate` signature at `0x1403b8294` (`"oii"` with 3 arguments `(itemData, nCount, 24)`, not 2). Kept `status: derived` per standing rule because that event signature detail was corrected in place.
